// ===========================================================================
// LAYER 1: Module Core Logic — sipa_regmap
// Source: qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_regmap.c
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
    pub static reg_map_info_table: [reg_map_info; 26] = unsafe { { let mut __init: [reg_map_info; 26] = core::mem::zeroed();
__init[0].chip_type = (0 as u32);
__init[0].reg_addr_width = (((8 as i32)) as u32);
__init[0].reg_val_width = (((8 as i32)) as u32);
__init[0].chip_id_addr = (0 as u32);
__init[0].chip_id_ranges[0].begin = (((128 as i32)) as u32);
__init[0].chip_id_ranges[0].end = (((143 as i32)) as u32);
__init[0].chip_id_range_num = (((1 as i32)) as u32);
__init[1].chip_type = (((1 as i32)) as u32);
__init[1].reg_addr_width = (((8 as i32)) as u32);
__init[1].reg_val_width = (((8 as i32)) as u32);
__init[1].chip_id_addr = (((65 as i32)) as u32);
__init[1].chip_id_ranges[0].begin = (((9 as i32)) as u32);
__init[1].chip_id_ranges[0].end = (((9 as i32)) as u32);
__init[1].chip_id_ranges[1].begin = (((155 as i32)) as u32);
__init[1].chip_id_ranges[1].end = (((155 as i32)) as u32);
__init[1].chip_id_range_num = (((2 as i32)) as u32);
__init[2].chip_type = (((2 as i32)) as u32);
__init[2].reg_addr_width = (((8 as i32)) as u32);
__init[2].reg_val_width = (((8 as i32)) as u32);
__init[2].chip_id_addr = (0 as u32);
__init[2].chip_id_ranges[0].begin = (((82 as i32)) as u32);
__init[2].chip_id_ranges[0].end = (((87 as i32)) as u32);
__init[2].chip_id_range_num = (((1 as i32)) as u32);
__init[3].chip_type = (((3 as i32)) as u32);
__init[3].reg_addr_width = (((8 as i32)) as u32);
__init[3].reg_val_width = (((8 as i32)) as u32);
__init[3].chip_id_addr = (0 as u32);
__init[3].chip_id_ranges[0].begin = (((92 as i32)) as u32);
__init[3].chip_id_ranges[0].end = (((95 as i32)) as u32);
__init[3].chip_id_range_num = (((1 as i32)) as u32);
__init[4].chip_type = (((4 as i32)) as u32);
__init[4].reg_addr_width = (((8 as i32)) as u32);
__init[4].reg_val_width = (((8 as i32)) as u32);
__init[4].chip_id_addr = (0 as u32);
__init[4].chip_id_ranges[0].begin = (((96 as i32)) as u32);
__init[4].chip_id_ranges[0].end = (((104 as i32)) as u32);
__init[4].chip_id_range_num = (((1 as i32)) as u32);
__init[5].chip_type = (((5 as i32)) as u32);
__init[5].reg_addr_width = (((8 as i32)) as u32);
__init[5].reg_val_width = (((8 as i32)) as u32);
__init[5].chip_id_addr = (0 as u32);
__init[5].chip_id_ranges[0].begin = (((88 as i32)) as u32);
__init[5].chip_id_ranges[0].end = (((88 as i32)) as u32);
__init[5].chip_id_range_num = (((1 as i32)) as u32);
__init[8].chip_type = (((8 as i32)) as u32);
__init[8].reg_addr_width = (((8 as i32)) as u32);
__init[8].reg_val_width = (((16 as i32)) as u32);
__init[8].chip_id_addr = (((7 as i32)) as u32);
__init[8].chip_id_ranges[0].begin = (((9175 as i32)) as u32);
__init[8].chip_id_ranges[0].end = (((9175 as i32)) as u32);
__init[8].chip_id_range_num = (((1 as i32)) as u32);
__init[6].chip_type = (((6 as i32)) as u32);
__init[6].reg_addr_width = (((8 as i32)) as u32);
__init[6].reg_val_width = (((16 as i32)) as u32);
__init[6].chip_id_addr = (((6 as i32)) as u32);
__init[6].chip_id_ranges[0].begin = (((24960 as i32)) as u32);
__init[6].chip_id_ranges[0].end = (((25087 as i32)) as u32);
__init[6].chip_id_range_num = (((1 as i32)) as u32);
__init[7].chip_type = (((7 as i32)) as u32);
__init[7].reg_addr_width = (((8 as i32)) as u32);
__init[7].reg_val_width = (((16 as i32)) as u32);
__init[7].chip_id_addr = (((6 as i32)) as u32);
__init[7].chip_id_ranges[0].begin = (((24976 as i32)) as u32);
__init[7].chip_id_ranges[0].end = (((24977 as i32)) as u32);
__init[7].chip_id_ranges[1].begin = (((25088 as i32)) as u32);
__init[7].chip_id_ranges[1].end = (((25088 as i32)) as u32);
__init[7].chip_id_range_num = (((2 as i32)) as u32);
__init[11].chip_type = (((11 as i32)) as u32);
__init[11].reg_addr_width = (((8 as i32)) as u32);
__init[11].reg_val_width = (((16 as i32)) as u32);
__init[11].chip_id_addr = (((6 as i32)) as u32);
__init[11].chip_id_ranges[0].begin = (((22656 as i32)) as u32);
__init[11].chip_id_ranges[0].end = (((22656 as i32)) as u32);
__init[11].chip_id_ranges[1].begin = (((22672 as i32)) as u32);
__init[11].chip_id_ranges[1].end = (((22673 as i32)) as u32);
__init[11].chip_id_ranges[2].begin = (((22688 as i32)) as u32);
__init[11].chip_id_ranges[2].end = (((22689 as i32)) as u32);
__init[11].chip_id_range_num = (((3 as i32)) as u32);
__init[17].chip_type = (((17 as i32)) as u32);
__init[17].reg_addr_width = (((8 as i32)) as u32);
__init[17].reg_val_width = (((8 as i32)) as u32);
__init[17].chip_id_addr = (0 as u32);
__init[17].chip_id_ranges[0].begin = (((80 as i32)) as u32);
__init[17].chip_id_ranges[0].end = (((80 as i32)) as u32);
__init[17].chip_id_range_num = (((1 as i32)) as u32);
__init[12].chip_type = (((12 as i32)) as u32);
__init[12].reg_addr_width = (((8 as i32)) as u32);
__init[12].reg_val_width = (((16 as i32)) as u32);
__init[12].chip_id_addr = (((6 as i32)) as u32);
__init[12].chip_id_ranges[0].begin = (((19840 as i32)) as u32);
__init[12].chip_id_ranges[0].end = (((19840 as i32)) as u32);
__init[12].chip_id_range_num = (((1 as i32)) as u32);
__init[18].chip_type = (((18 as i32)) as u32);
__init[18].reg_addr_width = (((8 as i32)) as u32);
__init[18].reg_val_width = (((8 as i32)) as u32);
__init[18].chip_id_addr = (0 as u32);
__init[18].chip_id_ranges[0].begin = (((106 as i32)) as u32);
__init[18].chip_id_ranges[0].end = (((111 as i32)) as u32);
__init[18].chip_id_range_num = (((1 as i32)) as u32);
__init[19].chip_type = (((19 as i32)) as u32);
__init[19].reg_addr_width = (((8 as i32)) as u32);
__init[19].reg_val_width = (((16 as i32)) as u32);
__init[19].chip_id_addr = (((6 as i32)) as u32);
__init[19].chip_id_ranges[0].begin = (((23936 as i32)) as u32);
__init[19].chip_id_ranges[0].end = (((23952 as i32)) as u32);
__init[19].chip_id_range_num = (((1 as i32)) as u32);
__init[20].chip_type = (((20 as i32)) as u32);
__init[20].reg_addr_width = (((8 as i32)) as u32);
__init[20].reg_val_width = (((16 as i32)) as u32);
__init[20].chip_id_addr = (0 as u32);
__init[20].chip_id_ranges[0].begin = (((15104 as i32)) as u32);
__init[20].chip_id_ranges[0].end = (((15105 as i32)) as u32);
__init[20].chip_id_range_num = (((1 as i32)) as u32);
__init[21].chip_type = (((21 as i32)) as u32);
__init[21].reg_addr_width = (((8 as i32)) as u32);
__init[21].reg_val_width = (((16 as i32)) as u32);
__init[21].chip_id_addr = (0 as u32);
__init[21].chip_id_ranges[0].begin = (((25217 as i32)) as u32);
__init[21].chip_id_ranges[0].end = (((25217 as i32)) as u32);
__init[21].chip_id_ranges[1].begin = (((25232 as i32)) as u32);
__init[21].chip_id_ranges[1].end = (((25232 as i32)) as u32);
__init[21].chip_id_ranges[2].begin = (((25360 as i32)) as u32);
__init[21].chip_id_ranges[2].end = (((25360 as i32)) as u32);
__init[21].chip_id_range_num = (((3 as i32)) as u32);
__init[22].chip_type = (((22 as i32)) as u32);
__init[22].reg_addr_width = (((8 as i32)) as u32);
__init[22].reg_val_width = (((8 as i32)) as u32);
__init[22].chip_id_addr = (0 as u32);
__init[22].chip_id_ranges[0].begin = (((50 as i32)) as u32);
__init[22].chip_id_ranges[0].end = (((50 as i32)) as u32);
__init[22].chip_id_range_num = (((1 as i32)) as u32);
__init[23].chip_type = (((23 as i32)) as u32);
__init[23].reg_addr_width = (((8 as i32)) as u32);
__init[23].reg_val_width = (((16 as i32)) as u32);
__init[23].chip_id_addr = (0 as u32);
__init[23].chip_id_ranges[0].begin = (((15232 as i32)) as u32);
__init[23].chip_id_ranges[0].end = (((15234 as i32)) as u32);
__init[23].chip_id_range_num = (((1 as i32)) as u32);
__init[25].chip_type = (((25 as i32)) as u32);
__init[25].reg_addr_width = (((8 as i32)) as u32);
__init[25].reg_val_width = (((16 as i32)) as u32);
__init[25].chip_id_addr = (0 as u32);
__init[25].chip_id_ranges[0].begin = (((21248 as i32)) as u32);
__init[25].chip_id_ranges[0].end = (((21248 as i32)) as u32);
__init[25].chip_id_range_num = (((1 as i32)) as u32);
__init } };
}
use __globals::reg_map_info_table;

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_read_reg(mut regmap: *mut regmap, mut subaddress: u8, mut val: *mut u32) -> i32 {
    let mut value: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut retries: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retries = (5 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = regmap_read(regmap, ((subaddress) as u32), (((&raw mut (value))) as *mut u32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x014i2c read error, addr: 0x%x, retries left: %d\n\0".as_ptr()) as *const u8), ((subaddress) as i32), retries) };
                    if (retries) != 0 {
                        { let __old = retries; let __nv = (__old).wrapping_sub(1); retries = __nv; __old };
                        usleep_range((((5000 as i32)) as u64), (((5000 as i32)) as u64));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                (*(val)) = value;
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_write_reg(mut regmap: *mut regmap, mut subaddr: u8, mut val: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retries: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retries = (5 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                ret = regmap_write(regmap, ((subaddr) as u32), val);
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x014i2c write error, addr: 0x%x, retries left: %d\n\0".as_ptr()) as *const u8), ((subaddr) as i32), retries) };
                    if (retries) != 0 {
                        { let __old = retries; let __nv = (__old).wrapping_sub(1); retries = __nv; __old };
                        usleep_range((((5000 as i32)) as u64), (((5000 as i32)) as u64));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_read(mut regmap: *mut regmap, mut chip_type: u32, mut start_reg: u32, mut reg_num: u32, mut buf: *mut core::ffi::c_void) -> i32 {
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap)) == (regmap)) {
        { {
}
_printk(((b"\x014[ warn][%s] %s: NULL == regmap \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_read\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) == (buf)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == buf \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_read\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((1 as i32)) as u32)) == (reg_num)) {
        let mut val: u32 = (0 as u32);
        let mut ret: i32 = regmap_read(regmap, start_reg, (((&raw mut (val))) as *mut u32));
        if (((0 as i32)) != (ret)) {
            return ret;
        }
        match ((((*((((&raw const (reg_map_info_table))) as *const reg_map_info)).wrapping_offset((chip_type) as isize))).reg_val_width) as i128) {
            8 => '__kf_sw_1: {
                (*(((buf) as *mut u8))) = ((val) as u8);
                break '__kf_sw_1;
            },
            16 => '__kf_sw_1: {
                (*(((buf) as *mut u16))) = ((val) as u16);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[  err][%s] %s: reg_val_width error \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_read\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            },
        }
        return (0 as i32);
    }
    return regmap_bulk_read(regmap, start_reg, buf, ((reg_num) as u64));
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_write(mut regmap: *mut regmap, mut chip_type: u32, mut start_reg: u32, mut reg_num: u32, mut buf: *const core::ffi::c_void) -> i32 {
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap)) == (regmap)) {
        { {
}
_printk(((b"\x014[ warn][%s] %s: NULL == regmap \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void)) == (buf)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == buf \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((1 as i32)) as u32)) == (reg_num)) {
        let mut val: u32 = (0 as u32);
        match ((((*((((&raw const (reg_map_info_table))) as *const reg_map_info)).wrapping_offset((chip_type) as isize))).reg_val_width) as i128) {
            8 => '__kf_sw_1: {
                val = (((*(((buf) as *mut u8)))) as u32);
                break '__kf_sw_1;
            },
            16 => '__kf_sw_1: {
                val = (((*(((buf) as *mut u16)))) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[  err][%s] %s: reg_val_width error \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            },
        }
        return regmap_write(regmap, start_reg, val);
    }
    return regmap_bulk_write(regmap, start_reg, buf, ((reg_num) as u64));
}

// source line 292
unsafe extern "C" fn sipa_writeable_register(mut dev: *mut device, mut reg: u32) -> bool {
    return ((1 as i32)) != 0;
}

// source line 297
unsafe extern "C" fn sipa_readable_register(mut dev: *mut device, mut reg: u32) -> bool {
    return ((1 as i32)) != 0;
}

// source line 302
unsafe extern "C" fn sipa_volatile_register(mut dev: *mut device, mut reg: u32) -> bool {
    return ((1 as i32)) != 0;
}

// source line 307
unsafe extern "C" fn verify_chip_type(mut ch: u32, mut r#type: u32) -> i32 {
    if ((((r#type) as u64)) >= ((26 as u64))) {
        return ((19 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_init(mut client: *mut i2c_client, mut ch: u32, mut chip_type: u32) -> *mut regmap {
    let mut config: regmap_config = { let mut __init: regmap_config = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client)) == (client)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap);
    }
    if (((0 as i32)) != (verify_chip_type(ch, chip_type))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap);
    }
    (config).name = ((b"sipa\0".as_ptr()) as *const u8);
    (config).reg_bits = ((((*((((&raw const (reg_map_info_table))) as *const reg_map_info)).wrapping_offset((chip_type) as isize))).reg_addr_width) as i32);
    (config).val_bits = ((((*((((&raw const (reg_map_info_table))) as *const reg_map_info)).wrapping_offset((chip_type) as isize))).reg_val_width) as i32);
    (config).max_register = (((255 as i32)) as u32);
    (config).writeable_reg = Some(sipa_writeable_register);
    (config).readable_reg = Some(sipa_readable_register);
    (config).volatile_reg = Some(sipa_volatile_register);
    return __devm_regmap_init_i2c(client, (((((&raw mut (config))) as *mut regmap_config)) as *const regmap_config), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
}

// source line 340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_remove(mut si_pa: *mut sipa_dev_s) {
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        return;
    }
    if (!(__kforge_is_err((((*(si_pa)).regmap) as *const core::ffi::c_void)))) {
        regmap_exit((*(si_pa)).regmap);
    }
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_check_chip_id(mut regmap: *mut regmap, mut ch: u32, mut chip_type: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap)) == (regmap)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == regmap \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_chip_id\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    if (((0 as i32)) != (verify_chip_type(ch, chip_type))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: chip_type(%u) is err \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_chip_id\0".as_ptr()) as *const u8), chip_type) };
        return ((1 as i32)).wrapping_neg();
    }
    if (((0 as i32)) != (sipa_read_reg(regmap, ((((*((((&raw const (reg_map_info_table))) as *const reg_map_info)).wrapping_offset((chip_type) as isize))).chip_id_addr) as u8), (((&raw mut (val))) as *mut u32)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: failed to read CHIP_ID\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_chip_id\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (((*((((&raw const (reg_map_info_table))) as *const reg_map_info)).wrapping_offset((chip_type) as isize))).chip_id_range_num))) { break '__kf_loop_1; }
            if ((((val) >= (core::ptr::read_unaligned(((&raw const ((*((((&raw const ((*((((&raw const (reg_map_info_table))) as *const reg_map_info)).wrapping_offset((chip_type) as isize))).chip_id_ranges)) as *const __sipa_val_range)).wrapping_offset((i) as isize))).begin)) as *const u32)))) && (((val) <= (core::ptr::read_unaligned(((&raw const ((*((((&raw const ((*((((&raw const (reg_map_info_table))) as *const reg_map_info)).wrapping_offset((chip_type) as isize))).chip_id_ranges)) as *const __sipa_val_range)).wrapping_offset((i) as isize))).end)) as *const u32))))) {
                return (0 as i32);
            }
        }
    }
    { {
}
_printk(((b"\x013[  err][%s] %s: chip_id_addr(0x%04x), val(0x%04x) out of range\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_chip_id\0".as_ptr()) as *const u8), ((*((((&raw const (reg_map_info_table))) as *const reg_map_info)).wrapping_offset((chip_type) as isize))).chip_id_addr, val) };
    return ((1 as i32)).wrapping_neg();
}

// source line 395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_defaults(mut regmap: *mut regmap, mut chip_type: u32, mut scene: u32, mut channel_num: u32) {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = ((2 as i32)).wrapping_neg();
    let mut chip_cfg: __sipa_chip_cfg = core::mem::zeroed::<__sipa_chip_cfg>();
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut init_list: *const __sipa_param_list = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_list);
    let mut init_regs: *const __sipa_reg_common = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_reg_common);
    (0 as i32);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap)) == (regmap)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: NULL == regmap \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_defaults\0".as_ptr()) as *const u8)) };
        return;
    }
    if (((((6 as i32)) as u32)) <= (scene)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: scene = %u, AUDIO_SCENE_NUM = %u \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_defaults\0".as_ptr()) as *const u8), scene, (6 as i32)) };
        return;
    }
    if (((((4 as i32)) as u32)) <= (channel_num)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: channel_num = %u, SIPA_CHANNEL_NUM = %u \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_defaults\0".as_ptr()) as *const u8), channel_num, (4 as i32)) };
        return;
    }
    if (((0 as i32)) != (verify_chip_type(channel_num, chip_type))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: chip_type(%u) is err \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_defaults\0".as_ptr()) as *const u8), chip_type) };
        return;
    }
    data = ((sipa_param_read_chip_cfg(channel_num, chip_type, (((&raw mut (chip_cfg))) as *mut __sipa_chip_cfg))) as *mut u8);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (data)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: fw unloaded \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_defaults\0".as_ptr()) as *const u8)) };
        return;
    }
    init_list = (((((&raw mut (chip_cfg).init)) as *mut __sipa_param_list)) as *const __sipa_param_list);
    if ((((core::ptr::read_unaligned(((&raw const (*(init_list)).node_size)) as *const u32)) as u64)) != ((32u64))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: node_size(%u) != sizeof(SIPA_REG_COMMON)(%lu)\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_defaults\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw const (*(init_list)).node_size)) as *const u32), (32u64)) };
        return;
    }
    init_regs = (((((data).wrapping_offset((core::ptr::read_unaligned(((&raw const (*(init_list)).offset)) as *const u32)) as isize)) as *mut __sipa_reg_common)) as *const __sipa_reg_common);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw const (*(init_list)).num)) as *const u32)))) { break '__kf_loop_1; }
            ret = sipa_write_reg(regmap, ((core::ptr::read_unaligned(((&raw const ((*(init_regs).wrapping_offset((i) as isize))).addr)) as *const u32)) as u8), (*((((&raw const ((*(init_regs).wrapping_offset((i) as isize))).val)) as *const u32)).wrapping_offset((scene) as isize)));
            if (((0 as i32)) != (ret)) {
                { {
}
_printk(((b"\x014[ warn][%s] %s: ret = %d, chip_type = %u, regmap = %p, addr = 0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_defaults\0".as_ptr()) as *const u8), ret, chip_type, regmap, core::ptr::read_unaligned(((&raw const ((*(init_regs).wrapping_offset((i) as isize))).addr)) as *const u32)) };
                break '__kf_loop_1;
            }
        }
    }
}

// source line 458
unsafe extern "C" fn sipa_regmap_proc_1_reg(mut si_pa: *mut sipa_dev_s, mut reg: *mut __sipa_reg_proc, mut val_width: u32) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut full_mask: u32 = (0 as u32);
    if (((((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_reg_proc)) == (reg)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa or reg is null \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_proc_1_reg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap)) == ((*(si_pa)).regmap)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: regmap is null \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_proc_1_reg\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((255 as i32)) as u32)) <= (core::ptr::read_unaligned(((&raw mut (*(reg)).addr)) as *const u32))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: addr(%u) is err \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_proc_1_reg\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(reg)).addr)) as *const u32)) };
        return ((22 as i32)).wrapping_neg();
    }
    full_mask = (((((((1 as i32)) << ((val_width) as u32))).wrapping_sub((1 as i32)))) as u32);
    match ((core::ptr::read_unaligned(((&raw mut (*(reg)).action)) as *const u32)) as i128) {
        0 => '__kf_sw_1: {
            if (((0 as i32)) != (sipa_read_reg((*(si_pa)).regmap, ((core::ptr::read_unaligned(((&raw mut (*(reg)).addr)) as *const u32)) as u8), (((&raw mut (val))) as *mut u32)))) {
                return ((14 as i32)).wrapping_neg();
            }
            (*((((&raw mut (*(reg)).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize)) = (((((*((((&raw mut (*(reg)).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize))) & ((!(core::ptr::read_unaligned(((&raw mut (*(reg)).mask)) as *const u32)))))) | (((val) & (core::ptr::read_unaligned(((&raw mut (*(reg)).mask)) as *const u32)))));
            if (((0 as u32)) != (core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32))) {
                usleep_range(((core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32)) as u64), ((core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32)) as u64));
            }
            if ((core::ptr::read_unaligned(((&raw mut (*(reg)).addr)) as *const u32)) <= ((((20 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[ info][%s] %s: addr:0x%x, val:0x%04x\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_proc_1_reg\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(reg)).addr)) as *const u32), val) };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((full_mask) != (((core::ptr::read_unaligned(((&raw mut (*(reg)).mask)) as *const u32)) & (full_mask)))) {
                if (((0 as i32)) != (sipa_read_reg((*(si_pa)).regmap, ((core::ptr::read_unaligned(((&raw mut (*(reg)).addr)) as *const u32)) as u8), (((&raw mut (val))) as *mut u32)))) {
                    return ((14 as i32)).wrapping_neg();
                }
                val = ((((val) & ((!(core::ptr::read_unaligned(((&raw mut (*(reg)).mask)) as *const u32)))))) | ((((*((((&raw mut (*(reg)).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize))) & (core::ptr::read_unaligned(((&raw mut (*(reg)).mask)) as *const u32)))));
            } else {
                val = (*((((&raw mut (*(reg)).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize));
            }
            if (((0 as i32)) != (sipa_write_reg((*(si_pa)).regmap, ((core::ptr::read_unaligned(((&raw mut (*(reg)).addr)) as *const u32)) as u8), val))) {
                return ((14 as i32)).wrapping_neg();
            }
            if (((0 as u32)) != (core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32))) {
                usleep_range(((core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32)) as u64), ((core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32)) as u64));
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (((0 as i32)) != (sipa_read_reg((*(si_pa)).regmap, ((core::ptr::read_unaligned(((&raw mut (*(reg)).addr)) as *const u32)) as u8), (((&raw mut (val))) as *mut u32)))) {
                return ((14 as i32)).wrapping_neg();
            }
            if ((((val) & (core::ptr::read_unaligned(((&raw mut (*(reg)).mask)) as *const u32)))) != ((((*((((&raw mut (*(reg)).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize))) & (core::ptr::read_unaligned(((&raw mut (*(reg)).mask)) as *const u32))))) {
                { {
}
_printk(((b"\x013[  err][%s] %s: addr:0x%x, val:0x%x, expected:%x, mask:0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_proc_1_reg\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(reg)).addr)) as *const u32), val, (*((((&raw mut (*(reg)).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize)), core::ptr::read_unaligned(((&raw mut (*(reg)).mask)) as *const u32)) };
                return ((1 as i32)).wrapping_neg();
            }
            if (((0 as u32)) != (core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32))) {
                usleep_range(((core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32)) as u64), ((core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32)) as u64));
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (((0 as u32)) != (core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32))) {
                usleep_range(((core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32)) as u64), ((core::ptr::read_unaligned(((&raw mut (*(reg)).delay)) as *const u32)) as u64));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 541
unsafe extern "C" fn sipa_regmap_proc_1_reg_list(mut si_pa: *mut sipa_dev_s, mut list: *const __sipa_param_list, mut regs: *mut __sipa_reg_proc, mut val_width: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = ((2 as i32)).wrapping_neg();
    if (((((core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_list)) == (list))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_reg_proc)) == (regs)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((core::ptr::read_unaligned(((&raw const (*(list)).node_size)) as *const u32)) as u64)) != ((44u64))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: node_size(%u) != sizeof(SIPA_REG_PROC)(%lu)\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_proc_1_reg_list\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw const (*(list)).node_size)) as *const u32), (44u64)) };
        return ((8 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw const (*(list)).num)) as *const u32)))) { break '__kf_loop_1; }
            ret = sipa_regmap_proc_1_reg(si_pa, ((((regs).wrapping_offset((i) as isize))) as *mut __sipa_reg_proc), val_width);
            if (((0 as i32)) != (ret)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: ret = %d, chip_type = %u, regmap = %p, addr = 0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_proc_1_reg_list\0".as_ptr()) as *const u8), ret, (*(si_pa)).chip_type, (*(si_pa)).regmap, core::ptr::read_unaligned(((&raw mut ((*(regs).wrapping_offset((i) as isize))).addr)) as *const u32)) };
                return ret;
            }
        }
    }
    return (0 as i32);
}

// source line 571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_set_chip_on(mut si_pa: *mut sipa_dev_s) -> bool {
    let mut chip_cfg: __sipa_chip_cfg = core::mem::zeroed::<__sipa_chip_cfg>();
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut startup_list: *const __sipa_param_list = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_list);
    let mut startup_regs: *mut __sipa_reg_proc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_reg_proc);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is null \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_set_chip_on\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    if (((0 as i32)) != (verify_chip_type((*(si_pa)).channel_num, (*(si_pa)).chip_type))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: chip_type(%u) is err \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_set_chip_on\0".as_ptr()) as *const u8), (*(si_pa)).chip_type) };
        return ((0 as i32)) != 0;
    }
    data = ((sipa_param_read_chip_cfg((*(si_pa)).channel_num, (*(si_pa)).chip_type, (((&raw mut (chip_cfg))) as *mut __sipa_chip_cfg))) as *mut u8);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (data)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: fw unloaded \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_set_chip_on\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    startup_list = (((((&raw mut (chip_cfg).startup)) as *mut __sipa_param_list)) as *const __sipa_param_list);
    startup_regs = (((data).wrapping_offset((core::ptr::read_unaligned(((&raw const (*(startup_list)).offset)) as *const u32)) as isize)) as *mut __sipa_reg_proc);
    if (((0 as i32)) != (sipa_regmap_proc_1_reg_list(si_pa, startup_list, startup_regs, core::ptr::read_unaligned(((&raw mut (chip_cfg).reg_val_width)) as *const u32)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_set_chip_off(mut si_pa: *mut sipa_dev_s) -> bool {
    let mut chip_cfg: __sipa_chip_cfg = core::mem::zeroed::<__sipa_chip_cfg>();
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut shutdown_list: *const __sipa_param_list = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_list);
    let mut shutdown_regs: *mut __sipa_reg_proc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_reg_proc);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is null \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_set_chip_off\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    if (((0 as i32)) != (verify_chip_type((*(si_pa)).channel_num, (*(si_pa)).chip_type))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: chip_type(%u) is err \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_set_chip_off\0".as_ptr()) as *const u8), (*(si_pa)).chip_type) };
        return ((0 as i32)) != 0;
    }
    data = ((sipa_param_read_chip_cfg((*(si_pa)).channel_num, (*(si_pa)).chip_type, (((&raw mut (chip_cfg))) as *mut __sipa_chip_cfg))) as *mut u8);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (data)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: fw unloaded \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_set_chip_off\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    shutdown_list = (((((&raw mut (chip_cfg).shutdown)) as *mut __sipa_param_list)) as *const __sipa_param_list);
    shutdown_regs = (((data).wrapping_offset((core::ptr::read_unaligned(((&raw const (*(shutdown_list)).offset)) as *const u32)) as isize)) as *mut __sipa_reg_proc);
    if (((0 as i32)) != (sipa_regmap_proc_1_reg_list(si_pa, shutdown_list, shutdown_regs, core::ptr::read_unaligned(((&raw mut (chip_cfg).reg_val_width)) as *const u32)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_get_chip_en(mut si_pa: *mut sipa_dev_s) -> bool {
    let mut val: u32 = (0 as u32);
    let mut chip_cfg: __sipa_chip_cfg = core::mem::zeroed::<__sipa_chip_cfg>();
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reg_en: *const __sipa_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_reg);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: si_pa is null \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_get_chip_en\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    if (((0 as i32)) != (verify_chip_type((*(si_pa)).channel_num, (*(si_pa)).chip_type))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: chip_type(%u) is err \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_get_chip_en\0".as_ptr()) as *const u8), (*(si_pa)).chip_type) };
        return ((0 as i32)) != 0;
    }
    data = ((sipa_param_read_chip_cfg((*(si_pa)).channel_num, (*(si_pa)).chip_type, (((&raw mut (chip_cfg))) as *mut __sipa_chip_cfg))) as *mut u8);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (data)) {
        return ((0 as i32)) != 0;
    }
    reg_en = (((((&raw mut (chip_cfg).chip_en)) as *mut __sipa_reg)) as *const __sipa_reg);
    if (((((255 as i32)) as u32)) <= (core::ptr::read_unaligned(((&raw const (*(reg_en)).addr)) as *const u32))) {
        return ((0 as i32)) != 0;
    }
    if (((0 as i32)) != (sipa_read_reg((*(si_pa)).regmap, ((core::ptr::read_unaligned(((&raw const (*(reg_en)).addr)) as *const u32)) as u8), (((&raw mut (val))) as *mut u32)))) {
        return ((0 as i32)) != 0;
    }
    if ((((val) & (core::ptr::read_unaligned(((&raw const (*(reg_en)).mask)) as *const u32)))) == (((core::ptr::read_unaligned(((&raw const (*(reg_en)).val)) as *const u32)) & (core::ptr::read_unaligned(((&raw const (*(reg_en)).mask)) as *const u32))))) {
        return ((1 as i32)) != 0;
    }
    { {
}
_printk(((b"\x016[ info][%s] %s: addr:0x%x val:0x%x mask:%x  fw_val:%x  \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_get_chip_en\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw const (*(reg_en)).addr)) as *const u32), val, core::ptr::read_unaligned(((&raw const (*(reg_en)).mask)) as *const u32), core::ptr::read_unaligned(((&raw const (*(reg_en)).val)) as *const u32)) };
    return ((0 as i32)) != 0;
}

// source line 679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_set_pvdd_limit(mut regmap: *mut regmap, mut chip_type: u32, mut ch: u32, mut vol: u32) {
    let mut chip_cfg: __sipa_chip_cfg = core::mem::zeroed::<__sipa_chip_cfg>();
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pvdd_limit: *mut __sipa_func0_to_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_func0_to_reg);
    let mut cp_ovp: i8 = (0 as i8);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap)) == (regmap)) {
        return;
    }
    if (((((((3200000 as i32)) as u32)) > (vol))) || ((((((5000000 as i32)) as u32)) < (vol)))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: voltage = %u out of range !!! \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_set_pvdd_limit\0".as_ptr()) as *const u8), vol) };
        return;
    }
    if (((0 as i32)) != (verify_chip_type(ch, chip_type))) {
        return;
    }
    data = ((sipa_param_read_chip_cfg(ch, chip_type, (((&raw mut (chip_cfg))) as *mut __sipa_chip_cfg))) as *mut u8);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (data)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: fw unloaded \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_set_pvdd_limit\0".as_ptr()) as *const u8)) };
        return;
    }
    cp_ovp = (((((({ let __a: u32 = ((vol) << (((3 as i32)) as u32)); let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((((24 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)))) as i8);
    pvdd_limit = (((&raw mut (chip_cfg).pvdd_limit)) as *mut __sipa_func0_to_reg);
    if ((((cp_ovp) as u32)) < (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).valid_range)) as *mut __sipa_val_range)).begin)) as *const u32))) {
        cp_ovp = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).valid_range)) as *mut __sipa_val_range)).begin)) as *const u32)) as i8);
    } else {
        if ((((cp_ovp) as u32)) > (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).valid_range)) as *mut __sipa_val_range)).end)) as *const u32))) {
            cp_ovp = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).valid_range)) as *mut __sipa_val_range)).end)) as *const u32)) as i8);
        }
    }
    if (((0 as i32)) != (sipa_read_reg(regmap, ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).reg)) as *mut __sipa_reg)).addr)) as *const u32)) as u8), (((&raw mut (*(((&raw mut (*(pvdd_limit)).reg)) as *mut __sipa_reg)).val)) as *mut u32)))) {
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).reg)) as *mut __sipa_reg)).val)) as *mut u32, ((((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).reg)) as *mut __sipa_reg)).val)) as *const u32)) & ((!(core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).reg)) as *mut __sipa_reg)).mask)) as *const u32)))))) | (((((((((cp_ovp) as i32)) << ((core::ptr::read_unaligned(((&raw mut (*(pvdd_limit)).bit_offset)) as *const u32)) as u32))) as u32)) & (core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).reg)) as *mut __sipa_reg)).mask)) as *const u32))))));
    if (((0 as i32)) != (sipa_write_reg(regmap, ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).reg)) as *mut __sipa_reg)).addr)) as *const u32)) as u8), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pvdd_limit)).reg)) as *mut __sipa_reg)).val)) as *const u32)))) {
        return;
    }
}

// source line 725
unsafe extern "C" fn sipa_regmap_bits_pack(mut si_pa: *mut sipa_dev_s, mut list: *const __sipa_param_list, mut regs: *mut __sipa_reg_proc, mut val_width: u32, mut buff: *mut u8, mut buff_len: u32) -> u32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut bits_total: u32 = (0 as u32);
    if (((((((((((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_list)) == (list))))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_reg_proc)) == (regs))))) || ((((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (buff))))) || ((((0 as u32)) == (buff_len)))) {
        return (0 as u32);
    }
    if ((((core::ptr::read_unaligned(((&raw const (*(list)).node_size)) as *const u32)) as u64)) != ((44u64))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: node_size(%u) != sizeof(SIPA_REG_PROC)(%lu)\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_bits_pack\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw const (*(list)).node_size)) as *const u32), (44u64)) };
        return (0 as u32);
    }
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < (core::ptr::read_unaligned(((&raw const (*(list)).num)) as *const u32)))) { break '__kf_loop_1; }
            ret = sipa_regmap_proc_1_reg(si_pa, ((((regs).wrapping_offset((j) as isize))) as *mut __sipa_reg_proc), val_width);
            if (((0 as i32)) != (ret)) {
                { {
}
_printk(((b"\x013[  err][%s] %s: ret = %d, chip_type = %u, regmap = %p, addr = 0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_bits_pack\0".as_ptr()) as *const u8), ret, (*(si_pa)).chip_type, (*(si_pa)).regmap, core::ptr::read_unaligned(((&raw mut ((*(regs).wrapping_offset((j) as isize))).addr)) as *const u32)) };
                return (0 as u32);
            }
            {
                i = ((((val_width).wrapping_sub((((1 as i32)) as u32)))) as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                    if (((((core::ptr::read_unaligned(((&raw mut ((*(regs).wrapping_offset((j) as isize))).mask)) as *const u32)) >> ((i) as u32))) & ((((1 as i32)) as u32)))) != 0 {
                        { let __lp = (((buff).wrapping_offset(({ let __a: u32 = bits_total; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((((((*((((&raw mut ((*(regs).wrapping_offset((j) as isize))).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize))) >> ((i) as u32))) & ((((1 as i32)) as u32)))) << (((((((7 as i32)) as u32)).wrapping_sub({ let __a: u32 = bits_total; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))) as u32))) as u8))); *__lp = __nv; __nv };
                        { let __old = bits_total; let __nv = (__old).wrapping_add(1); bits_total = __nv; __old };
                        if ((bits_total) > (((buff_len).wrapping_mul((((8 as i32)) as u32))))) {
                            { {
}
_printk(((b"\x013[  err][%s] %s: bits_total(%u bits) > buff_len (%u bytes) \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_bits_pack\0".as_ptr()) as *const u8), bits_total, buff_len) };
                            return (0 as u32);
                        }
                    }
                }
            }
        }
    }
    return bits_total;
}

// source line 775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_check_trimming(mut si_pa: *mut sipa_dev_s) {
    let mut chip_cfg: __sipa_chip_cfg = core::mem::zeroed::<__sipa_chip_cfg>();
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reg_list: *const __sipa_param_list = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_list);
    let mut regs: *mut __sipa_reg_proc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_reg_proc);
    let mut val_width: u32 = (0 as u32);
    let mut crc_width: u32 = (0 as u32);
    let mut trim: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut crc_buff: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut trim_bytes: u32 = (0 as u32);
    let mut crc: u16 = (0 as u16);
    let mut crc_cal: u16 = (0 as u16);
    let mut ret: u32 = ((((1 as i32)).wrapping_neg()) as u32);
    let mut i: u32 = 0 as u32;
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        return;
    }
    if (((0 as i32)) != (verify_chip_type((*(si_pa)).channel_num, (*(si_pa)).chip_type))) {
        return;
    }
    data = ((sipa_param_read_chip_cfg((*(si_pa)).channel_num, (*(si_pa)).chip_type, (((&raw mut (chip_cfg))) as *mut __sipa_chip_cfg))) as *mut u8);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (data)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: fw unloaded \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_trimming\0".as_ptr()) as *const u8)) };
        return;
    }
    usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
    val_width = core::ptr::read_unaligned(((&raw mut (chip_cfg).reg_val_width)) as *const u32);
    reg_list = (((((&raw mut (*(((&raw mut (chip_cfg).trim_regs)) as *mut __sipa_trim_regs)).efuse)) as *mut __sipa_param_list)) as *const __sipa_param_list);
    if (!((core::ptr::read_unaligned(((&raw const (*(reg_list)).num)) as *const u32)) != 0)) {
        (0 as i32);
        return;
    }
    regs = (((data).wrapping_offset((core::ptr::read_unaligned(((&raw const (*(reg_list)).offset)) as *const u32)) as isize)) as *mut __sipa_reg_proc);
    trim_bytes = sipa_regmap_bits_pack(si_pa, reg_list, regs, val_width, (((&raw mut (trim))) as *mut u8), (((32u64)) as u32));
    if (((0 as u32)) >= (trim_bytes)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: read trim regs failed! \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_trimming\0".as_ptr()) as *const u8)) };
        return;
    } else {
        trim_bytes = (({ let __a: u32 = trim_bytes; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((if ({ let __a: u32 = trim_bytes; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 { (1 as i32) } else { (0 as i32) })) as u32)));
    }
    crc_width = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (chip_cfg).trim_regs)) as *mut __sipa_trim_regs)).crc_width)) as *const u32);
    if (((16 as u64)) < (((crc_width) as u64))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: 16 < crc_width(%u)\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_trimming\0".as_ptr()) as *const u8), crc_width) };
        return;
    }
    reg_list = (((((&raw mut (*(((&raw mut (chip_cfg).trim_regs)) as *mut __sipa_trim_regs)).crc)) as *mut __sipa_param_list)) as *const __sipa_param_list);
    regs = (((data).wrapping_offset((core::ptr::read_unaligned(((&raw const (*(reg_list)).offset)) as *const u32)) as isize)) as *mut __sipa_reg_proc);
    ret = sipa_regmap_bits_pack(si_pa, reg_list, regs, val_width, (((&raw mut (crc_buff))) as *mut u8), (((4u64)) as u32));
    if ((crc_width) != (ret)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: read trim crc regs failed! crc_width = %u ret = %u\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_trimming\0".as_ptr()) as *const u8), crc_width, ret) };
        return;
    }
    match ((crc_width) as i128) {
        4 => '__kf_sw_1: {
            crc = (((((((*((((&raw mut (crc_buff))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((4 as i32)) as u32))) as u16);
            crc_cal = ((crc4_itu((((&raw mut (trim))) as *mut u8), trim_bytes)) as u16);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            crc = (((*((((&raw mut (crc_buff))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u16);
            crc_cal = ((crc8_maxim((((&raw mut (trim))) as *mut u8), trim_bytes)) as u16);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            crc = (((((((((*((((&raw mut (crc_buff))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (crc_buff))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16);
            crc_cal = crc16_maxim((((&raw mut (trim))) as *mut u8), trim_bytes);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[  err][%s] %s: crc_width(%u) unsupported! \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_trimming\0".as_ptr()) as *const u8), crc_width) };
            return;
        },
    }
    { let __lp = ((&raw mut (*(si_pa)).pa_status)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((254 as i32)) as u8))); *__lp = __nv; __nv };
    if ((((crc_cal) as i32)) != (((crc) as i32))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: ch%d check trim crc failed! crc_cal = 0x%x, crc = 0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_trimming\0".as_ptr()) as *const u8), (*(si_pa)).channel_num, ((crc_cal) as i32), ((crc) as i32)) };
        (*(si_pa)).pa_status = (((1 as i32)) as u8);
        reg_list = (((((&raw mut (*(((&raw mut (chip_cfg).trim_regs)) as *mut __sipa_trim_regs)).default_set)) as *mut __sipa_param_list)) as *const __sipa_param_list);
        regs = (((data).wrapping_offset((core::ptr::read_unaligned(((&raw const (*(reg_list)).offset)) as *const u32)) as isize)) as *mut __sipa_reg_proc);
        sipa_regmap_proc_1_reg_list(si_pa, reg_list, regs, val_width);
        return;
    } else {
        if (((*(si_pa)).chip_type) == ((((4 as i32)) as u32))) {
            reg_list = (((((&raw mut (*(((&raw mut (chip_cfg).trim_regs)) as *mut __sipa_trim_regs)).default_set)) as *mut __sipa_param_list)) as *const __sipa_param_list);
            regs = (((data).wrapping_offset((core::ptr::read_unaligned(((&raw const (*(reg_list)).offset)) as *const u32)) as isize)) as *mut __sipa_reg_proc);
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (core::ptr::read_unaligned(((&raw const (*(reg_list)).num)) as *const u32)))) { break '__kf_loop_2; }
                    if ((core::ptr::read_unaligned(((&raw mut ((*(regs).wrapping_offset((i) as isize))).addr)) as *const u32)) == ((((32 as i32)) as u32))) {
                        (*((((&raw mut ((*(regs).wrapping_offset((i) as isize))).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize)) = (((*((((&raw mut (trim))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32);
                    }
                    if ((core::ptr::read_unaligned(((&raw mut ((*(regs).wrapping_offset((i) as isize))).addr)) as *const u32)) == ((((33 as i32)) as u32))) {
                        (*((((&raw mut ((*(regs).wrapping_offset((i) as isize))).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize)) = (((*((((&raw mut (trim))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32);
                    }
                    if ((core::ptr::read_unaligned(((&raw mut ((*(regs).wrapping_offset((i) as isize))).addr)) as *const u32)) == ((((34 as i32)) as u32))) {
                        (*((((&raw mut ((*(regs).wrapping_offset((i) as isize))).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize)) = (((*((((&raw mut (trim))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32);
                        if (((((*((((&raw mut (trim))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >= ((32 as i32))) {
                            { let __lp = ((((((&raw mut ((*(regs).wrapping_offset((i) as isize))).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((32 as i32)) as u32)); *__lp = __nv; __nv };
                        } else {
                            { let __lp = ((((((&raw mut ((*(regs).wrapping_offset((i) as isize))).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((15 as i32)) as u32))); *__lp = __nv; __nv };
                        }
                    }
                    ret = ((sipa_regmap_proc_1_reg(si_pa, ((((regs).wrapping_offset((i) as isize))) as *mut __sipa_reg_proc), val_width)) as u32);
                    if (((0 as u32)) != (ret)) {
                        { {
}
_printk(((b"\x013[  err][%s] %s: ret = %d, chip_type = %u, regmap = %p, addr = 0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_check_trimming\0".as_ptr()) as *const u8), ret, (*(si_pa)).chip_type, (*(si_pa)).regmap, core::ptr::read_unaligned(((&raw mut ((*(regs).wrapping_offset((i) as isize))).addr)) as *const u32)) };
                        return;
                    }
                }
            }
        }
    }
}

// source line 907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sipa_regmap_write_sram(mut si_pa: *mut sipa_dev_s) -> bool {
    let mut chip_cfg: __sipa_chip_cfg = core::mem::zeroed::<__sipa_chip_cfg>();
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sram_list: *const __sipa_param_list = (core::ptr::null_mut::<core::ffi::c_void>() as *const __sipa_param_list);
    let mut sram_data: *mut __sipa_reg_common = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_reg_common);
    let mut ret: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut cfg_addr: u32 = 0 as u32;
    let mut data_addr: u32 = 0 as u32;
    let mut val_arry: [u16; 2] = { let mut __init: [u16; 2] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut sipa_dev_s)) == (si_pa)) {
        return ((0 as i32)) != 0;
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut regmap)) == ((*(si_pa)).regmap)) {
        { {
}
_printk(((b"\x014[ warn][%s] %s: NULL == regmap \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write_sram\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    if (((((6 as i32)) as u32)) <= ((*(si_pa)).scene)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: scene = %u, AUDIO_SCENE_NUM = %u \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write_sram\0".as_ptr()) as *const u8), (*(si_pa)).scene, (6 as i32)) };
        return ((0 as i32)) != 0;
    }
    if (((((4 as i32)) as u32)) <= ((*(si_pa)).channel_num)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: channel_num = %u, SIPA_CHANNEL_NUM = %u \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write_sram\0".as_ptr()) as *const u8), (*(si_pa)).channel_num, (4 as i32)) };
        return ((0 as i32)) != 0;
    }
    if (((0 as i32)) != (verify_chip_type((*(si_pa)).channel_num, (*(si_pa)).chip_type))) {
        return ((0 as i32)) != 0;
    }
    if (((*(si_pa)).chip_type) != ((((12 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    data = ((sipa_param_read_chip_cfg((*(si_pa)).channel_num, (*(si_pa)).chip_type, (((&raw mut (chip_cfg))) as *mut __sipa_chip_cfg))) as *mut u8);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (data)) {
        { {
}
_printk(((b"\x013[  err][%s] %s: fw unloaded \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write_sram\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    sram_list = (((((&raw mut (*(((&raw mut (chip_cfg).sram_ops)) as *mut __sipa_sram_ops)).sram)) as *mut __sipa_param_list)) as *const __sipa_param_list);
    cfg_addr = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (chip_cfg).sram_ops)) as *mut __sipa_sram_ops)).cfg_addr)) as *const u32);
    data_addr = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (chip_cfg).sram_ops)) as *mut __sipa_sram_ops)).data_addr)) as *const u32);
    sram_data = (((data).wrapping_offset((core::ptr::read_unaligned(((&raw const (*(sram_list)).offset)) as *const u32)) as isize)) as *mut __sipa_reg_common);
    if ((sram_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut __sipa_reg_common))) {
        { {
}
_printk(((b"\x013[  err][%s] %s: channel %d sram_data is NULL \n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write_sram\0".as_ptr()) as *const u8), (*(si_pa)).channel_num) };
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (core::ptr::read_unaligned(((&raw const (*(sram_list)).num)) as *const u32)))) { break '__kf_loop_1; }
            memset((((((&raw mut (val_arry))) as *mut u16)) as *mut core::ffi::c_void), (0 as i32), (4u64));
            (*((((&raw mut (val_arry))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut ((*(sram_data).wrapping_offset((i) as isize))).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize))) >> (((16 as i32)) as u32))) as u16);
            (*((((&raw mut (val_arry))) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (((*((((&raw mut ((*(sram_data).wrapping_offset((i) as isize))).val)) as *mut u32)).wrapping_offset(((*(si_pa)).scene) as isize))) as u16);
            ret = ((regmap_write((*(si_pa)).regmap, cfg_addr, ((core::ptr::read_unaligned(((&raw mut ((*(sram_data).wrapping_offset((i) as isize))).addr)) as *const u32)) | ((((128 as i32)) as u32))))) as u8);
            if (((0 as i32)) != (((ret) as i32))) {
                { {
}
_printk(((b"\x014[ warn][%s] %s: ret = %d, chip_type = %u, regmap = %p, addr = 0x%x, value = %d\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write_sram\0".as_ptr()) as *const u8), ((ret) as i32), (*(si_pa)).chip_type, (*(si_pa)).regmap, cfg_addr, core::ptr::read_unaligned(((&raw mut ((*(sram_data).wrapping_offset((i) as isize))).addr)) as *const u32)) };
                continue '__kf_loop_1;
            }
            ret = ((regmap_write((*(si_pa)).regmap, data_addr, (((*((((&raw mut (val_arry))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as u32))) as u8);
            if (((0 as i32)) != (((ret) as i32))) {
                { {
}
_printk(((b"\x014[ warn][%s] %s: ret = %d, chip_type = %u, regmap = %p, val = 0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write_sram\0".as_ptr()) as *const u8), ((ret) as i32), (*(si_pa)).chip_type, (*(si_pa)).regmap, (((*((((&raw mut (val_arry))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) };
                continue '__kf_loop_1;
            }
            ret = ((regmap_write((*(si_pa)).regmap, cfg_addr, core::ptr::read_unaligned(((&raw mut ((*(sram_data).wrapping_offset((i) as isize))).addr)) as *const u32))) as u8);
            if (((0 as i32)) != (((ret) as i32))) {
                { {
}
_printk(((b"\x014[ warn][%s] %s: ret = %d, chip_type = %u, regmap = %p, addr = 0x%x, value = %d\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write_sram\0".as_ptr()) as *const u8), ((ret) as i32), (*(si_pa)).chip_type, (*(si_pa)).regmap, cfg_addr, core::ptr::read_unaligned(((&raw mut ((*(sram_data).wrapping_offset((i) as isize))).addr)) as *const u32)) };
                continue '__kf_loop_1;
            }
            ret = ((regmap_write((*(si_pa)).regmap, data_addr, (((*((((&raw mut (val_arry))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as u32))) as u8);
            if (((0 as i32)) != (((ret) as i32))) {
                { {
}
_printk(((b"\x014[ warn][%s] %s: ret = %d, chip_type = %u, regmap = %p, val = 0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_regmap\0".as_ptr()) as *mut u8), ((b"sipa_regmap_write_sram\0".as_ptr()) as *const u8), ((ret) as i32), (*(si_pa)).chip_type, (*(si_pa)).regmap, (((*((((&raw mut (val_arry))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
                continue '__kf_loop_1;
            }
        }
    }
    return ((1 as i32)) != 0;
}

