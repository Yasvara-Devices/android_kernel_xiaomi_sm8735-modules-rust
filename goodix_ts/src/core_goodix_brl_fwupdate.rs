// ===========================================================================
// LAYER 1: Module Core Logic — goodix_brl_fwupdate
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_brl_fwupdate.c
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
    pub static mut update_bra: update_info_t = unsafe { { let mut __init: update_info_t = core::mem::zeroed();
__init.header_size = (256 as i32);
__init.subsys_info_offset = (36 as i32);
__init.isp_ram_reg = (((99328 as i32)) as u32);
__init.flash_cmd_reg = (((66560 as i32)) as u32);
__init.isp_buffer_reg = (((66576 as i32)) as u32);
__init.config_data_reg = (((253952 as i32)) as u32);
__init.misctl_reg = (((55303 as i32)) as u32);
__init.watch_dog_reg = (((52308 as i32)) as u32);
__init.config_id_reg = (((65646 as i32)) as u32);
__init.enable_misctl_val = (((8 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut update_brb: update_info_t = unsafe { { let mut __init: update_info_t = core::mem::zeroed();
__init.header_size = (512 as i32);
__init.subsys_info_offset = (42 as i32);
__init.isp_ram_reg = (((356352 as i32)) as u32);
__init.flash_cmd_reg = (((78848 as i32)) as u32);
__init.isp_buffer_reg = (((78864 as i32)) as u32);
__init.config_data_reg = (((262144 as i32)) as u32);
__init.misctl_reg = (((55307 as i32)) as u32);
__init.watch_dog_reg = (((53332 as i32)) as u32);
__init.config_id_reg = (((65654 as i32)) as u32);
__init.enable_misctl_val = (((64 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut update_brd: update_info_t = unsafe { { let mut __init: update_info_t = core::mem::zeroed();
__init.header_size = (512 as i32);
__init.subsys_info_offset = (42 as i32);
__init.isp_ram_reg = (((145408 as i32)) as u32);
__init.flash_cmd_reg = (((74752 as i32)) as u32);
__init.isp_buffer_reg = (((74768 as i32)) as u32);
__init.config_data_reg = (((253952 as i32)) as u32);
__init.misctl_reg = (((55300 as i32)) as u32);
__init.watch_dog_reg = (((53312 as i32)) as u32);
__init.config_id_reg = (((65654 as i32)) as u32);
__init.enable_misctl_val = (((544210944 as i32)) as u32);
__init } };
    pub static mut goodix_fw_update_ctrl: fw_update_ctrl = unsafe { core::mem::zeroed() };
    pub static mut goodix_sysfs_update: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"update_en\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(goodix_sysfs_update_en_store);
__init } };
    pub static mut goodix_sysfs_result: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"result\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(goodix_sysfs_result_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut goodix_fwu_attrs: [*mut attribute; 2] = unsafe { { let mut __init: [*mut attribute; 2] = core::mem::zeroed();
__init[0] = (((&raw mut (goodix_sysfs_update).attr)) as *mut attribute);
__init[1] = (((&raw mut (goodix_sysfs_result).attr)) as *mut attribute);
__init } };
}
pub use __globals::update_bra;
pub use __globals::update_brb;
pub use __globals::update_brd;
use __globals::goodix_fw_update_ctrl;
use __globals::goodix_sysfs_update;
use __globals::goodix_sysfs_result;
use __globals::goodix_fwu_attrs;

// source line 272
unsafe extern "C" fn goodix_fw_update_reset(mut delay: i32) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (*((goodix_fw_update_ctrl).core_data)).hw_ops;
    return (((*(hw_ops)).reset).unwrap_unchecked())((goodix_fw_update_ctrl).core_data, delay);
}

// source line 280
unsafe extern "C" fn get_fw_version_info(mut fw_version: *mut goodix_fw_version) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (*((goodix_fw_update_ctrl).core_data)).hw_ops;
    return (((*(hw_ops)).read_version).unwrap_unchecked())((goodix_fw_update_ctrl).core_data, fw_version);
}

// source line 289
unsafe extern "C" fn goodix_reg_write(mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (*((goodix_fw_update_ctrl).core_data)).hw_ops;
    return (((*(hw_ops)).write).unwrap_unchecked())((goodix_fw_update_ctrl).core_data, addr, data, len);
}

// source line 299
unsafe extern "C" fn goodix_reg_read(mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut hw_ops: *mut goodix_ts_hw_ops = (*((goodix_fw_update_ctrl).core_data)).hw_ops;
    return (((*(hw_ops)).read).unwrap_unchecked())((goodix_fw_update_ctrl).core_data, addr, data, len);
}

// source line 319
unsafe extern "C" fn goodix_parse_firmware(mut fw_data: *mut firmware_data) -> i32 {
    let mut firmware: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut fw_summary: *mut firmware_summary = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_summary);
    let mut i: u32 = 0 as u32;
    let mut fw_offset: u32 = 0 as u32;
    let mut info_offset: u32 = 0 as u32;
    let mut checksum: u32 = 0 as u32;
    let mut ic_type: i32 = 0 as i32;
    let mut subsys_info_offset: i32 = 0 as i32;
    let mut header_size: i32 = 0 as i32;
    let mut r: i32 = 0 as i32;
    '__lbl_err_size: {
        ic_type = (*((*((goodix_fw_update_ctrl).core_data)).bus)).ic_type;
        subsys_info_offset = (*((goodix_fw_update_ctrl).update_info)).subsys_info_offset;
        header_size = (*((goodix_fw_update_ctrl).update_info)).header_size;
        r = (0 as i32);
        fw_summary = (((&raw mut (*(fw_data)).fw_summary)) as *mut firmware_summary);
        if ((((goodix_fw_update_ctrl).mode) & ((16 as i32)))) != 0 {
            firmware = (((*(fw_data)).fw_sysfs) as *const firmware);
        } else {
            firmware = (*(fw_data)).firmware;
        }
        if (((*(firmware)).size) < (((subsys_info_offset) as u64))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Invalid firmware size:%zu\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (342 as i32), (*(firmware)).size) };
            r = ((22 as i32)).wrapping_neg();
            break '__lbl_err_size;
        }
        memcpy(((fw_summary) as *mut core::ffi::c_void), (((*(firmware)).data) as *const core::ffi::c_void), (1162u64));
        firmware_summary::__fld_set_size(((fw_summary) as *mut firmware_summary), firmware_summary::__fld_get_size(((fw_summary) as *const firmware_summary)));
        if (((*(firmware)).size) != (((((firmware_summary::__fld_get_size(((fw_summary) as *const firmware_summary))).wrapping_add((((8 as i32)) as u32)))) as u64))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Bad firmware, size not match, %zu != %d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (353 as i32), (*(firmware)).size, ((firmware_summary::__fld_get_size(((fw_summary) as *const firmware_summary))).wrapping_add((((8 as i32)) as u32)))) };
            r = ((22 as i32)).wrapping_neg();
            break '__lbl_err_size;
        }
        {
            { { let __v: u32 = (((8 as i32)) as u32); i = __v; __v }; { let __v: u32 = (0 as u32); checksum = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv }; }
                if !(((((i) as u64)) < ((*(firmware)).size))) { break '__kf_loop_1; }
                { let __old = checksum; let __nv = __old.wrapping_add((((((((*((*(firmware)).data).wrapping_offset((i) as isize))) as i32)).wrapping_add((((((*((*(firmware)).data).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32)); checksum = __nv; __nv };
            }
        }
        firmware_summary::__fld_set_checksum(((fw_summary) as *mut firmware_summary), firmware_summary::__fld_get_checksum(((fw_summary) as *const firmware_summary)));
        if ((checksum) != (firmware_summary::__fld_get_checksum(((fw_summary) as *const firmware_summary)))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Bad firmware, cheksum error\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (365 as i32)) };
            r = ((22 as i32)).wrapping_neg();
            break '__lbl_err_size;
        }
        if (((((*(fw_summary)).subsys_num) as i32)) > ((47 as i32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Bad firmware, invalid subsys num: %d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (372 as i32), (((*(fw_summary)).subsys_num) as i32)) };
            r = ((22 as i32)).wrapping_neg();
            break '__lbl_err_size;
        }
        fw_offset = ((header_size) as u32);
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(fw_summary)).subsys_num) as u32)))) { break '__kf_loop_2; }
                info_offset = ((((subsys_info_offset) as u32)).wrapping_add(((i).wrapping_mul((((10 as i32)) as u32)))));
                ((*(((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))).r#type = (*((*(firmware)).data).wrapping_offset((info_offset) as isize));
                ((*(((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))).size = __le32_to_cpup((((((((((*(firmware)).data).wrapping_offset((((info_offset).wrapping_add((((1 as i32)) as u32)))) as isize))) as *const u8)) as *mut u32)) as *const u32));
                ((*(((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))).flash_addr = __le32_to_cpup((((((((((*(firmware)).data).wrapping_offset((((info_offset).wrapping_add((((5 as i32)) as u32)))) as isize))) as *const u8)) as *mut u32)) as *const u32));
                if ((((fw_offset) as u64)) > ((*(firmware)).size)) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Sybsys offset exceed Firmware size\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (390 as i32)) };
                    break '__lbl_err_size;
                }
                ((*(((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))).data = ((*(firmware)).data).wrapping_offset((fw_offset) as isize);
                { let __old = fw_offset; let __nv = __old.wrapping_add(((*(((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))).size); fw_offset = __nv; __nv };
            }
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware package protocol: V%u\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (398 as i32), (((*(fw_summary)).protocol_ver) as i32)) };
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware PID:GT%s\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (399 as i32), (((&raw mut (*(fw_summary)).fw_pid)) as *mut u8)) };
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware VID:%*ph\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (400 as i32), (4 as i32), (((&raw mut (*(fw_summary)).fw_vid)) as *mut u8)) };
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware chip type:0x%02X\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (401 as i32), (((*(fw_summary)).chip_type) as i32)) };
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware bus type:%s\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (403 as i32), (if ((((((*(fw_summary)).bus_type) as i32)) & ((1 as i32)))) != 0 { ((b"SPI\0".as_ptr()) as *mut u8) } else { ((b"I2C\0".as_ptr()) as *mut u8) })) };
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware size:%u\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (404 as i32), firmware_summary::__fld_get_size(((fw_summary) as *const firmware_summary))) };
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware subsystem num:%u\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (405 as i32), (((*(fw_summary)).subsys_num) as i32)) };
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(fw_summary)).subsys_num) as u32)))) { break '__kf_loop_3; }
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] ------------------------------------------\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (408 as i32)) };
                    }
                }
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Index:%d\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (409 as i32), i) };
                    }
                }
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Subsystem type:%02X\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (410 as i32), ((((*(((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))).r#type) as i32)) };
                    }
                }
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Subsystem size:%u\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (411 as i32), ((*(((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))).size) };
                    }
                }
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Subsystem flash_addr:%08X\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (413 as i32), ((*(((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))).flash_addr) };
                    }
                }
                {
                    if debug_log_flag {
                        { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] Subsystem Ptr:%p\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (414 as i32), ((*(((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))).data) };
                    }
                }
            }
        }
        if (((((((*(fw_summary)).chip_type) as i32)) == ((150 as i32)))) && (((ic_type) != ((4 as i32))))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] ic type mismatch!\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (419 as i32)) };
            r = ((22 as i32)).wrapping_neg();
        } else {
            if (((((((*(fw_summary)).chip_type) as i32)) == ((151 as i32)))) && (((ic_type) != ((5 as i32))))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] ic type mismatch!\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (423 as i32)) };
                r = ((22 as i32)).wrapping_neg();
            } else {
                if (((((((*(fw_summary)).chip_type) as i32)) == ((152 as i32)))) && (((ic_type) != ((6 as i32))))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] ic type mismatch!\n\0".as_ptr()) as *const u8), ((b"goodix_parse_firmware\0".as_ptr()) as *const u8), (427 as i32)) };
                    r = ((22 as i32)).wrapping_neg();
                }
            }
        }
    } // label: err_size
    return r;
    0 as i32
}

// source line 442
unsafe extern "C" fn goodix_fw_version_compare(mut fwu_ctrl: *mut fw_update_ctrl) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut fw_version: goodix_fw_version = core::mem::zeroed::<goodix_fw_version>();
    let mut fw_summary: *mut firmware_summary = (((&raw mut ((*(fwu_ctrl)).fw_data).fw_summary)) as *mut firmware_summary);
    let mut config_id_reg: u32 = (*((goodix_fw_update_ctrl).update_info)).config_id_reg;
    let mut file_cfg_id: u32 = 0 as u32;
    let mut ic_cfg_id: u32 = 0 as u32;
    ret = get_fw_version_info((((&raw mut (fw_version))) as *mut goodix_fw_version));
    if (ret) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((memcmp((((((&raw mut (fw_version).rom_pid)) as *mut u8)) as *const core::ffi::c_void), ((b"NOCODE\0".as_ptr()) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0))) || ((!((memcmp((((((&raw mut (fw_version).patch_pid)) as *mut u8)) as *const core::ffi::c_void), ((b"NOCODE\0".as_ptr()) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] there is no code in the chip\n\0".as_ptr()) as *const u8), ((b"goodix_fw_version_compare\0".as_ptr()) as *const u8), (458 as i32)) };
        return (1 as i32);
    }
    if (memcmp((((((&raw mut (fw_version).patch_pid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(fw_summary)).fw_pid)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u64))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Product ID mismatch:%s != %s\n\0".as_ptr()) as *const u8), ((b"goodix_fw_version_compare\0".as_ptr()) as *const u8), (464 as i32), (((&raw mut (fw_version).patch_pid)) as *mut u8), (((&raw mut (*(fw_summary)).fw_pid)) as *mut u8)) };
        return (2 as i32);
    }
    ret = memcmp((((((&raw mut (fw_version).patch_vid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(fw_summary)).fw_vid)) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] active firmware version:%*ph\n\0".as_ptr()) as *const u8), ((b"goodix_fw_version_compare\0".as_ptr()) as *const u8), (471 as i32), (4 as i32), (((&raw mut (fw_version).patch_vid)) as *mut u8)) };
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] firmware file version: %*ph\n\0".as_ptr()) as *const u8), ((b"goodix_fw_version_compare\0".as_ptr()) as *const u8), (473 as i32), (4 as i32), (((&raw mut (*(fw_summary)).fw_vid)) as *mut u8)) };
        return (3 as i32);
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] fw_version equal\n\0".as_ptr()) as *const u8), ((b"goodix_fw_version_compare\0".as_ptr()) as *const u8), (476 as i32)) };
    if ((!((*(fwu_ctrl)).ic_config).is_null()) && ((((*((*(fwu_ctrl)).ic_config)).len) > ((0 as i32))))) {
        file_cfg_id = goodix_get_file_config_id((((&raw mut (*((*(fwu_ctrl)).ic_config)).data)) as *mut u8));
        goodix_reg_read(config_id_reg, (((((&raw mut (ic_cfg_id))) as *mut u32)) as *mut u8), (((4u64)) as u32));
        if ((ic_cfg_id) != (file_cfg_id)) {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ic_cfg_id:0x%x != file_cfg_id:0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_fw_version_compare\0".as_ptr()) as *const u8), (486 as i32), ic_cfg_id, file_cfg_id) };
            return (4 as i32);
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] config_id equal\n\0".as_ptr()) as *const u8), ((b"goodix_fw_version_compare\0".as_ptr()) as *const u8), (489 as i32)) };
    }
    return (0 as i32);
}

// source line 505
unsafe extern "C" fn goodix_reg_write_confirm(mut addr: u32, mut data: *mut u8, mut len: u32) -> i32 {
    let mut cfm: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cfm_buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut r: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        cfm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if ((((len) as u64)) > ((32u64))) {
            cfm = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(cfm).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
        } else {
            cfm = (((((((&raw mut (cfm_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                r = goodix_reg_write(addr, data, len);
                if ((r) < ((0 as i32))) {
                    break '__lbl_exit;
                }
                r = goodix_reg_read(addr, cfm, len);
                if ((r) < ((0 as i32))) {
                    break '__lbl_exit;
                }
                if (memcmp(((data) as *const core::ffi::c_void), ((cfm) as *const core::ffi::c_void), ((len) as u64))) != 0 {
                    r = ((22 as i32)).wrapping_neg();
                    continue '__kf_loop_1;
                } else {
                    r = (0 as i32);
                    break '__kf_loop_1;
                }
            }
        }
    } // label: exit
    if ((cfm) != ((((((((&raw mut (cfm_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8))) {
        kfree(((cfm) as *const core::ffi::c_void));
    }
    return r;
    0 as i32
}

// source line 551
unsafe extern "C" fn goodix_load_isp(mut fw_data: *mut firmware_data) -> i32 {
    let mut isp_fw_version: goodix_fw_version = core::mem::zeroed::<goodix_fw_version>();
    let mut fw_isp: *mut fw_subsys_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fw_subsys_info);
    let mut isp_ram_reg: u32 = (*((goodix_fw_update_ctrl).update_info)).isp_ram_reg;
    let mut reg_val: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut r: i32 = 0 as i32;
    memset((((((&raw mut (isp_fw_version))) as *mut goodix_fw_version)) as *mut core::ffi::c_void), (0 as i32), (28u64));
    fw_isp = ((((((firmware_summary::__fld_ptr_subsys((((&raw mut (*(fw_data)).fw_summary)) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset(((0 as i32)) as isize))) as *mut fw_subsys_info);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Loading ISP start\n\0".as_ptr()) as *const u8), ((b"goodix_load_isp\0".as_ptr()) as *const u8), (562 as i32)) };
    r = goodix_reg_write_confirm(isp_ram_reg, (((*(fw_isp)).data) as *mut u8), (*(fw_isp)).size);
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Loading ISP error\n\0".as_ptr()) as *const u8), ((b"goodix_load_isp\0".as_ptr()) as *const u8), (566 as i32)) };
        return r;
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Success send ISP data\n\0".as_ptr()) as *const u8), ((b"goodix_load_isp\0".as_ptr()) as *const u8), (570 as i32)) };
    memset((((((&raw mut (reg_val))) as *mut u8)) as *mut core::ffi::c_void), (85 as i32), (((8 as i32)) as u64));
    r = goodix_reg_write_confirm((((65536 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((8 as i32)) as u32));
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed set REG_CPU_RUN_FROM flag\n\0".as_ptr()) as *const u8), ((b"goodix_load_isp\0".as_ptr()) as *const u8), (576 as i32)) };
        return r;
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Success write [8]0x55 to 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_load_isp\0".as_ptr()) as *const u8), (579 as i32), (65536 as i32)) };
    if (goodix_fw_update_reset((100 as i32))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] reset abnormal\n\0".as_ptr()) as *const u8), ((b"goodix_load_isp\0".as_ptr()) as *const u8), (582 as i32)) };
    }
    if (get_fw_version_info((((&raw mut (isp_fw_version))) as *mut goodix_fw_version))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed read isp version\n\0".as_ptr()) as *const u8), ((b"goodix_load_isp\0".as_ptr()) as *const u8), (585 as i32)) };
        return ((2 as i32)).wrapping_neg();
    }
    if (memcmp((((((((((&raw mut (isp_fw_version).patch_pid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"ISP\0".as_ptr()) as *const core::ffi::c_void), (((3 as i32)) as u64))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] patch id error %c%c%c != %s\n\0".as_ptr()) as *const u8), ((b"goodix_load_isp\0".as_ptr()) as *const u8), (591 as i32), (((*((((&raw mut (isp_fw_version).patch_pid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (isp_fw_version).patch_pid)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (isp_fw_version).patch_pid)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32), ((b"ISP\0".as_ptr()) as *mut u8)) };
        return ((3 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] ISP running successfully\n\0".as_ptr()) as *const u8), ((b"goodix_load_isp\0".as_ptr()) as *const u8), (594 as i32)) };
    return (0 as i32);
}

// source line 604
unsafe extern "C" fn goodix_update_prepare(mut fwu_ctrl: *mut fw_update_ctrl) -> i32 {
    let mut misctl_reg: u32 = (*((*(fwu_ctrl)).update_info)).misctl_reg;
    let mut watch_dog_reg: u32 = (*((*(fwu_ctrl)).update_info)).watch_dog_reg;
    let mut enable_misctl_val: u32 = (*((*(fwu_ctrl)).update_info)).enable_misctl_val;
    let mut reg_val: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut temp_buf: [u8; 64] = { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut retry: i32 = (20 as i32);
    let mut r: i32 = 0 as i32;
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] firmware update, reset\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (615 as i32)) };
    if (goodix_fw_update_reset((5 as i32))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] reset abnormal\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (617 as i32)) };
    }
    retry = (100 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
            (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
            r = goodix_reg_write((((2 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((2 as i32)) as u32));
            { let __old = r; let __nv = (__old | (goodix_reg_read((((8192 as i32)) as u32), (((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((4 as i32)) as u32)))); r = __nv; __nv };
            { let __old = r; let __nv = (__old | (goodix_reg_read((((8192 as i32)) as u32), (((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8), (((4 as i32)) as u32)))); r = __nv; __nv };
            { let __old = r; let __nv = (__old | (goodix_reg_read((((8192 as i32)) as u32), (((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8), (((4 as i32)) as u32)))); r = __nv; __nv };
            if (((((((!((r) != 0))) && ((!((memcmp((((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0))))) && ((!((memcmp((((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0))))) && ((!((memcmp((((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)))) {
                break '__kf_loop_1;
            }
            usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] retry hold cpu %d\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (634 as i32), retry) };
            {
                if debug_log_flag {
                    { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] data:%*ph\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (635 as i32), (12 as i32), (((&raw mut (temp_buf))) as *mut u8)) };
                }
            }
        }
        if !(({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __nv }) != 0) { break '__kf_loop_1; }
    }
    if (!((retry) != 0)) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to hold CPU, return =%d\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (638 as i32), r) };
        return ((1 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Success hold CPU\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (641 as i32)) };
    if (((*((*((*(fwu_ctrl)).core_data)).bus)).ic_type) == ((6 as i32))) {
        goodix_reg_write(misctl_reg, (((((&raw mut (enable_misctl_val))) as *mut u32)) as *mut u8), (((4 as i32)) as u32));
    } else {
        goodix_reg_write(misctl_reg, (((((&raw mut (enable_misctl_val))) as *mut u32)) as *mut u8), (((1 as i32)) as u32));
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] enbale misctl clock\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (648 as i32)) };
    if (((*((*((*(fwu_ctrl)).core_data)).bus)).ic_type) == ((4 as i32))) {
        retry = (20 as i32);
        '__kf_loop_2: loop {
            '__kf_dw_2: {
                (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((149 as i32)) as u8);
                r = goodix_reg_write((((52312 as i32)) as u32), (((&raw mut (reg_val))) as *mut u8), (((1 as i32)) as u32));
                { let __old = r; let __nv = (__old | (goodix_reg_read((((52312 as i32)) as u32), (((&raw mut (temp_buf))) as *mut u8), (((1 as i32)) as u32)))); r = __nv; __nv };
                if (((!((r) != 0))) && ((((((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((1 as i32))))) {
                    break '__kf_loop_2;
                }
                usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] retry %d enable esd key, 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (661 as i32), retry, (((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) };
            }
            if !(({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __nv }) != 0) { break '__kf_loop_2; }
        }
        if (!((retry) != 0)) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to enable esd key, return =%d\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (664 as i32), r) };
            return ((2 as i32)).wrapping_neg();
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success enable esd key\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (667 as i32)) };
    }
    (*((((&raw mut (reg_val))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
    r = goodix_reg_write(watch_dog_reg, (((&raw mut (reg_val))) as *mut u8), (((1 as i32)) as u32));
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] disable watch dog\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (673 as i32)) };
    r = goodix_load_isp((((&raw mut (*(fwu_ctrl)).fw_data)) as *mut firmware_data));
    if ((r) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed load and run isp\n\0".as_ptr()) as *const u8), ((b"goodix_update_prepare\0".as_ptr()) as *const u8), (678 as i32)) };
    }
    return r;
}

// source line 686
unsafe extern "C" fn goodix_send_flash_cmd(mut flash_cmd: *mut goodix_flash_cmd) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut tmp_cmd: goodix_flash_cmd = core::mem::zeroed::<goodix_flash_cmd>();
    let mut flash_cmd_reg: u32 = (*((goodix_fw_update_ctrl).update_info)).flash_cmd_reg;
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] try send flash cmd:%*ph\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (693 as i32), (((16u64)) as i32), (((&raw mut (*(flash_cmd)).buf)) as *mut u8)) };
    memset((((((&raw mut (tmp_cmd).buf)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    ret = goodix_reg_write(flash_cmd_reg, (((&raw mut (*(flash_cmd)).buf)) as *mut u8), (((16u64)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed send flash cmd %d\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (698 as i32), ret) };
        return ret;
    }
    retry = (5 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (retry))) { break '__kf_loop_1; }
            ret = goodix_reg_read(flash_cmd_reg, (((&raw mut (tmp_cmd).buf)) as *mut u8), (((16u64)) as u32));
            if (((!((ret) != 0))) && (((((goodix_flash_cmd::__fld_get_ack((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32)) == ((238 as i32))))) {
                break '__kf_loop_1;
            }
            usleep_range((((5000 as i32)) as u64), (((5100 as i32)) as u64));
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] flash cmd ack error retry %d, ack 0x%x, ret %d\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (710 as i32), i, ((goodix_flash_cmd::__fld_get_ack((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32), ret) };
        }
    }
    if ((((goodix_flash_cmd::__fld_get_ack((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32)) != ((238 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] flash cmd ack error, ack 0x%x, ret %d\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (714 as i32), ((goodix_flash_cmd::__fld_get_ack((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32), ret) };
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] data:%*ph\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (715 as i32), (((16u64)) as i32), (((&raw mut (tmp_cmd).buf)) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] flash cmd ack check pass\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (718 as i32)) };
    msleep((((50 as i32)) as u32));
    retry = (20 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (retry))) { break '__kf_loop_2; }
            ret = goodix_reg_read(flash_cmd_reg, (((&raw mut (tmp_cmd).buf)) as *mut u8), (((16u64)) as u32));
            if (((((!((ret) != 0))) && (((((goodix_flash_cmd::__fld_get_ack((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32)) == ((238 as i32)))))) && (((((goodix_flash_cmd::__fld_get_status((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32)) == ((238 as i32))))) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] flash status check pass\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (727 as i32)) };
                return (0 as i32);
            }
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] flash cmd status not ready, retry %d, ack 0x%x, status 0x%x, ret %d\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (732 as i32), i, ((goodix_flash_cmd::__fld_get_ack((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32), ((goodix_flash_cmd::__fld_get_status((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32), ret) };
            usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
        }
    }
    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] flash cmd status error %d, ack 0x%x, status 0x%x, ret %d\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (737 as i32), i, ((goodix_flash_cmd::__fld_get_ack((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32), ((goodix_flash_cmd::__fld_get_status((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32), ret) };
    if (ret) != 0 {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] reason: bus or paltform error\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (739 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    match ((((goodix_flash_cmd::__fld_get_status((((&raw mut (tmp_cmd))) as *const goodix_flash_cmd))) as i32)) as i128) {
        34 => '__kf_sw_3: {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] data check pass, but failed get follow-up results\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (745 as i32)) };
            return ((14 as i32)).wrapping_neg();
        },
        51 => '__kf_sw_3: {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] data check failed, please retry\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (748 as i32)) };
            return ((11 as i32)).wrapping_neg();
        },
        68 => '__kf_sw_3: {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] flash target addr error, please check\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (751 as i32)) };
            return ((14 as i32)).wrapping_neg();
        },
        85 => '__kf_sw_3: {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] flash data write err, please retry\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (754 as i32)) };
            return ((11 as i32)).wrapping_neg();
        },
        _ => '__kf_sw_3: {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] unknown status\n\0".as_ptr()) as *const u8), ((b"goodix_send_flash_cmd\0".as_ptr()) as *const u8), (757 as i32)) };
            return ((14 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 762
unsafe extern "C" fn goodix_flash_package(mut subsys_type: u8, mut pkg: *mut u8, mut flash_addr: u32, mut pkg_len: u16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut flash_cmd: goodix_flash_cmd = core::mem::zeroed::<goodix_flash_cmd>();
    let mut isp_buffer_reg: u32 = (*((goodix_fw_update_ctrl).update_info)).isp_buffer_reg;
    retry = (2 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            ret = goodix_reg_write(isp_buffer_reg, pkg, ((pkg_len) as u32));
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to write firmware packet\n\0".as_ptr()) as *const u8), ((b"goodix_flash_package\0".as_ptr()) as *const u8), (773 as i32)) };
                return ret;
            }
            goodix_flash_cmd::__fld_set_status((((&raw mut (flash_cmd))) as *mut goodix_flash_cmd), (0 as u8));
            goodix_flash_cmd::__fld_set_ack((((&raw mut (flash_cmd))) as *mut goodix_flash_cmd), (0 as u8));
            goodix_flash_cmd::__fld_set_len((((&raw mut (flash_cmd))) as *mut goodix_flash_cmd), (((11 as i32)) as u8));
            goodix_flash_cmd::__fld_set_cmd((((&raw mut (flash_cmd))) as *mut goodix_flash_cmd), (((187 as i32)) as u8));
            goodix_flash_cmd::__fld_set_fw_type((((&raw mut (flash_cmd))) as *mut goodix_flash_cmd), subsys_type);
            goodix_flash_cmd::__fld_set_fw_len((((&raw mut (flash_cmd))) as *mut goodix_flash_cmd), pkg_len);
            goodix_flash_cmd::__fld_set_fw_addr((((&raw mut (flash_cmd))) as *mut goodix_flash_cmd), flash_addr);
            goodix_append_checksum((((((((&raw mut (flash_cmd).buf)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (9 as i32), (0 as i32));
            ret = goodix_send_flash_cmd((((&raw mut (flash_cmd))) as *mut goodix_flash_cmd));
            if (!((ret) != 0)) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success write package to 0x%x, len %d\n\0".as_ptr()) as *const u8), ((b"goodix_flash_package\0".as_ptr()) as *const u8), (791 as i32), flash_addr, ((((pkg_len) as i32)).wrapping_sub((4 as i32)))) };
                return (0 as i32);
            }
        }
        if !(((((ret) == (((11 as i32)).wrapping_neg()))) && (({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __nv }) != 0))) { break '__kf_loop_1; }
    }
    return ret;
}

// source line 809
unsafe extern "C" fn goodix_flash_subsystem(mut subsys: *mut fw_subsys_info) -> i32 {
    let mut data_size: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut total_size: u32 = 0 as u32;
    let mut subsys_base_addr: u32 = (*(subsys)).flash_addr;
    let mut fw_packet: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut r: i32 = (0 as i32);
    total_size = (*(subsys)).size;
    fw_packet = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4100 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4100 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(fw_packet).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed alloc memory\n\0".as_ptr()) as *const u8), ((b"goodix_flash_subsystem\0".as_ptr()) as *const u8), (826 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    offset = (0 as u32);
    '__kf_loop_1: while ((total_size) > ((0 as u32))) {
        data_size = (if ((total_size) > ((((4096 as i32)) as u32))) { (((4096 as i32)) as u32) } else { total_size });
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Flash firmware to %08x,size:%u bytes\n\0".as_ptr()) as *const u8), ((b"goodix_flash_subsystem\0".as_ptr()) as *const u8), (835 as i32), ((subsys_base_addr).wrapping_add(offset)), data_size) };
        memcpy(((fw_packet) as *mut core::ffi::c_void), (((((((*(subsys)).data).wrapping_offset((offset) as isize))) as *const u8)) as *const core::ffi::c_void), ((data_size) as u64));
        goodix_append_checksum(fw_packet, ((data_size) as i32), (1 as i32));
        r = goodix_flash_package((*(subsys)).r#type, fw_packet, ((subsys_base_addr).wrapping_add(offset)), ((((data_size).wrapping_add((((4 as i32)) as u32)))) as u16));
        if (r) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed flash to %08x,size:%u bytes\n\0".as_ptr()) as *const u8), ((b"goodix_flash_subsystem\0".as_ptr()) as *const u8), (846 as i32), ((subsys_base_addr).wrapping_add(offset)), data_size) };
            break '__kf_loop_1;
        }
        { let __old = offset; let __nv = __old.wrapping_add(data_size); offset = __nv; __nv };
        { let __old = total_size; let __nv = __old.wrapping_sub(data_size); total_size = __nv; __nv };
    }
    kfree(((fw_packet) as *const core::ffi::c_void));
    return r;
}

// source line 863
unsafe extern "C" fn goodix_flash_firmware(mut fw_ctrl: *mut fw_update_ctrl) -> i32 {
    let mut fw_data: *mut firmware_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_data);
    let mut fw_summary: *mut firmware_summary = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware_summary);
    let mut fw_x: *mut fw_subsys_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fw_subsys_info);
    let mut subsys_cfg: fw_subsys_info = core::mem::zeroed::<fw_subsys_info>();
    let mut config_data_reg: u32 = 0 as u32;
    let mut retry: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut r: i32 = 0 as i32;
    let mut fw_num: i32 = 0 as i32;
    '__lbl_exit_flash: {
        fw_data = (((&raw mut (*(fw_ctrl)).fw_data)) as *mut firmware_data);
        subsys_cfg = { let mut __init: fw_subsys_info = core::mem::zeroed();
__init.r#type = (0 as u8);
__init };
        config_data_reg = (*((*(fw_ctrl)).update_info)).config_data_reg;
        retry = (3 as i32);
        r = (0 as i32);
        fw_summary = (((&raw mut (*(fw_data)).fw_summary)) as *mut firmware_summary);
        fw_num = (((*(fw_summary)).subsys_num) as i32);
        if ((!((*(fw_ctrl)).ic_config).is_null()) && (((*((*(fw_ctrl)).ic_config)).len) != 0)) {
            (subsys_cfg).data = (((((&raw mut (*((*(fw_ctrl)).ic_config)).data)) as *mut u8)) as *const u8);
            (subsys_cfg).size = (((*((*(fw_ctrl)).ic_config)).len) as u32);
            (subsys_cfg).flash_addr = config_data_reg;
            (subsys_cfg).r#type = (((4 as i32)) as u8);
            r = goodix_flash_subsystem((((&raw mut (subsys_cfg))) as *mut fw_subsys_info));
            if (r) != 0 {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed flash config with ISP, %d\n\0".as_ptr()) as *const u8), ((b"goodix_flash_firmware\0".as_ptr()) as *const u8), (888 as i32), r) };
                return r;
            }
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success flash config with ISP\n\0".as_ptr()) as *const u8), ((b"goodix_flash_firmware\0".as_ptr()) as *const u8), (891 as i32)) };
        }
        {
            i = (1 as i32);
            '__kf_loop_1: while ((((i) < (fw_num))) && ((retry) != 0)) {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] --- Start to flash subsystem[%d] ---\n\0".as_ptr()) as *const u8), ((b"goodix_flash_firmware\0".as_ptr()) as *const u8), (895 as i32), i) };
                fw_x = ((((((firmware_summary::__fld_ptr_subsys(((fw_summary) as *mut firmware_summary))) as *mut fw_subsys_info)).wrapping_offset((i) as isize))) as *mut fw_subsys_info);
                r = goodix_flash_subsystem(fw_x);
                if ((r) == ((0 as i32))) {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] --- End flash subsystem[%d]: OK ---\n\0".as_ptr()) as *const u8), ((b"goodix_flash_firmware\0".as_ptr()) as *const u8), (899 as i32), i) };
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                } else {
                    if ((r) == (((11 as i32)).wrapping_neg())) {
                        { let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old };
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] --- End flash subsystem%d: Fail, errno:%d, retry:%d ---\n\0".as_ptr()) as *const u8), ((b"goodix_flash_firmware\0".as_ptr()) as *const u8), (904 as i32), i, r, (((3 as i32)).wrapping_sub(retry))) };
                    } else {
                        if ((r) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] --- End flash subsystem%d: Fatal error:%d exit ---\n\0".as_ptr()) as *const u8), ((b"goodix_flash_firmware\0".as_ptr()) as *const u8), (907 as i32), i, r) };
                            break '__lbl_exit_flash;
                        }
                    }
                }
            }
        }
    } // label: exit_flash
    return r;
    0 as i32
}

// source line 922
unsafe extern "C" fn goodix_update_finish(mut fwu_ctrl: *mut fw_update_ctrl) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (goodix_fw_update_reset((100 as i32))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] reset abnormal\n\0".as_ptr()) as *const u8), ((b"goodix_update_finish\0".as_ptr()) as *const u8), (927 as i32)) };
    }
    ret = goodix_fw_version_compare(fwu_ctrl);
    if ((((ret) == ((0 as i32)))) || (((ret) == ((4 as i32))))) {
        return (0 as i32);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 941
unsafe extern "C" fn goodix_fw_update_proc(mut fwu_ctrl: *mut fw_update_ctrl) -> i32 {
    let mut retry0: i32 = 0 as i32;
    let mut retry1: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                retry0 = (2 as i32);
                retry1 = (2 as i32);
                ret = (0 as i32);
                ret = goodix_parse_firmware((((&raw mut (*(fwu_ctrl)).fw_data)) as *mut firmware_data));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
                if (!(((((*(fwu_ctrl)).mode) & ((1 as i32)))) != 0)) {
                    ret = goodix_fw_version_compare(fwu_ctrl);
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] need to upgrade\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_proc\0".as_ptr()) as *const u8), (954 as i32)) };
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: start_update
            1 => {
                (*(fwu_ctrl)).status = (((1 as i32)) as u32);
                '__kf_loop_1: loop {
                    '__kf_dw_1: {
                        ret = goodix_update_prepare(fwu_ctrl);
                        if (ret) != 0 {
                            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed prepare ISP, retry %d\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_proc\0".as_ptr()) as *const u8), (963 as i32), (((2 as i32)).wrapping_sub(retry0))) };
                        }
                    }
                    if !((((ret) != 0) && ((({ let __old = retry0; let __nv = (__old).wrapping_sub(1); retry0 = __nv; __nv }) > ((0 as i32)))))) { break '__kf_loop_1; }
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to prepare ISP, exit update:%d\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_proc\0".as_ptr()) as *const u8), (967 as i32), ret) };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                (*(fwu_ctrl)).status = (((2 as i32)) as u32);
                ret = goodix_flash_firmware(fwu_ctrl);
                if ((((ret) < ((0 as i32)))) && ((({ let __old = retry1; let __nv = (__old).wrapping_sub(1); retry1 = __nv; __nv }) > ((0 as i32))))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Bus error, retry firmware update:%d\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_proc\0".as_ptr()) as *const u8), (976 as i32), (((2 as i32)).wrapping_sub(retry1))) };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] flash fw data enter error, ret:%d\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_proc\0".as_ptr()) as *const u8), (980 as i32), ret) };
                } else {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] flash fw data success, need check version\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_proc\0".as_ptr()) as *const u8), (982 as i32)) };
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: err_fw_prepare
            2 => {
                ret = goodix_update_finish(fwu_ctrl);
                if (!((ret) != 0)) {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware update successfully\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_proc\0".as_ptr()) as *const u8), (987 as i32)) };
                } else {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Firmware update failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_proc\0".as_ptr()) as *const u8), (989 as i32), ret) };
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1001
unsafe extern "C" fn goodix_sysfs_update_en_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut mode: i32 = (0 as i32);
    let mut fw_ctrl: *mut fw_update_ctrl = (((&raw mut (goodix_fw_update_ctrl))) as *mut fw_update_ctrl);
    if (((!(!(buf).is_null()))) || (((count) <= ((0 as u64))))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"goodix_sysfs_update_en_store\0".as_ptr()) as *const u8), (1010 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((!(!(fw_ctrl).is_null()))) || ((!(((*(fw_ctrl)).initialized) != 0)))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] fw module uninit\n\0".as_ptr()) as *const u8), ((b"goodix_sysfs_update_en_store\0".as_ptr()) as *const u8), (1014 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] set update mode:0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_sysfs_update_en_store\0".as_ptr()) as *const u8), (1018 as i32), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        mode = (19 as i32);
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((50 as i32))) {
            mode = (67 as i32);
        } else {
            if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((53 as i32))) {
                mode = (17 as i32);
            } else {
                if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((54 as i32))) {
                    mode = (65 as i32);
                } else {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] invalid update mode:0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_sysfs_update_en_store\0".as_ptr()) as *const u8), (1030 as i32), (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) };
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
            }
        }
    }
    ret = goodix_do_fw_update((core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config), mode);
    if (!((ret) != 0)) {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success do update work\n\0".as_ptr()) as *const u8), ((b"goodix_sysfs_update_en_store\0".as_ptr()) as *const u8), (1036 as i32)) };
        return ((count) as i64);
    }
    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed do fw update work\n\0".as_ptr()) as *const u8), ((b"goodix_sysfs_update_en_store\0".as_ptr()) as *const u8), (1039 as i32)) };
    return ((((22 as i32)).wrapping_neg()) as i64);
}

// source line 1048
unsafe extern "C" fn goodix_sysfs_fwimage_store(mut file: *mut file, mut kobj: *mut kobject, mut attr: *const bin_attribute, mut buf: *mut u8, mut pos: i64, mut count: u64) -> i64 {
    let mut fw: *mut *mut firmware = (((&raw mut ((goodix_fw_update_ctrl).fw_data).fw_sysfs)) as *mut *mut firmware);
    if (((*(fw))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware))) {
        (*(fw)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut firmware);
        if (((*(fw))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        (*((*(fw)))).data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((((307200 as i32)) as u64));
    {
    }
} else {
    _res = vmalloc_noprof((((307200 as i32)) as u64));
}
_res } }) as *const u8);
        if (((*((*(fw)))).data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
            kfree((((*(fw))) as *const core::ffi::c_void));
            (*(fw)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware);
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
    }
    if ((((((pos) as u64)).wrapping_add(count))) > ((((307200 as i32)) as u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    memcpy((((((((((*((*(fw)))).data).wrapping_offset((pos) as isize))) as *const u8)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    (*((*(fw)))).size = ((((pos) as u64)).wrapping_add(count));
    return ((count) as i64);
}

// source line 1076
unsafe extern "C" fn goodix_sysfs_result_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut fw_ctrl: *mut fw_update_ctrl = (((&raw mut (goodix_fw_update_ctrl))) as *mut fw_update_ctrl);
    let mut str: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut r: i32 = ((22 as i32)).wrapping_neg();
    if (!(!(fw_ctrl).is_null())) {
        return ((r) as i64);
    }
    match (((*(fw_ctrl)).status) as i128) {
        1 => '__kf_sw_1: {
            scnprintf((((&raw mut (str))) as *mut u8), (32 as u64), ((b"preparing\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            scnprintf((((&raw mut (str))) as *mut u8), (32 as u64), ((b"updating\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            scnprintf((((&raw mut (str))) as *mut u8), (32 as u64), ((b"success\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            scnprintf((((&raw mut (str))) as *mut u8), (32 as u64), ((b"failed\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            scnprintf((((&raw mut (str))) as *mut u8), (32 as u64), ((b"notwork\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
    r = snprintf(buf, (4096 as u64), ((b"result:%s  spend_time:%dms\n\0".as_ptr()) as *const u8), (((&raw mut (str))) as *mut u8), (*(fw_ctrl)).spend_time);
    return ((r) as i64);
}

// source line 1122
unsafe extern "C" fn goodix_fw_sysfs_init(mut core_data: *mut goodix_ts_core, mut fw_ctrl: *mut fw_update_ctrl) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    (*(fw_ctrl)).kobj = kobject_create_and_add(((b"fwupdate\0".as_ptr()) as *const u8), (((&raw mut ((*((*(core_data)).pdev)).dev).kobj)) as *mut kobject));
    if (!(!((*(fw_ctrl)).kobj).is_null())) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed create sub dir for fwupdate\n\0".as_ptr()) as *const u8), ((b"goodix_fw_sysfs_init\0".as_ptr()) as *const u8), (1130 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u64)) < ((2 as u64)))) && ((!((ret) != 0))))) { break '__kf_loop_1; }
            ret = sysfs_create_file((*(fw_ctrl)).kobj, (((*((((&raw mut (goodix_fwu_attrs))) as *mut *mut attribute)).wrapping_offset((i) as isize))) as *const attribute));
        }
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed create fwu sysfs files\n\0".as_ptr()) as *const u8), ((b"goodix_fw_sysfs_init\0".as_ptr()) as *const u8), (1138 as i32)) };
        '__kf_loop_2: while (({ let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv }) >= ((0 as i32))) {
            sysfs_remove_file((*(fw_ctrl)).kobj, (((*((((&raw mut (goodix_fwu_attrs))) as *mut *mut attribute)).wrapping_offset((i) as isize))) as *const attribute));
        }
        kobject_put((*(fw_ctrl)).kobj);
        return ((22 as i32)).wrapping_neg();
    }
    (((*(fw_ctrl)).attr_fwimage).attr).name = ((b"fwimage\0".as_ptr()) as *const u8);
    (((*(fw_ctrl)).attr_fwimage).attr).mode = (((436 as i32)) as u16);
    ((*(fw_ctrl)).attr_fwimage).size = (0 as u64);
    ((*(fw_ctrl)).attr_fwimage).write = Some(goodix_sysfs_fwimage_store);
    ret = sysfs_create_bin_file((*(fw_ctrl)).kobj, (((((&raw mut (*(fw_ctrl)).attr_fwimage)) as *mut bin_attribute)) as *const bin_attribute));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed create fwimage bin node, %d\n\0".as_ptr()) as *const u8), ((b"goodix_fw_sysfs_init\0".as_ptr()) as *const u8), (1152 as i32), ret) };
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_3; }
                sysfs_remove_file((*(fw_ctrl)).kobj, (((*((((&raw mut (goodix_fwu_attrs))) as *mut *mut attribute)).wrapping_offset((i) as isize))) as *const attribute));
            }
        }
        kobject_put((*(fw_ctrl)).kobj);
    }
    return ret;
}

// source line 1161
unsafe extern "C" fn goodix_fw_sysfs_remove() {
    let mut fw_ctrl: *mut fw_update_ctrl = (((&raw mut (goodix_fw_update_ctrl))) as *mut fw_update_ctrl);
    let mut i: i32 = 0 as i32;
    sysfs_remove_bin_file((*(fw_ctrl)).kobj, (((((&raw mut (*(fw_ctrl)).attr_fwimage)) as *mut bin_attribute)) as *const bin_attribute));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            sysfs_remove_file((*(fw_ctrl)).kobj, (((*((((&raw mut (goodix_fwu_attrs))) as *mut *mut attribute)).wrapping_offset((i) as isize))) as *const attribute));
        }
    }
    kobject_put((*(fw_ctrl)).kobj);
}

// source line 1183
unsafe extern "C" fn goodix_request_firmware(mut fw_data: *mut firmware_data, mut name: *const u8) -> i32 {
    let mut fw_ctrl: *mut fw_update_ctrl = { {
}
(((((((fw_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fw_update_ctrl) };
    let mut dev: *mut device = (((&raw mut (*((*((*(fw_ctrl)).core_data)).pdev)).dev)) as *mut device);
    let mut r: i32 = 0 as i32;
    let mut retry: i32 = (3 as i32);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Request firmware image [%s]\n\0".as_ptr()) as *const u8), ((b"goodix_request_firmware\0".as_ptr()) as *const u8), (1192 as i32), name) };
    '__kf_loop_1: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
        r = request_firmware((((&raw mut (*(fw_data)).firmware)) as *mut *const firmware), name, dev);
        if (!((r) != 0)) {
            break '__kf_loop_1;
        }
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] get fw bin retry:[%d]\n\0".as_ptr()) as *const u8), ((b"goodix_request_firmware\0".as_ptr()) as *const u8), (1198 as i32), (((3 as i32)).wrapping_sub(retry))) };
        msleep((((200 as i32)) as u32));
    }
    if ((retry) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Firmware image [%s] not available,errno:%d\n\0".as_ptr()) as *const u8), ((b"goodix_request_firmware\0".as_ptr()) as *const u8), (1202 as i32), name, r) };
        return r;
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware image [%s] is ready\n\0".as_ptr()) as *const u8), ((b"goodix_request_firmware\0".as_ptr()) as *const u8), (1206 as i32), name) };
    return (0 as i32);
}

// source line 1214
#[inline(always)]
unsafe extern "C" fn goodix_release_firmware(mut fw_data: *mut firmware_data) {
    if !((*(fw_data)).firmware).is_null() {
        release_firmware((*(fw_data)).firmware);
        (*(fw_data)).firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    }
}

// source line 1222
unsafe extern "C" fn goodix_fw_update_thread(mut data: *mut core::ffi::c_void) -> i32 {
    let mut fwu_ctrl: *mut fw_update_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fw_update_ctrl);
    let mut start: i64 = 0 as i64;
    let mut end: i64 = 0 as i64;
    let mut r: i32 = 0 as i32;
    '__lbl_out: {
        fwu_ctrl = ((data) as *mut fw_update_ctrl);
        r = ((22 as i32)).wrapping_neg();
        start = ktime_get();
        (*(fwu_ctrl)).spend_time = (0 as i32);
        (*(fwu_ctrl)).status = (0 as u32);
        mutex_lock((((&raw mut (*(fwu_ctrl)).mutex)) as *mut mutex));
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] notify update start\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_thread\0".as_ptr()) as *const u8), (1233 as i32)) };
            }
        }
        goodix_ts_blocking_notify((0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if ((((*(fwu_ctrl)).mode) & ((64 as i32)))) != 0 {
            { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Firmware request update starts\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_thread\0".as_ptr()) as *const u8), (1237 as i32)) };
            r = goodix_request_firmware((((&raw mut (*(fwu_ctrl)).fw_data)) as *mut firmware_data), (((((&raw mut (*(fwu_ctrl)).fw_name)) as *mut u8)) as *const u8));
            if ((r) < ((0 as i32))) {
                break '__lbl_out;
            }
        } else {
            if ((((*(fwu_ctrl)).mode) & ((16 as i32)))) != 0 {
                if (!(!(((*(fwu_ctrl)).fw_data).fw_sysfs).is_null())) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Invalid firmware from sysfs\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_thread\0".as_ptr()) as *const u8), (1244 as i32)) };
                    r = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                if (((*(((*(fwu_ctrl)).fw_data).fw_sysfs)).size) < ((((4096 as i32)) as u64))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Invalid firmware size[%ld] from sysfs\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_thread\0".as_ptr()) as *const u8), (1250 as i32), (*(((*(fwu_ctrl)).fw_data).fw_sysfs)).size) };
                    vfree((((*(((*(fwu_ctrl)).fw_data).fw_sysfs)).data) as *const core::ffi::c_void));
                    kfree(((((*(fwu_ctrl)).fw_data).fw_sysfs) as *const core::ffi::c_void));
                    ((*(fwu_ctrl)).fw_data).fw_sysfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware);
                    r = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
            } else {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] unknown update mode 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_thread\0".as_ptr()) as *const u8), (1258 as i32), (*(fwu_ctrl)).mode) };
                r = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        {
            if debug_log_flag {
                { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] start update proc\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_thread\0".as_ptr()) as *const u8), (1264 as i32)) };
            }
        }
        r = goodix_fw_update_proc(fwu_ctrl);
        if ((((*(fwu_ctrl)).mode) & ((16 as i32)))) != 0 {
            vfree((((*(((*(fwu_ctrl)).fw_data).fw_sysfs)).data) as *const core::ffi::c_void));
            kfree(((((*(fwu_ctrl)).fw_data).fw_sysfs) as *const core::ffi::c_void));
            ((*(fwu_ctrl)).fw_data).fw_sysfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut firmware);
        } else {
            if ((((*(fwu_ctrl)).mode) & ((64 as i32)))) != 0 {
                goodix_release_firmware((((&raw mut (*(fwu_ctrl)).fw_data)) as *mut firmware_data));
            }
        }
    } // label: out
    (*(fwu_ctrl)).mode = (0 as i32);
    mutex_unlock((((&raw mut (*(fwu_ctrl)).mutex)) as *mut mutex));
    if (r) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] fw update failed, %d\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_thread\0".as_ptr()) as *const u8), (1280 as i32), r) };
        (*(fwu_ctrl)).status = (((4 as i32)) as u32);
        goodix_ts_blocking_notify((((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] fw update success\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_thread\0".as_ptr()) as *const u8), (1284 as i32)) };
        (*(fwu_ctrl)).status = (((3 as i32)) as u32);
        goodix_ts_blocking_notify((((2 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    end = ktime_get();
    (*(fwu_ctrl)).spend_time = ((ktime_to_ms(((end).wrapping_sub(start)))) as i32);
    return r;
    0 as i32
}

// source line 1295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_do_fw_update(mut ic_config: *mut goodix_ic_config, mut mode: i32) -> i32 {
    let mut fwu_thrd: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut fwu_ctrl: *mut fw_update_ctrl = (((&raw mut (goodix_fw_update_ctrl))) as *mut fw_update_ctrl);
    let mut ret: i32 = 0 as i32;
    if (!(((*(fwu_ctrl)).initialized) != 0)) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] fw mode uninit\n\0".as_ptr()) as *const u8), ((b"goodix_do_fw_update\0".as_ptr()) as *const u8), (1302 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(fwu_ctrl)).mode = mode;
    (*(fwu_ctrl)).ic_config = ic_config;
    {
        if debug_log_flag {
            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] fw update mode 0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_do_fw_update\0".as_ptr()) as *const u8), (1308 as i32), mode) };
        }
    }
    if ((((*(fwu_ctrl)).mode) & ((2 as i32)))) != 0 {
        ret = goodix_fw_update_thread(((fwu_ctrl) as *mut core::ffi::c_void));
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] fw update return %d\n\0".as_ptr()) as *const u8), ((b"goodix_do_fw_update\0".as_ptr()) as *const u8), (1311 as i32), ret) };
        return ret;
    }
    fwu_thrd = { let mut __k: *mut task_struct = kthread_create_on_node(Some(goodix_fw_update_thread), ((fwu_ctrl) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"goodix-fwu\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
    if IS_ERR_OR_NULL(((fwu_thrd) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed to create update thread:%ld\n\0".as_ptr()) as *const u8), ((b"goodix_do_fw_update\0".as_ptr()) as *const u8), (1319 as i32), __kforge_ptr_err(((fwu_thrd) as *const core::ffi::c_void))) };
        return ((14 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success create fw update thread\n\0".as_ptr()) as *const u8), ((b"goodix_do_fw_update\0".as_ptr()) as *const u8), (1322 as i32)) };
    return (0 as i32);
}

// source line 1326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_fw_update_init(mut core_data: *mut goodix_ts_core) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((!(!(core_data).is_null()))) || ((!(!((*(core_data)).hw_ops).is_null())))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] core_data && hw_ops cann't be null\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_init\0".as_ptr()) as *const u8), (1331 as i32)) };
        return ((19 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (goodix_fw_update_ctrl).mutex)) as *mut mutex), ((b"&goodix_fw_update_ctrl.mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (goodix_fw_update_ctrl).core_data = core_data;
    (goodix_fw_update_ctrl).mode = (0 as i32);
    sized_strscpy((((&raw mut (goodix_fw_update_ctrl).fw_name)) as *mut u8), (((((&raw mut ((*(core_data)).board_data).fw_name)) as *mut u8)) as *const u8), (32 as u64));
    ret = goodix_fw_sysfs_init(core_data, (((&raw mut (goodix_fw_update_ctrl))) as *mut fw_update_ctrl));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed create fwupate sysfs node\n\0".as_ptr()) as *const u8), ((b"goodix_fw_update_init\0".as_ptr()) as *const u8), (1344 as i32)) };
        return ret;
    }
    if (((*((*(core_data)).bus)).ic_type) == ((4 as i32))) {
        (goodix_fw_update_ctrl).update_info = (((&raw mut (update_bra))) as *mut update_info_t);
    } else {
        if (((*((*(core_data)).bus)).ic_type) == ((5 as i32))) {
            (goodix_fw_update_ctrl).update_info = (((&raw mut (update_brb))) as *mut update_info_t);
        } else {
            (goodix_fw_update_ctrl).update_info = (((&raw mut (update_brd))) as *mut update_info_t);
        }
    }
    (goodix_fw_update_ctrl).initialized = (1 as i32);
    return (0 as i32);
}

// source line 1358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_fw_update_uninit() {
    if (!(((goodix_fw_update_ctrl).initialized) != 0)) {
        return;
    }
    mutex_lock((((&raw mut (goodix_fw_update_ctrl).mutex)) as *mut mutex));
    goodix_fw_sysfs_remove();
    (goodix_fw_update_ctrl).initialized = (0 as i32);
    mutex_unlock((((&raw mut (goodix_fw_update_ctrl).mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (goodix_fw_update_ctrl).mutex)) as *mut mutex));
}

