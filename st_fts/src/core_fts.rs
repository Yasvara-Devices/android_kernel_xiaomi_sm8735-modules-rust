// ===========================================================================
// LAYER 1: Module Core Logic — fts
// Source: qcom/opensource/touch-drivers/st/fts.c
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
    pub static mut tag: [u8; 8] = [91u8, 32u8, 70u8, 84u8, 83u8, 32u8, 93u8, 0u8];
    #[unsafe(no_mangle)]
    pub static mut fts_ts_phys: [u8; 64] = [0 as u8; 64];
    pub static mut typeOfComand: [u32; 32] = unsafe { { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (0 as u32);
__init } };
    pub static mut numberParameters: i32 = 0 as i32;
    pub static mut feature_feasibility: i32 = (((2147483654 as u32)) as i32);
    pub static mut active_panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    pub static mut dev_attr_fwupdate: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fwupdate\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(fts_fwupdate_show);
__init.store = Some(fts_fwupdate_store);
__init } };
    pub static mut dev_attr_appid: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"appid\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(fts_appid_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_mode_active: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"mode_active\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(fts_mode_active_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_fw_file_test: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fw_file_test\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(fts_fw_test_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_stm_fts_cmd: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"stm_fts_cmd\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(stm_fts_cmd_show);
__init.store = Some(stm_fts_cmd_store);
__init } };
    pub static mut dev_attr_feature_enable: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"feature_enable\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(fts_feature_enable_show);
__init.store = Some(fts_feature_enable_store);
__init } };
    pub static mut fts_attr_group: [*mut attribute; 7] = unsafe { { let mut __init: [*mut attribute; 7] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_fwupdate).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_appid).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_mode_active).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_fw_file_test).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_stm_fts_cmd).attr)) as *mut attribute);
__init[5] = (((&raw mut (dev_attr_feature_enable).attr)) as *mut attribute);
__init[6] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut fts_of_match_table: [of_device_id; 3] = unsafe { { let mut __init: [of_device_id; 3] = core::mem::zeroed();
__init[0].compatible[0] = 115u8;
__init[0].compatible[1] = 116u8;
__init[0].compatible[2] = 44u8;
__init[0].compatible[3] = 102u8;
__init[0].compatible[4] = 116u8;
__init[0].compatible[5] = 115u8;
__init[1].compatible[0] = 115u8;
__init[1].compatible[1] = 116u8;
__init[1].compatible[2] = 44u8;
__init[1].compatible[3] = 102u8;
__init[1].compatible[4] = 116u8;
__init[1].compatible[5] = 115u8;
__init[1].compatible[6] = 50u8;
__init } };
    pub static fts_device_id: [i2c_device_id; 2] = unsafe { { let mut __init: [i2c_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 102u8;
__init[0].name[1] = 116u8;
__init[0].name[2] = 115u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static mut fts_i2c_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.driver.name = ((b"fts\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((((&raw mut (fts_of_match_table))) as *mut of_device_id)) as *const of_device_id);
__init.probe = Some(st_fts_i2c_probe);
__init.remove = Some(st_fts_i2c_remove);
__init.id_table = (((&raw const (fts_device_id))) as *const i2c_device_id);
__init } };
    pub static mut fts_spi_driver: spi_driver = unsafe { { let mut __init: spi_driver = core::mem::zeroed();
__init.driver.name = ((b"fts\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((((&raw mut (fts_of_match_table))) as *mut of_device_id)) as *const of_device_id);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.probe = Some(st_fts_spi_probe);
__init.remove = Some(st_fts_spi_remove);
__init } };
}
pub use __globals::tag;
pub use __globals::fts_ts_phys;
use __globals::typeOfComand;
use __globals::numberParameters;
use __globals::feature_feasibility;
use __globals::active_panel;
use __globals::dev_attr_fwupdate;
use __globals::dev_attr_appid;
use __globals::dev_attr_mode_active;
use __globals::dev_attr_fw_file_test;
use __globals::dev_attr_stm_fts_cmd;
use __globals::dev_attr_feature_enable;
use __globals::fts_attr_group;
use __globals::fts_of_match_table;
use __globals::fts_device_id;
use __globals::fts_i2c_driver;
use __globals::fts_spi_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, fts_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, fts_driver_exit");

// source line 215
#[inline(always)]
unsafe extern "C" fn fts_crash_cleaner_register(mut info: *mut fts_ts_info) {
}

// source line 216
#[inline(always)]
unsafe extern "C" fn fts_crash_cleaner_unregister(mut info: *mut fts_ts_info) {
}

// source line 224
unsafe extern "C" fn st_register_for_panel_events(mut dp: *mut device_node, mut info: *mut fts_ts_info) -> i32 {
    let mut cookie: *mut core::ffi::c_void = panel_event_notifier_register((((1 as i32)) as u32), (0 as u32), active_panel, Some(st_ts_panel_notifier_callback), ((info) as *mut core::ffi::c_void));
    if (!(!(cookie).is_null())) {
        { {
}
_printk(((b"\x013Failed to register for panel events\n\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    logError((0 as i32), ((b"%s %s registered for panel notifications panel: 0x%x\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_register_for_panel_events\0".as_ptr()) as *const u8), active_panel);
    (*(info)).notifier_cookie = cookie;
    return (0 as i32);
}

// source line 252
unsafe extern "C" fn release_all_touches(mut info: *mut fts_ts_info) {
    let mut r#type: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            input_mt_slot((*(info)).input_dev, i);
            input_mt_report_slot_state((*(info)).input_dev, r#type, ((0 as i32)) != 0);
            input_report_abs((*(info)).input_dev, (((57 as i32)) as u32), ((1 as i32)).wrapping_neg());
        }
    }
    input_sync((*(info)).input_dev);
    (*(info)).touch_id = (0 as u64);
}

// source line 314
unsafe extern "C" fn fts_fwupdate_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut mode: [i32; 2] = core::mem::zeroed::<[i32; 2]>();
    let mut path: [u8; 120] = core::mem::zeroed::<[u8; 120]>();
    let mut info: *mut fts_ts_info = ((dev_get_drvdata(((dev) as *const device))) as *mut fts_ts_info);
    (*((((&raw mut (mode))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (0 as i32);
    (*((((&raw mut (mode))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (1 as i32);
    if ((sscanf(buf, ((b"%100s %d %d\0".as_ptr()) as *const u8), (((&raw mut (path))) as *mut u8), (((((((&raw mut (mode))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32), (((((((&raw mut (mode))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as *mut i32))) >= ((1 as i32))) {
        logError((1 as i32), ((b"%s fts_fwupdate_store: file = %s, force = %d, keep_cx = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((&raw mut (path))) as *mut u8), (*((((&raw mut (mode))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (mode))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)));
        ret = flashProcedure(info, (((((&raw mut (path))) as *mut u8)) as *const u8), (*((((&raw mut (mode))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (mode))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)));
        (*(info)).fwupdate_stat = ret;
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s  %s Unable to upgrade firmware! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fwupdate_store\0".as_ptr()) as *const u8), ret);
        } else {
            if ((((!(info).is_null()) && (((((*(info)).ready) as i32)) != 0))) && (((ret) == ((0 as i32))))) {
                queue_work((*(info)).event_wq, (((&raw mut (*(info)).resume_work)) as *mut work_struct));
            }
        }
    } else {
        logError((1 as i32), ((b"%s  %s Wrong number of parameters! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fwupdate_store\0".as_ptr()) as *const u8), (((2147483654 as u32)) as i32));
    }
    return ((count) as i64);
}

// source line 348
unsafe extern "C" fn fts_fwupdate_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut info: *mut fts_ts_info = ((dev_get_drvdata(((dev) as *const device))) as *mut fts_ts_info);
    return ((snprintf(buf, (((14 as i32)) as u64), ((b"{ %08X }\n\0".as_ptr()) as *const u8), (*(info)).fwupdate_stat)) as i64);
}

// source line 366
unsafe extern "C" fn fts_appid_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut error: i32 = 0 as i32;
    let mut temp: [u8; 100] = core::mem::zeroed::<[u8; 100]>();
    let mut info: *mut fts_ts_info = ((dev_get_drvdata(((dev) as *const device))) as *mut fts_ts_info);
    error = snprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), printHex(((b"EXT Release = \0".as_ptr()) as *mut u8), (((&raw mut ((*(info)).systemInfo).u8_releaseInfo)) as *mut u8), (8 as i32), (((&raw mut (temp))) as *mut u8)));
    return ((error) as i64);
}

// source line 397
unsafe extern "C" fn fts_mode_active_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut info: *mut fts_ts_info = ((dev_get_drvdata(((dev) as *const device))) as *mut fts_ts_info);
    logError((1 as i32), ((b"%s Current mode active = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(info)).mode);
    return ((snprintf(buf, (((14 as i32)) as u64), ((b"{ %08X }\n\0".as_ptr()) as *const u8), (*(info)).mode)) as i64);
}

// source line 411
unsafe extern "C" fn fts_fw_test_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut fw: Firmware = core::mem::zeroed::<Firmware>();
    let mut ret: i32 = 0 as i32;
    let mut temp: [u8; 100] = { let mut __init: [u8; 100] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut info: *mut fts_ts_info = ((dev_get_drvdata(((dev) as *const device))) as *mut fts_ts_info);
    (fw).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ret = readFwFile(info, ((b"st_fts.ftb\0".as_ptr()) as *const u8), (((&raw mut (fw))) as *mut Firmware), (0 as i32));
    if ((ret) < ((0 as i32))) {
        logError((1 as i32), ((b"%s Error during reading FW file! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ret);
    } else {
        logError((1 as i32), ((b"%s %s, size = %d bytes\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), printHex(((b"EXT Release = \0".as_ptr()) as *mut u8), (((&raw mut ((*(info)).systemInfo).u8_releaseInfo)) as *mut u8), (8 as i32), (((&raw mut (temp))) as *mut u8)), (fw).data_size);
    }
    kfree((((fw).data) as *const core::ffi::c_void));
    return (0 as i64);
}

// source line 561
unsafe extern "C" fn check_feature_feasibility(mut info: *mut fts_ts_info, mut feature: u32) -> i32 {
    let mut res: i32 = (0 as i32);
    match ((feature) as i128) {
        3 => '__kf_sw_1: {
            if (((*(info)).cover_enabled) == ((1 as i32))) {
                res = (((2147483654 as u32)) as i32);
                logError((1 as i32), ((b"%s %s: Feature not allowed when in Cover mode! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"check_feature_feasibility\0".as_ptr()) as *const u8), res);
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if (((*(info)).gesture_enabled) == ((1 as i32))) {
                res = (((2147483654 as u32)) as i32);
                logError((1 as i32), ((b"%s %s: Feature not allowed when Gestures enabled! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"check_feature_feasibility\0".as_ptr()) as *const u8), res);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            logError((1 as i32), ((b"%s %s: Feature Allowed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"check_feature_feasibility\0".as_ptr()) as *const u8));
        },
    }
    return res;
}

// source line 648
unsafe extern "C" fn fts_feature_enable_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut info: *mut fts_ts_info = ((dev_get_drvdata(((dev) as *const device))) as *mut fts_ts_info);
    let mut p: *mut u8 = ((buf) as *mut u8);
    let mut temp: u32 = 0 as u32;
    let mut temp2: u32 = 0 as u32;
    let mut res: i32 = (0 as i32);
    if (({ let __a: u64 = ((((count).wrapping_sub((((2 as i32)) as u64)))).wrapping_add((((1 as i32)) as u64))); let __b: u64 = (((3 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) != ((((1 as i32)) as u64))) {
        logError((1 as i32), ((b"%s fts_feature_enable: Number of parameter wrong! %d > %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), { let __a: u64 = ((((count).wrapping_sub((((2 as i32)) as u64)))).wrapping_add((((1 as i32)) as u64))); let __b: u64 = (((3 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (1 as i32));
    } else {
        if ((sscanf(((p) as *const u8), ((b"%02X %02X \0".as_ptr()) as *const u8), (((&raw mut (temp))) as *mut u32), (((&raw mut (temp2))) as *mut u32))) == ((2 as i32))) {
            { let __old = p; let __nv = __old.wrapping_offset(((3 as i32)) as isize); p = __nv; __nv };
            res = check_feature_feasibility(info, temp);
            if ((res) >= ((0 as i32))) {
                match ((temp) as i128) {
                    2 => '__kf_sw_1: {
                        (*(info)).charger_enabled = ((temp2) as i32);
                        logError((1 as i32), ((b"%s fts_feature_enable: Charger Enabled = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(info)).charger_enabled);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        logError((1 as i32), ((b"%s fts_feature_enable: Feature %08X not valid! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), temp, (((2147483654 as u32)) as i32));
                        res = (((2147483654 as u32)) as i32);
                    },
                }
                feature_feasibility = res;
            }
            if ((feature_feasibility) >= ((0 as i32))) {
                feature_feasibility = fts_mode_handler(info, (1 as i32));
            } else {
                logError((1 as i32), ((b"%s %s: Call echo XX 00/01 > feature_enable with a correct feature value (XX)! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_feature_enable_store\0".as_ptr()) as *const u8), res);
            }
        } else {
            logError((1 as i32), ((b"%s %s: Error when reading with sscanf!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_feature_enable_store\0".as_ptr()) as *const u8));
        }
    }
    return ((count) as i64);
}

// source line 754
unsafe extern "C" fn fts_feature_enable_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut size: i32 = (13 as i32);
    let mut index: i32 = (0 as i32);
    let mut all_strbuff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut count: i32 = (0 as i32);
    if ((feature_feasibility) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: Call before echo XX 00/01 > feature_enable with a correct feature value (XX)! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_feature_enable_show\0".as_ptr()) as *const u8), feature_feasibility);
    }
    all_strbuff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((all_strbuff) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        { let __old = index; let __nv = __old.wrapping_add(snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((13 as i32)) as u64), ((b"{ %08X }\0".as_ptr()) as *const u8), feature_feasibility)); index = __nv; __nv };
        count = snprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), all_strbuff);
        kfree(((all_strbuff) as *const core::ffi::c_void));
    } else {
        logError((1 as i32), ((b"%s fts_feature_enable_show: Unable to allocate all_strbuff! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((2147483649 as u32)) as i32));
    }
    feature_feasibility = (((2147483654 as u32)) as i32);
    return ((count) as i64);
}

// source line 1575
unsafe extern "C" fn stm_fts_cmd_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut n: i32 = 0 as i32;
    let mut p: *mut u8 = ((buf) as *mut u8);
    memset((((((&raw mut (typeOfComand))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (128 as u64));
    numberParameters = (0 as i32);
    logError((1 as i32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    {
        n = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = n; let __nv = (__old).wrapping_add(1); n = __nv; __old }; }
            if !(((((n) as u64)) < ({ let __a: u64 = ((count).wrapping_add((((1 as i32)) as u64))); let __b: u64 = (((3 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            if ((sscanf(((p) as *const u8), ((b"%02X \0".as_ptr()) as *const u8), (((((((&raw mut (typeOfComand))) as *mut u32)).wrapping_offset((n) as isize))) as *mut u32))) == ((1 as i32))) {
                { let __old = p; let __nv = __old.wrapping_offset(((3 as i32)) as isize); p = __nv; __nv };
                logError((1 as i32), ((b"%s typeOfComand[%d] = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), n, (*((((&raw mut (typeOfComand))) as *mut u32)).wrapping_offset((n) as isize)));
                { let __old = numberParameters; let __nv = (__old).wrapping_add(1); numberParameters = __nv; __old };
            }
        }
    }
    logError((1 as i32), ((b"%s Number of Parameters = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), numberParameters);
    return ((count) as i64);
}

// source line 1599
unsafe extern "C" fn stm_fts_cmd_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut res: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut doClean: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut init_type: i32 = 0 as i32;
    let mut all_strbuff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut info: *mut fts_ts_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_info);
    let mut compData: MutualSenseData = core::mem::zeroed::<MutualSenseData>();
    let mut comData: SelfSenseData = core::mem::zeroed::<SelfSenseData>();
    let mut frameMS: MutualSenseFrame = core::mem::zeroed::<MutualSenseFrame>();
    let mut frameSS: SelfSenseFrame = core::mem::zeroed::<SelfSenseFrame>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_END: {
        doClean = (0 as i32);
        count = (0 as i32);
        index = (0 as i32);
        size = (13 as i32);
        init_type = (2 as i32);
        all_strbuff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        info = ((dev_get_drvdata(((dev) as *const device))) as *mut fts_ts_info);
        if ((numberParameters) >= ((1 as i32))) {
            res = fts_disableInterrupt(info);
            if ((res) < ((0 as i32))) {
                logError((0 as i32), ((b"%s fts_disableInterrupt: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                res = ((res) | ((((2147484160 as u32)) as i32)));
                break '__lbl_END;
            }
            if !((*(info)).notifier_cookie).is_null() {
                panel_event_notifier_unregister((*(info)).notifier_cookie);
            }
            match (((*((((&raw mut (typeOfComand))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
                1 => '__kf_sw_1: {
                    res = production_test_ito(info, ((b"stm_fts_production_limits.csv\0".as_ptr()) as *mut u8), (((&raw mut (tests))) as *mut TestToDo));
                    break '__kf_sw_1;
                },
                0 => '__kf_sw_1: {
                    if ((((((*(info)).systemInfo).u8_cfgAfeVer) as i32)) != (((((*(info)).systemInfo).u8_cxAfeVer) as i32))) {
                        res = (((2147483654 as u32)) as i32);
                        logError((0 as i32), ((b"%s Miss match in CX version! MP test not allowed with wrong CX memory! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                        break '__kf_sw_1;
                    }
                    res = production_test_main(info, ((b"stm_fts_production_limits.csv\0".as_ptr()) as *mut u8), (1 as i32), init_type, (((&raw mut (tests))) as *mut TestToDo), (((165 as i32)) as u8));
                    break '__kf_sw_1;
                },
                19 => '__kf_sw_1: {
                    logError((0 as i32), ((b"%s Get 1 MS Frame\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    if ((((numberParameters) >= ((2 as i32)))) && ((((*((((&raw mut (typeOfComand))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))))) {
                        setScanMode(info, (((3 as i32)) as u8), (((17 as i32)) as u8));
                    } else {
                        setScanMode(info, (((3 as i32)) as u8), (0 as u8));
                    }
                    msleep((((200 as i32)) as u32));
                    setScanMode(info, (0 as u8), (0 as u8));
                    msleep((((50 as i32)) as u32));
                    flushFIFO(info);
                    res = getMSFrame3(info, (0 as u32), (((&raw mut (frameMS))) as *mut MutualSenseFrame));
                    if ((res) < ((0 as i32))) {
                        logError((0 as i32), ((b"%s Error while taking the MS frame... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                    } else {
                        logError((0 as i32), ((b"%s The frame size is %d words\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                        { let __old = size; let __nv = __old.wrapping_add(((((((((((res) as u64)).wrapping_mul((2u64)))).wrapping_add((((2 as i32)) as u64)))).wrapping_mul((((2 as i32)) as u64)))) as i32)); size = __nv; __nv };
                        res = (0 as i32);
                        print_frame_short(((b"MS frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((frameMS).node_data, (frameMS).node_data_size, ((frameMS).header).sense_node), ((frameMS).header).force_node, ((frameMS).header).sense_node);
                    }
                    break '__kf_sw_1;
                },
                21 => '__kf_sw_1: {
                    logError((0 as i32), ((b"%s Get 1 SS Frame\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    if ((((numberParameters) >= ((2 as i32)))) && ((((*((((&raw mut (typeOfComand))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))))) {
                        setScanMode(info, (((3 as i32)) as u8), (((16 as i32)) as u8));
                    } else {
                        setScanMode(info, (((3 as i32)) as u8), (0 as u8));
                    }
                    msleep((((200 as i32)) as u32));
                    setScanMode(info, (0 as u8), (0 as u8));
                    msleep((((50 as i32)) as u32));
                    flushFIFO(info);
                    if ((((numberParameters) >= ((2 as i32)))) && ((((*((((&raw mut (typeOfComand))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))))) {
                        res = getSSFrame3(info, (((12 as i32)) as u32), (((&raw mut (frameSS))) as *mut SelfSenseFrame));
                    } else {
                        res = getSSFrame3(info, (0 as u32), (((&raw mut (frameSS))) as *mut SelfSenseFrame));
                    }
                    if ((res) < ((0 as i32))) {
                        logError((0 as i32), ((b"%s Error while taking the SS frame... ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                    } else {
                        logError((0 as i32), ((b"%s The frame size is %d words\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                        { let __old = size; let __nv = __old.wrapping_add(((((((((((res) as u64)).wrapping_mul((2u64)))).wrapping_add((((2 as i32)) as u64)))).wrapping_mul((((2 as i32)) as u64)))) as i32)); size = __nv; __nv };
                        res = (0 as i32);
                        print_frame_short(((b"SS force frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((frameSS).force_data, ((frameSS).header).force_node, (1 as i32)), ((frameSS).header).force_node, (1 as i32));
                        print_frame_short(((b"SS sense frame =\0".as_ptr()) as *mut u8), array1dTo2d_short((frameSS).sense_data, ((frameSS).header).sense_node, ((frameSS).header).sense_node), (1 as i32), ((frameSS).header).sense_node);
                    }
                    break '__kf_sw_1;
                },
                20 => '__kf_sw_1: {
                    logError((0 as i32), ((b"%s Get MS Compensation Data\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    res = readMutualSenseCompensationData(info, (((16 as i32)) as u8), (((&raw mut (compData))) as *mut MutualSenseData));
                    if ((res) < ((0 as i32))) {
                        logError((0 as i32), ((b"%s Error reading MS compensation data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                    } else {
                        logError((0 as i32), ((b"%s MS Compensation Data Reading Finished!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = size; let __nv = __old.wrapping_add((((((((((compData).node_data_size).wrapping_add((3 as i32)))) as u64)).wrapping_mul((((2 as i32)) as u64)))) as i32)); size = __nv; __nv };
                        print_frame_i8(((b"MS Data (Cx2) =\0".as_ptr()) as *mut u8), array1dTo2d_i8((compData).node_data, (compData).node_data_size, ((compData).header).sense_node), ((compData).header).force_node, ((compData).header).sense_node);
                    }
                    break '__kf_sw_1;
                },
                22 => '__kf_sw_1: {
                    logError((0 as i32), ((b"%s Get SS Compensation Data...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    res = readSelfSenseCompensationData(info, (((18 as i32)) as u8), (((&raw mut (comData))) as *mut SelfSenseData));
                    if ((res) < ((0 as i32))) {
                        logError((0 as i32), ((b"%s Error reading SS compensation data ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), res);
                    } else {
                        logError((0 as i32), ((b"%s SS Compensation Data Reading Finished!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        { let __old = size; let __nv = __old.wrapping_add(((((((((((((((comData).header).force_node).wrapping_add(((comData).header).sense_node))).wrapping_mul((2 as i32)))).wrapping_add((8 as i32)))) as u64)).wrapping_mul((((2 as i32)) as u64)))) as i32)); size = __nv; __nv };
                        print_frame_u8(((b"SS Data Ix2_fm = \0".as_ptr()) as *mut u8), array1dTo2d_u8((comData).ix2_fm, ((comData).header).force_node, (1 as i32)), ((comData).header).force_node, (1 as i32));
                        print_frame_i8(((b"SS Data Cx2_fm = \0".as_ptr()) as *mut u8), array1dTo2d_i8((comData).cx2_fm, ((comData).header).force_node, (1 as i32)), ((comData).header).force_node, (1 as i32));
                        print_frame_u8(((b"SS Data Ix2_sn = \0".as_ptr()) as *mut u8), array1dTo2d_u8((comData).ix2_sn, ((comData).header).sense_node, ((comData).header).sense_node), (1 as i32), ((comData).header).sense_node);
                        print_frame_i8(((b"SS Data Cx2_sn = \0".as_ptr()) as *mut u8), array1dTo2d_i8((comData).cx2_sn, ((comData).header).sense_node, ((comData).header).sense_node), (1 as i32), ((comData).header).sense_node);
                    }
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    res = fts_system_reset(info);
                    if ((res) >= ((0 as i32))) {
                        res = production_test_ms_raw(info, ((b"stm_fts_production_limits.csv\0".as_ptr()) as *mut u8), (1 as i32), (((&raw mut (tests))) as *mut TestToDo));
                    }
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    res = fts_system_reset(info);
                    if ((res) >= ((0 as i32))) {
                        res = production_test_ms_cx(info, ((b"stm_fts_production_limits.csv\0".as_ptr()) as *mut u8), (1 as i32), (((&raw mut (tests))) as *mut TestToDo));
                    }
                    break '__kf_sw_1;
                },
                5 => '__kf_sw_1: {
                    res = fts_system_reset(info);
                    if ((res) >= ((0 as i32))) {
                        res = production_test_ss_raw(info, ((b"stm_fts_production_limits.csv\0".as_ptr()) as *mut u8), (1 as i32), (((&raw mut (tests))) as *mut TestToDo));
                    }
                    break '__kf_sw_1;
                },
                6 => '__kf_sw_1: {
                    res = fts_system_reset(info);
                    if ((res) >= ((0 as i32))) {
                        res = production_test_ss_ix_cx(info, ((b"stm_fts_production_limits.csv\0".as_ptr()) as *mut u8), (1 as i32), (((&raw mut (tests))) as *mut TestToDo));
                    }
                    break '__kf_sw_1;
                },
                240 | 241 => '__kf_sw_1: {
                    doClean = (((((*((((&raw mut (typeOfComand))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((1 as i32)) as u32)))) as i32);
                    res = cleanUp(info, doClean);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    logError((1 as i32), ((b"%s COMMAND NOT VALID!! Insert a proper value ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                    res = (((2147483654 as u32)) as i32);
                    break '__kf_sw_1;
                },
            }
            doClean = fts_mode_handler(info, (1 as i32));
            if (((*((((&raw mut (typeOfComand))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != ((((240 as i32)) as u32))) {
                { let __old = doClean; let __nv = (__old | (fts_enableInterrupt(info))); doClean = __nv; __nv };
            }
            if ((doClean) < ((0 as i32))) {
                logError((0 as i32), ((b"%s %s: ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"stm_fts_cmd_show\0".as_ptr()) as *const u8), ((doClean) | ((((2147484416 as u32)) as i32))));
            }
        } else {
            logError((1 as i32), ((b"%s NO COMMAND SPECIFIED!!! do: 'echo [cmd_code] [args] > stm_fts_cmd' before looking for result!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            res = (((2147483654 as u32)) as i32);
        }
        if !(active_panel).is_null() {
            st_register_for_panel_events((*((*(info)).dev)).of_node, info);
        }
    } // label: END
    all_strbuff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((11 as i32)) as u64), ((b"{ %08X\0".as_ptr()) as *const u8), res);
    { let __old = index; let __nv = __old.wrapping_add((10 as i32)); index = __nv; __nv };
    if ((res) >= ((0 as i32))) {
        match (((*((((&raw mut (typeOfComand))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
            19 => '__kf_sw_2: {
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), ((((((frameMS).header).force_node) as u8)) as i32));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), ((((((frameMS).header).sense_node) as u8)) as i32));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((frameMS).node_data_size))) { break '__kf_loop_3; }
                        snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((5 as i32)) as u64), ((b"%02X%02X\0".as_ptr()) as *const u8), (((((((*((frameMS).node_data).wrapping_offset((j) as isize))) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32)), (((((*((frameMS).node_data).wrapping_offset((j) as isize))) as i32)) & ((255 as i32))));
                        { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
                    }
                }
                kfree((((frameMS).node_data) as *const core::ffi::c_void));
                break '__kf_sw_2;
            },
            21 => '__kf_sw_2: {
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), ((((((frameSS).header).force_node) as u8)) as i32));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), ((((((frameSS).header).sense_node) as u8)) as i32));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((frameSS).header).force_node))) { break '__kf_loop_4; }
                        snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((5 as i32)) as u64), ((b"%02X%02X\0".as_ptr()) as *const u8), (((((((*((frameSS).force_data).wrapping_offset((j) as isize))) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32)), (((((*((frameSS).force_data).wrapping_offset((j) as isize))) as i32)) & ((255 as i32))));
                        { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
                    }
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((frameSS).header).sense_node))) { break '__kf_loop_5; }
                        snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((5 as i32)) as u64), ((b"%02X%02X\0".as_ptr()) as *const u8), (((((((*((frameSS).sense_data).wrapping_offset((j) as isize))) as i32)) & ((65280 as i32)))) >> (((8 as i32)) as u32)), (((((*((frameSS).sense_data).wrapping_offset((j) as isize))) as i32)) & ((255 as i32))));
                        { let __old = index; let __nv = __old.wrapping_add((4 as i32)); index = __nv; __nv };
                    }
                }
                kfree((((frameSS).force_data) as *const core::ffi::c_void));
                kfree((((frameSS).sense_data) as *const core::ffi::c_void));
                break '__kf_sw_2;
            },
            20 => '__kf_sw_2: {
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), ((((((compData).header).force_node) as u8)) as i32));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), ((((((compData).header).sense_node) as u8)) as i32));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((compData).cx1) as i32)) & ((255 as i32))));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_6: bool = true;
                    '__kf_loop_6: loop {
                        if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((compData).node_data_size))) { break '__kf_loop_6; }
                        snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((*((compData).node_data).wrapping_offset((j) as isize))) as i32)) & ((255 as i32))));
                        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                    }
                }
                kfree((((compData).node_data) as *const core::ffi::c_void));
                break '__kf_sw_2;
            },
            22 => '__kf_sw_2: {
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), ((comData).header).force_node);
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), ((comData).header).sense_node);
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((comData).f_ix1) as i32)) & ((255 as i32))));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((comData).s_ix1) as i32)) & ((255 as i32))));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((comData).f_cx1) as i32)) & ((255 as i32))));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((comData).s_cx1) as i32)) & ((255 as i32))));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((comData).f_ix0) as i32)) & ((255 as i32))));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((comData).s_ix0) as i32)) & ((255 as i32))));
                { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_7: bool = true;
                    '__kf_loop_7: loop {
                        if __kf_first_7 { __kf_first_7 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((comData).header).force_node))) { break '__kf_loop_7; }
                        snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((*((comData).ix2_fm).wrapping_offset((j) as isize))) as i32)) & ((255 as i32))));
                        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                    }
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((comData).header).sense_node))) { break '__kf_loop_8; }
                        snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((*((comData).ix2_sn).wrapping_offset((j) as isize))) as i32)) & ((255 as i32))));
                        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                    }
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_9: bool = true;
                    '__kf_loop_9: loop {
                        if __kf_first_9 { __kf_first_9 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((comData).header).force_node))) { break '__kf_loop_9; }
                        snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((*((comData).cx2_fm).wrapping_offset((j) as isize))) as i32)) & ((255 as i32))));
                        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                    }
                }
                {
                    j = (0 as i32);
                    let mut __kf_first_10: bool = true;
                    '__kf_loop_10: loop {
                        if __kf_first_10 { __kf_first_10 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((comData).header).sense_node))) { break '__kf_loop_10; }
                        snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b"%02X\0".as_ptr()) as *const u8), (((((*((comData).cx2_sn).wrapping_offset((j) as isize))) as i32)) & ((255 as i32))));
                        { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
                    }
                }
                kfree((((comData).ix2_fm) as *const core::ffi::c_void));
                kfree((((comData).ix2_sn) as *const core::ffi::c_void));
                kfree((((comData).cx2_fm) as *const core::ffi::c_void));
                kfree((((comData).cx2_sn) as *const core::ffi::c_void));
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                break '__kf_sw_2;
            },
        }
    }
    snprintf(((((all_strbuff).wrapping_offset((index) as isize))) as *mut u8), (((3 as i32)) as u64), ((b" }\0".as_ptr()) as *const u8));
    { let __old = index; let __nv = __old.wrapping_add((2 as i32)); index = __nv; __nv };
    count = snprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), all_strbuff);
    numberParameters = (0 as i32);
    kfree(((all_strbuff) as *const core::ffi::c_void));
    return ((count) as i64);
    0 as i64
}

// source line 2181
unsafe extern "C" fn fts_nop_event_handler(mut info: *mut fts_ts_info, mut event: *mut u8) {
    logError((1 as i32), ((b"%s %s Doing nothing for event = %02X %02X %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_nop_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
}

// source line 2197
unsafe extern "C" fn fts_enter_pointer_event_handler(mut info: *mut fts_ts_info, mut event: *mut u8) {
    let mut touchId: u8 = 0 as u8;
    let mut touch_condition: u32 = 0 as u32;
    let mut tool: u32 = 0 as u32;
    let mut x: i32 = 0 as i32;
    let mut y: i32 = 0 as i32;
    let mut z: i32 = 0 as i32;
    let mut distance: i32 = 0 as i32;
    let mut touchType: u8 = 0 as u8;
    '__lbl_no_report: {
        touch_condition = (((1 as i32)) as u32);
        tool = (0 as u32);
        if (!(((*(info)).resume_bit) != 0)) {
            break '__lbl_no_report;
        }
        touchType = (((((((*(event).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((15 as i32)))) as u8);
        touchId = (((((((((*(event).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
        x = (((((((((*(event).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((15 as i32)))) << (((8 as i32)) as u32))) | ((((*(event).wrapping_offset(((2 as i32)) as isize))) as i32)));
        y = (((((((*(event).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))) | ((((((((*(event).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))));
        z = (127 as i32);
        distance = (0 as i32);
        if ((x) == ((1440 as i32))) {
            { let __old = x; let __nv = (__old).wrapping_sub(1); x = __nv; __old };
        }
        if ((y) == ((3200 as i32))) {
            { let __old = y; let __nv = (__old).wrapping_sub(1); y = __nv; __old };
        }
        input_mt_slot((*(info)).input_dev, ((touchId) as i32));
        match ((((touchType) as i32)) as i128) {
            1 | 2 | 4 => '__kf_sw_1: {
                tool = (0 as u32);
                touch_condition = (((1 as i32)) as u32);
                generic___set_bit(((touchId) as u64), (((((&raw mut (*(info)).touch_id)) as *mut u64)) as *mut u64));
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                tool = (0 as u32);
                touch_condition = (0 as u32);
                z = (0 as i32);
                generic___set_bit(((touchId) as u64), (((((&raw mut (*(info)).touch_id)) as *mut u64)) as *mut u64));
                distance = (127 as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                logError((1 as i32), ((b"%s  %s : Invalid touch type = %d ! No Report...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_enter_pointer_event_handler\0".as_ptr()) as *const u8), ((touchType) as i32));
                break '__lbl_no_report;
            },
        }
        input_mt_report_slot_state((*(info)).input_dev, tool, ((1 as i32)) != 0);
        input_report_key((*(info)).input_dev, (((330 as i32)) as u32), ((touch_condition) as i32));
        input_report_abs((*(info)).input_dev, (((53 as i32)) as u32), x);
        input_report_abs((*(info)).input_dev, (((54 as i32)) as u32), y);
        input_report_abs((*(info)).input_dev, (((48 as i32)) as u32), z);
    } // label: no_report
    return;
}

// source line 2293
unsafe extern "C" fn fts_leave_pointer_event_handler(mut info: *mut fts_ts_info, mut event: *mut u8) {
    let mut touchId: u8 = 0 as u8;
    let mut tool: u32 = (0 as u32);
    let mut touchType: u8 = (((((((*(event).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((15 as i32)))) as u8);
    touchId = (((((((((*(event).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
    input_mt_slot((*(info)).input_dev, ((touchId) as i32));
    match ((((touchType) as i32)) as i128) {
        1 | 2 | 4 | 5 => '__kf_sw_1: {
            tool = (0 as u32);
            generic___clear_bit(((touchId) as u64), (((((&raw mut (*(info)).touch_id)) as *mut u64)) as *mut u64));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            logError((1 as i32), ((b"%s  %s : Invalid touch type = %d ! No Report...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_leave_pointer_event_handler\0".as_ptr()) as *const u8), ((touchType) as i32));
            return;
        },
    }
    input_mt_report_slot_state((*(info)).input_dev, tool, ((0 as i32)) != 0);
    input_report_abs((*(info)).input_dev, (((57 as i32)) as u32), ((1 as i32)).wrapping_neg());
}

// source line 2360
unsafe extern "C" fn fts_error_event_handler(mut info: *mut fts_ts_info, mut event: *mut u8) {
    let mut error: i32 = (0 as i32);
    logError((0 as i32), ((b"%s %s Received event %02X %02X %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_error_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
    match (((((*(event).wrapping_offset(((1 as i32)) as isize))) as i32)) as i128) {
        240 => '__kf_sw_1: {
            {
                release_all_touches(info);
                fts_chip_powercycle(info);
                error = fts_system_reset(info);
                { let __old = error; let __nv = (__old | (fts_mode_handler(info, (0 as i32)))); error = __nv; __nv };
                { let __old = error; let __nv = (__old | (fts_enableInterrupt(info))); error = __nv; __nv };
                if ((error) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s %s Cannot restore the device ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_error_event_handler\0".as_ptr()) as *const u8), error);
                }
            }
            break '__kf_sw_1;
        },
        2 | 6 => '__kf_sw_1: {
            {
                dumpErrorInfo(info, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as i32));
                release_all_touches(info);
                error = fts_system_reset(info);
                { let __old = error; let __nv = (__old | (fts_mode_handler(info, (0 as i32)))); error = __nv; __nv };
                { let __old = error; let __nv = (__old | (fts_enableInterrupt(info))); error = __nv; __nv };
                if ((error) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s %s Cannot reset the device ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_error_event_handler\0".as_ptr()) as *const u8), error);
                }
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
}

// source line 2412
unsafe extern "C" fn fts_controller_ready_event_handler(mut info: *mut fts_ts_info, mut event: *mut u8) {
    let mut error: i32 = 0 as i32;
    logError((0 as i32), ((b"%s %s Received event %02X %02X %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_controller_ready_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
    release_all_touches(info);
    setSystemResetedUp(info, (1 as i32));
    setSystemResetedDown(info, (1 as i32));
    error = fts_mode_handler(info, (0 as i32));
    if ((error) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s Cannot restore the device status ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_controller_ready_event_handler\0".as_ptr()) as *const u8), error);
    }
}

// source line 2438
unsafe extern "C" fn fts_status_event_handler(mut info: *mut fts_ts_info, mut event: *mut u8) {
    match (((((*(event).wrapping_offset(((1 as i32)) as isize))) as i32)) as i128) {
        1 => '__kf_sw_1: {
            logError((1 as i32), ((b"%s %s Echo event of command = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            match (((((*(event).wrapping_offset(((2 as i32)) as isize))) as i32)) as i128) {
                0 => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s Continuous frame drop Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s Sense On Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s Host command Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                16 => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s Mutual frame drop Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                17 => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s Mutual pure raw Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                32 => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s SS detect negative Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                48 => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s invalid Mutual soft Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                49 => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s invalid Self soft Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                50 => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s ss invalid island soft Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    logError((1 as i32), ((b"%s %s Force cal = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                },
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            match (((((*(event).wrapping_offset(((2 as i32)) as isize))) as i32)) as i128) {
                1 => '__kf_sw_3: {
                    logError((1 as i32), ((b"%s %s Frame drop noisy frame = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_3;
                },
                2 => '__kf_sw_3: {
                    logError((1 as i32), ((b"%s %s Frame drop bad R = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_3;
                },
                3 => '__kf_sw_3: {
                    logError((1 as i32), ((b"%s %s Frame drop invalid processing state = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                    break '__kf_sw_3;
                },
                _ => '__kf_sw_3: {
                    logError((1 as i32), ((b"%s %s Frame drop = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
                },
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (((((*(event).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((1 as i32))) {
                logError((1 as i32), ((b"%s %s SS Raw Saturated = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
            } else {
                logError((1 as i32), ((b"%s %s SS Raw No more Saturated = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (((((*(event).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((1 as i32))) {
                logError((1 as i32), ((b"%s %s Enter Water mode = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
            } else {
                logError((1 as i32), ((b"%s %s Exit Water mode = %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            logError((1 as i32), ((b"%s %s Received unhandled status event = %02X %02X %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_status_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
            break '__kf_sw_1;
        },
    }
}

// source line 2815
unsafe extern "C" fn fts_user_report_event_handler(mut info: *mut fts_ts_info, mut event: *mut u8) {
    match (((((*(event).wrapping_offset(((1 as i32)) as isize))) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if (((((*(event).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) {
                logError((1 as i32), ((b"%s %s No proximity!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_user_report_event_handler\0".as_ptr()) as *const u8));
            } else {
                logError((1 as i32), ((b"%s %s Proximity Detected!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_user_report_event_handler\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            logError((1 as i32), ((b"%s %s Received unhandled user report event = %02X %02X %02X %02X %02X %02X %02X %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_user_report_event_handler\0".as_ptr()) as *const u8), (((*(event).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(event).wrapping_offset(((7 as i32)) as isize))) as i32));
            break '__kf_sw_1;
        },
    }
}

// source line 2855
unsafe extern "C" fn fts_event_handler(mut work: *mut work_struct) {
    let mut info: *mut fts_ts_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_info);
    let mut error: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut regAdd: u8 = 0 as u8;
    let mut data: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut eventId: u8 = 0 as u8;
    let mut event_handler: Option<unsafe extern "C" fn(*mut fts_ts_info, *mut u8)> = (Option::<unsafe extern "C" fn(*mut fts_ts_info, *mut u8)>::None);
    info = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fts_ts_info) };
    regAdd = (((135 as i32)) as u8);
    {
        count = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < ((32 as i32)))) { break '__kf_loop_1; }
            error = fts_writeReadU8UX(info, regAdd, (0 as u32), (0 as u64), (((&raw mut (data))) as *mut u8), (8 as i32), (1 as i32));
            if ((((error) == ((0 as i32)))) && ((((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))))) {
                eventId = (((((((*((((&raw mut (data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((4 as i32)) as u32))) as u8);
            } else {
                break '__kf_loop_1;
            }
            if ((((eventId) as i32)) < ((16 as i32))) {
                event_handler = (*((*(info)).event_dispatch_table).wrapping_offset((eventId) as isize));
                ((event_handler).unwrap_unchecked())(info, (((&raw mut (data))) as *mut u8));
            }
        }
    }
    input_sync((*(info)).input_dev);
    fts_interrupt_enable(info);
}

// source line 2914
unsafe extern "C" fn fts_fw_update(mut info: *mut fts_ts_info) -> i32 {
    let mut error_to_search: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((160 as i32)) as u8);
__init[1] = (((161 as i32)) as u8);
__init[2] = (((165 as i32)) as u8);
__init[3] = (((166 as i32)) as u8);
__init };
    let mut retval: i32 = (0 as i32);
    let mut retval1: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut crc_status: i32 = (0 as i32);
    let mut error: i32 = (0 as i32);
    let mut init_type: i32 = (0 as i32);
    let mut keep_cx: i32 = (1 as i32);
    logError((1 as i32), ((b"%s Fw Auto Update is starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    ret = fts_crc_check(info);
    if ((ret) > ((0 as i32))) {
        logError((1 as i32), ((b"%s %s: CRC Error or NO FW!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8));
        crc_status = ret;
    } else {
        crc_status = (0 as i32);
        logError((1 as i32), ((b"%s %s: NO CRC Error or Impossible to read CRC register!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8));
    }
    retval = flashProcedure(info, ((b"st_fts.ftb\0".as_ptr()) as *const u8), crc_status, keep_cx);
    if ((((((retval) as u32)) & ((4278190080 as u32)))) == ((((((2181038080 as u32)) as i32)) as u32))) {
        logError((1 as i32), ((b"%s %s: firmware update failed and retry! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8), retval);
        fts_chip_powercycle(info);
        retval1 = flashProcedure(info, ((b"st_fts.ftb\0".as_ptr()) as *const u8), crc_status, keep_cx);
        if ((((((retval1) as u32)) & ((4278190080 as u32)))) == ((((((2181038080 as u32)) as i32)) as u32))) {
            logError((1 as i32), ((b"%s %s: firmware update failed again!  ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8), retval1);
            logError((1 as i32), ((b"%s Fw Auto Update Failed!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        }
    }
    logError((1 as i32), ((b"%s %s: Verifying if CX CRC Error...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8));
    ret = fts_system_reset(info);
    if ((ret) >= ((0 as i32))) {
        ret = pollForErrorType((((&raw mut (error_to_search))) as *mut u8), (4 as i32));
        if ((ret) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: No Cx CRC Error Found!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8));
            logError((1 as i32), ((b"%s %s: Verifying if Panel CRC Error...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8));
            (*((((&raw mut (error_to_search))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((34 as i32)) as u8);
            (*((((&raw mut (error_to_search))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((35 as i32)) as u8);
            ret = pollForErrorType((((&raw mut (error_to_search))) as *mut u8), (2 as i32));
            if ((ret) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: No Panel CRC Error Found!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8));
                init_type = (0 as i32);
            } else {
                logError((1 as i32), ((b"%s %s: Panel CRC Error FOUND! CRC ERROR = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8), ret);
                init_type = (2 as i32);
            }
        } else {
            logError((1 as i32), ((b"%s %s: Cx CRC Error FOUND! CRC ERROR = %02X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8), ret);
            logError((1 as i32), ((b"%s %s: Try to recovery with CX in fw file...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8));
            flashProcedure(info, ((b"st_fts.ftb\0".as_ptr()) as *const u8), (3 as i32), (0 as i32));
            logError((1 as i32), ((b"%s %s: Refresh panel init data...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8));
        }
    } else {
        logError((1 as i32), ((b"%s %s: Error while executing system reset! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8), ret);
    }
    if ((init_type) != ((3 as i32))) {
        if ((((((*(info)).systemInfo).u8_cfgAfeVer) as i32)) != (((((*(info)).systemInfo).u8_cxAfeVer) as i32))) {
            init_type = (3 as i32);
            logError((0 as i32), ((b"%s %s: Different CX AFE Ver: %02X != %02X or invalid MpFlag = %02X... Execute FULL Panel Init!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8), ((((*(info)).systemInfo).u8_cfgAfeVer) as i32), ((((*(info)).systemInfo).u8_cxAfeVer) as i32), ((((*(info)).systemInfo).u8_mpFlag) as i32));
        } else {
            if ((((((*(info)).systemInfo).u8_cfgAfeVer) as i32)) != (((((*(info)).systemInfo).u8_panelCfgAfeVer) as i32))) {
                init_type = (2 as i32);
                logError((0 as i32), ((b"%s %s: Different Panel AFE Ver: %02X != %02X... Execute Panel Init!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8), ((((*(info)).systemInfo).u8_cfgAfeVer) as i32), ((((*(info)).systemInfo).u8_panelCfgAfeVer) as i32));
            } else {
                init_type = (0 as i32);
            }
        }
    }
    if ((init_type) != ((0 as i32))) {
        error = fts_chip_initialization(info, init_type);
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s Cannot initialize the chip ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_fw_update\0".as_ptr()) as *const u8), error);
        }
    }
    error = fts_init_sensing(info);
    if ((error) < ((0 as i32))) {
        logError((1 as i32), ((b"%s Cannot initialize the hardware device ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), error);
    }
    logError((1 as i32), ((b"%s Fw Update Finished! error = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), error);
    if ((error) == ((0 as i32))) {
        (*(info)).ready = ((1 as i32)) != 0;
    }
    return error;
}

// source line 3089
unsafe extern "C" fn fts_fw_update_auto(mut work: *mut work_struct) {
    let mut fwu_work: *mut delayed_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut delayed_work) };
    let mut info: *mut fts_ts_info = { {
}
(((((((fwu_work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((136 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fts_ts_info) };
    fts_fw_update(info);
}

// source line 3106
unsafe extern "C" fn fts_chip_initialization(mut info: *mut fts_ts_info, mut init_type: i32) -> i32 {
    let mut ret2: i32 = (0 as i32);
    let mut retry: i32 = 0 as i32;
    let mut initretrycnt: i32 = (0 as i32);
    {
        retry = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }; }
            if !(((retry) < ((3 as i32)))) { break '__kf_loop_1; }
            ret2 = production_test_initialization(info, ((init_type) as u8));
            if ((ret2) == ((0 as i32))) {
                break '__kf_loop_1;
            }
            { let __old = initretrycnt; let __nv = (__old).wrapping_add(1); initretrycnt = __nv; __old };
            logError((1 as i32), ((b"%s initialization cycle count = %04d - ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), initretrycnt, ret2);
            fts_chip_powercycle(info);
        }
    }
    if ((ret2) < ((0 as i32))) {
        logError((1 as i32), ((b"%s fts initialization failed %d times\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (3 as i32));
    }
    return ret2;
}

// source line 3149
unsafe extern "C" fn fts_interrupt_handler(mut irq: i32, mut handle: *mut core::ffi::c_void) -> u32 {
    let mut info: *mut fts_ts_info = ((handle) as *mut fts_ts_info);
    disable_irq_nosync((((*(info)).irq) as u32));
    queue_work((*(info)).event_wq, (((&raw mut (*(info)).work)) as *mut work_struct));
    return (((1 as i32)) as u32);
}

// source line 3168
unsafe extern "C" fn fts_interrupt_install(mut info: *mut fts_ts_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut error: i32 = (0 as i32);
    (*(info)).event_dispatch_table = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((128 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((128 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut Option<unsafe extern "C" fn(*mut fts_ts_info, *mut u8)>);
    if (!(!((*(info)).event_dispatch_table).is_null())) {
        logError((1 as i32), ((b"%s OOM allocating event dispatch table\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            (*((*(info)).event_dispatch_table).wrapping_offset((i) as isize)) = Some(fts_nop_event_handler);
        }
    }
    (*((*(info)).event_dispatch_table).wrapping_offset(((1 as i32)) as isize)) = Some(fts_enter_pointer_event_handler);
    (*((*(info)).event_dispatch_table).wrapping_offset(((3 as i32)) as isize)) = Some(fts_leave_pointer_event_handler);
    (*((*(info)).event_dispatch_table).wrapping_offset(((2 as i32)) as isize)) = Some(fts_enter_pointer_event_handler);
    (*((*(info)).event_dispatch_table).wrapping_offset(((15 as i32)) as isize)) = Some(fts_error_event_handler);
    (*((*(info)).event_dispatch_table).wrapping_offset(((0 as i32)) as isize)) = Some(fts_controller_ready_event_handler);
    (*((*(info)).event_dispatch_table).wrapping_offset(((4 as i32)) as isize)) = Some(fts_status_event_handler);
    (*((*(info)).event_dispatch_table).wrapping_offset(((5 as i32)) as isize)) = Some(fts_user_report_event_handler);
    error = fts_disableInterrupt(info);
    logError((1 as i32), ((b"%s Interrupt Mode\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    if (request_irq((((*(info)).irq) as u32), Some(st_irq_handler), (((((*((*(info)).board)).irq_flags) | ((((524288 as i32)) as u32)))) as u64), ((b"fts\0".as_ptr()) as *const u8), ((info) as *mut core::ffi::c_void))) != 0 {
        logError((1 as i32), ((b"%s Request irq failed\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        kfree((((*(info)).event_dispatch_table) as *const core::ffi::c_void));
        error = ((16 as i32)).wrapping_neg();
    }
    return error;
}

// source line 3212
unsafe extern "C" fn fts_interrupt_uninstall(mut info: *mut fts_ts_info) {
    fts_disableInterrupt(info);
    kfree((((*(info)).event_dispatch_table) as *const core::ffi::c_void));
    free_irq((((*(info)).irq) as u32), ((info) as *mut core::ffi::c_void));
}

// source line 3224
unsafe extern "C" fn fts_interrupt_enable(mut info: *mut fts_ts_info) {
    enable_irq((((*(info)).irq) as u32));
}

// source line 3239
unsafe extern "C" fn fts_init(mut info: *mut fts_ts_info) -> i32 {
    let mut error: i32 = 0 as i32;
    let mut readData: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    if (((((*(getClient(info))).bus_type) as i32)) == ((28 as i32))) {
        let mut cmd: [u8; 1] = { let mut __init: [u8; 1] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        logError((0 as i32), ((b"%s Setting SPI4 mode...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((16 as i32)) as u8);
        error = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870962 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s can not set gpio dir ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), error);
            return error;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u8);
        error = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870964 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s can not set gpio pull-up ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), error);
            return error;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((7 as i32)) as u8);
        error = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870974 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s can not set gpio config ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), error);
            return error;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((48 as i32)) as u8);
        error = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870973 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s can not set gpio config ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), error);
            return error;
        }
        (*((((&raw mut (cmd))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u8);
        error = fts_writeU8UX(info, (((250 as i32)) as u8), (((4 as i32)) as u32), (((536870957 as i32)) as u64), (((&raw mut (cmd))) as *mut u8), (1 as i32));
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s can not set spi4 mode ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), error);
            return error;
        }
        usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
    }
    logError((1 as i32), ((b"%s Reading chip id\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    error = fts_writeReadU8UX(info, (((251 as i32)) as u8), (((4 as i32)) as u32), (((536870912 as i32)) as u64), (((&raw mut (readData))) as *mut u8), (2 as i32), (1 as i32));
    logError((1 as i32), ((b"%s chip id: %02X %02X!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
    if (((((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((54 as i32)))) || ((((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((64 as i32))))) {
        logError((1 as i32), ((b"%s wrong chip id detected!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return (((2147483654 as u32)) as i32);
    } else {
        logError((1 as i32), ((b"%s chip id read successful!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    }
    error = fts_system_reset(info);
    if ((((error) < ((0 as i32)))) && ((isI2cError(error)) != 0)) {
        logError((1 as i32), ((b"%s Cannot reset the device! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), error);
        return error;
    } else {
        if ((error) == (((-2147480825i128) as i32))) {
            logError((1 as i32), ((b"%s Setting default Sys INFO!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
            error = defaultSysInfo(info, (0 as i32));
        } else {
            error = readSysInfo(info, (0 as i32));
            if ((error) < ((0 as i32))) {
                if (!((isI2cError(error)) != 0)) {
                    error = (0 as i32);
                }
                logError((1 as i32), ((b"%s Cannot read Sys Info! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), error);
            }
        }
    }
    return error;
}

// source line 3361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_chip_powercycle(mut info: *mut fts_ts_info) -> i32 {
    let mut error: i32 = (0 as i32);
    logError((1 as i32), ((b"%s %s: Power Cycle Starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_chip_powercycle\0".as_ptr()) as *const u8));
    logError((1 as i32), ((b"%s %s: Disabling IRQ...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_chip_powercycle\0".as_ptr()) as *const u8));
    fts_disableInterrupt(info);
    if !((*(info)).vdd_reg).is_null() {
        error = regulator_disable((*(info)).vdd_reg);
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: Failed to disable DVDD regulator\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_chip_powercycle\0".as_ptr()) as *const u8));
        }
    }
    if !((*(info)).avdd_reg).is_null() {
        error = regulator_disable((*(info)).avdd_reg);
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: Failed to disable AVDD regulator\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_chip_powercycle\0".as_ptr()) as *const u8));
        }
    }
    if (((*((*(info)).board)).reset_gpio) != (((1 as i32)).wrapping_neg())) {
        gpio_set_value((((*((*(info)).board)).reset_gpio) as u32), (0 as i32));
    } else {
        msleep((((300 as i32)) as u32));
    }
    if !((*(info)).vdd_reg).is_null() {
        error = regulator_enable((*(info)).vdd_reg);
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: Failed to enable DVDD regulator\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_chip_powercycle\0".as_ptr()) as *const u8));
        }
    }
    msleep((((1 as i32)) as u32));
    if !((*(info)).avdd_reg).is_null() {
        error = regulator_enable((*(info)).avdd_reg);
        if ((error) < ((0 as i32))) {
            logError((1 as i32), ((b"%s %s: Failed to enable AVDD regulator\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_chip_powercycle\0".as_ptr()) as *const u8));
        }
    }
    msleep((((5 as i32)) as u32));
    if (((*((*(info)).board)).reset_gpio) != (((1 as i32)).wrapping_neg())) {
        msleep((((10 as i32)) as u32));
        gpio_set_value((((*((*(info)).board)).reset_gpio) as u32), (1 as i32));
    }
    release_all_touches(info);
    logError((1 as i32), ((b"%s %s: Power Cycle Finished! ERROR CODE = %08x\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_chip_powercycle\0".as_ptr()) as *const u8), error);
    setSystemResetedUp(info, (1 as i32));
    setSystemResetedDown(info, (1 as i32));
    return error;
}

// source line 3433
unsafe extern "C" fn fts_init_sensing(mut info: *mut fts_ts_info) -> i32 {
    let mut error: i32 = (0 as i32);
    if !(active_panel).is_null() {
        { let __old = error; let __nv = (__old | (st_register_for_panel_events((*((*(info)).dev)).of_node, info))); error = __nv; __nv };
    }
    { let __old = error; let __nv = (__old | (fts_interrupt_install(info))); error = __nv; __nv };
    { let __old = error; let __nv = (__old | (fts_mode_handler(info, (0 as i32)))); error = __nv; __nv };
    { let __old = error; let __nv = (__old | (fts_enableInterrupt(info))); error = __nv; __nv };
    { let __old = error; let __nv = (__old | (fts_resetDisableIrqCount(info))); error = __nv; __nv };
    if ((error) < ((0 as i32))) {
        logError((1 as i32), ((b"%s %s Init after Probe error (ERROR = %08X)\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_init_sensing\0".as_ptr()) as *const u8), error);
    }
    return error;
}

// source line 3464
unsafe extern "C" fn fts_set_pinctrl_state(mut info: *mut fts_ts_info, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut state: *mut pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    if (((((!(!((*(info)).pinctrl).is_null()))) && ((!(!((*(info)).pins_active).is_null()))))) && ((!(!((*(info)).pins_suspend).is_null())))) {
        return (0 as i32);
    }
    if enable {
        state = (*(info)).pins_active;
    } else {
        state = (*(info)).pins_suspend;
    }
    ret = pinctrl_select_state((*(info)).pinctrl, state);
    if (ret) != 0 {
        logError((1 as i32), ((b"%s ERROR: %s: Failed to set pin state ret=%d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_set_pinctrl_state\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 3504
unsafe extern "C" fn fts_mode_handler(mut info: *mut fts_ts_info, mut force: i32) -> i32 {
    let mut res: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut settings: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((((((*(info)).mode) & ((((16777216 as i32)) as u32)))) != ((0 as u32)))) && ((((*(info)).resume_bit) == ((1 as i32))))) {
        disable_irq_wake((((*(info)).irq) as u32));
    }
    (*(info)).mode = (0 as u32);
    logError((0 as i32), ((b"%s %s: Mode Handler starting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8));
    match (((*(info)).resume_bit) as i128) {
        0 => '__kf_sw_1: {
            logError((0 as i32), ((b"%s %s: Screen OFF...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8));
            logError((0 as i32), ((b"%s %s: Sense OFF!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8));
            ret = setScanMode(info, (0 as u8), (0 as u8));
            { let __old = res; let __nv = (__old | (ret)); res = __nv; __nv };
            setSystemResetedDown(info, (0 as i32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            logError((0 as i32), ((b"%s %s: Screen ON...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8));
            if (((((((*(info)).charger_enabled) > ((0 as i32)))) && ((isSystemResettedUp(info)) != 0))) || (((force) == ((1 as i32))))) {
                logError((0 as i32), ((b"%s %s: Charger Mode setting...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8));
                (*((((&raw mut (settings))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((*(info)).charger_enabled) as u8);
                ret = setFeatures(info, (((2 as i32)) as u8), (((&raw mut (settings))) as *mut u8), (1 as i32));
                if ((ret) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s %s: error during setting CHARGER_MODE! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8), ret);
                }
                { let __old = res; let __nv = (__old | (ret)); res = __nv; __nv };
                if ((((ret) >= ((0 as i32)))) && ((((*(info)).charger_enabled) == ((1 as i32))))) {
                    fromIDtoMask((((2 as i32)) as u8), (((((&raw mut (*(info)).mode)) as *mut u32)) as *mut u8), (((4u64)) as i32));
                    logError((1 as i32), ((b"%s %s: CHARGER_MODE Enabled!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8));
                } else {
                    logError((1 as i32), ((b"%s %s: CHARGER_MODE Disabled!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8));
                }
            }
            (*((((&raw mut (settings))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
            logError((0 as i32), ((b"%s %s: Sense ON!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8));
            { let __old = res; let __nv = (__old | (setScanMode(info, (0 as u8), (*((((&raw mut (settings))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))))); res = __nv; __nv };
            { let __lp = ((&raw mut (*(info)).mode)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(info)).mode)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((0 as i32)) | ((((((*((((&raw mut (settings))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) as u32))); *__lp = __nv; __nv };
            setSystemResetedUp(info, (0 as i32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            logError((1 as i32), ((b"%s %s: invalid resume_bit value = %d! ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8), (*(info)).resume_bit, (((2147483654 as u32)) as i32));
            res = (((2147483654 as u32)) as i32);
        },
    }
    logError((0 as i32), ((b"%s %s: Mode Handler finished! res = %08X mode = %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_mode_handler\0".as_ptr()) as *const u8), res, (*(info)).mode);
    return res;
}

// source line 3688
unsafe extern "C" fn fts_resume_work(mut work: *mut work_struct) {
    let mut info: *mut fts_ts_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_info);
    info = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fts_ts_info) };
    if ((*(info)).resume_bit) != 0 {
        { {
}
_printk(((b"\x016Already in awake state\n\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(info)).resume_bit = (1 as i32);
    fts_set_pinctrl_state(info, ((1 as i32)) != 0);
    fts_enable_reg(info, ((1 as i32)) != 0);
    fts_system_reset(info);
    release_all_touches(info);
    fts_mode_handler(info, (0 as i32));
    (*(info)).sensor_sleep = ((0 as i32)) != 0;
    if (!(mutex_is_locked((((&raw mut (*(info)).tui_transition_lock)) as *mut mutex)))) {
        fts_enableInterrupt(info);
    }
}

// source line 3721
unsafe extern "C" fn fts_suspend_work(mut work: *mut work_struct) {
    let mut info: *mut fts_ts_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_info);
    info = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fts_ts_info) };
    if (!(((*(info)).resume_bit) != 0)) {
        { {
}
_printk(((b"\x016Already in suspend state\n\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(info)).resume_bit = (0 as i32);
    fts_mode_handler(info, (0 as i32));
    release_all_touches(info);
    (*(info)).sensor_sleep = ((1 as i32)) != 0;
    fts_disableInterrupt(info);
    fts_enable_reg(info, ((0 as i32)) != 0);
    fts_set_pinctrl_state(info, ((0 as i32)) != 0);
}

// source line 3749
unsafe extern "C" fn st_ts_panel_notifier_callback(mut __loc_tag: u32, mut notification: *mut panel_event_notification, mut client_data: *mut core::ffi::c_void) {
    let mut info: *mut fts_ts_info = ((client_data) as *mut fts_ts_info);
    if (!(!(notification).is_null())) {
        { {
}
_printk(((b"\x013Invalid notification\n\0".as_ptr()) as *const u8)) };
        return;
    }
    logError((0 as i32), ((b"%s %s Notification type:%d, early_trigger:%d, sensor_sleep:%d\0".as_ptr()) as *const u8), __loc_tag, ((b"st_ts_panel_notifier_callback\0".as_ptr()) as *const u8), (*(notification)).notif_type, ((((*(notification)).notif_data).early_trigger) as i32), (((*(info)).sensor_sleep) as i32));
    match (((*(notification)).notif_type) as i128) {
        2 => '__kf_sw_1: {
            if (!(((*(notification)).notif_data).early_trigger)) {
                logError((0 as i32), ((b"%s %s: DRM_PANEL_EVENT_UNBLANK\n\0".as_ptr()) as *const u8), __loc_tag, ((b"st_ts_panel_notifier_callback\0".as_ptr()) as *const u8));
                queue_work((*(info)).event_wq, (((&raw mut (*(info)).resume_work)) as *mut work_struct));
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (!(((*(notification)).notif_data).early_trigger)) {
                logError((0 as i32), ((b"%s %s: DRM_PANEL_EVENT_BLANK\n\0".as_ptr()) as *const u8), __loc_tag, ((b"st_ts_panel_notifier_callback\0".as_ptr()) as *const u8));
                queue_work((*(info)).event_wq, (((&raw mut (*(info)).suspend_work)) as *mut work_struct));
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            logError((0 as i32), ((b"%s %s:received lp event\n\0".as_ptr()) as *const u8), __loc_tag, ((b"st_ts_panel_notifier_callback\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            logError((0 as i32), ((b"%s %s: Received fps change old fps:%d new fps:%d\n\0".as_ptr()) as *const u8), __loc_tag, ((b"st_ts_panel_notifier_callback\0".as_ptr()) as *const u8), ((*(notification)).notif_data).old_fps, ((*(notification)).notif_data).new_fps);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            logError((0 as i32), ((b"%s %s:notification serviced :%d\n\0".as_ptr()) as *const u8), __loc_tag, ((b"st_ts_panel_notifier_callback\0".as_ptr()) as *const u8), (*(notification)).notif_type);
            break '__kf_sw_1;
        },
    }
}

// source line 3864
unsafe extern "C" fn fts_get_reg(mut info: *mut fts_ts_info, mut get: bool) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut bdata: *const fts_hw_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *const fts_hw_platform_data);
    '__lbl_regulator_put: {
        bdata = (((*(info)).board) as *const fts_hw_platform_data);
        if (!(get)) {
            retval = (0 as i32);
            break '__lbl_regulator_put;
        }
        if (((((*(bdata)).vdd_reg_name) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)))) && ((((((*((*(bdata)).vdd_reg_name))) as i32)) != ((0 as i32))))) {
            (*(info)).vdd_reg = regulator_get((*(info)).dev, (*(bdata)).vdd_reg_name);
            if __kforge_is_err((((*(info)).vdd_reg) as *const core::ffi::c_void)) {
                logError((1 as i32), ((b"%s %s: Failed to get power regulator\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_get_reg\0".as_ptr()) as *const u8));
                retval = ((__kforge_ptr_err((((*(info)).vdd_reg) as *const core::ffi::c_void))) as i32);
                break '__lbl_regulator_put;
            }
        }
        if (((((*(bdata)).avdd_reg_name) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)))) && ((((((*((*(bdata)).avdd_reg_name))) as i32)) != ((0 as i32))))) {
            (*(info)).avdd_reg = regulator_get((*(info)).dev, (*(bdata)).avdd_reg_name);
            if __kforge_is_err((((*(info)).avdd_reg) as *const core::ffi::c_void)) {
                logError((1 as i32), ((b"%s %s: Failed to get bus pullup regulator\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_get_reg\0".as_ptr()) as *const u8));
                retval = ((__kforge_ptr_err((((*(info)).avdd_reg) as *const core::ffi::c_void))) as i32);
                break '__lbl_regulator_put;
            }
        }
        return (0 as i32);
    } // label: regulator_put
    if !((*(info)).vdd_reg).is_null() {
        regulator_put((*(info)).vdd_reg);
        (*(info)).vdd_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    }
    if !((*(info)).avdd_reg).is_null() {
        regulator_put((*(info)).avdd_reg);
        (*(info)).avdd_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    }
    return retval;
    0 as i32
}

// source line 3922
unsafe extern "C" fn fts_enable_reg(mut info: *mut fts_ts_info, mut enable: bool) -> i32 {
    let mut retval: i32 = 0 as i32;
    '__lbl_exit: {
        '__lbl_disable_bus_reg: {
            '__lbl_disable_pwr_reg: {
                '__lbl_set_reset_gpio_input: {
                    if (!(enable)) {
                        retval = (0 as i32);
                        break '__lbl_set_reset_gpio_input;
                    }
                    if !((*(info)).vdd_reg).is_null() {
                        retval = regulator_enable((*(info)).vdd_reg);
                        if ((retval) < ((0 as i32))) {
                            logError((1 as i32), ((b"%s %s: Failed to enable bus regulator\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_enable_reg\0".as_ptr()) as *const u8));
                            break '__lbl_exit;
                        }
                    }
                    if !((*(info)).avdd_reg).is_null() {
                        retval = regulator_enable((*(info)).avdd_reg);
                        if ((retval) < ((0 as i32))) {
                            logError((1 as i32), ((b"%s %s: Failed to enable power regulator\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_enable_reg\0".as_ptr()) as *const u8));
                            break '__lbl_disable_bus_reg;
                        }
                    }
                    if (((*((*(info)).board)).reset_gpio) >= ((0 as i32))) {
                        retval = gpio_direction_output((((*((*(info)).board)).reset_gpio) as u32), (0 as i32));
                        if ((retval) < ((0 as i32))) {
                            logError((1 as i32), ((b"%s %s: Failed to configure reset GPIO\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_enable_reg\0".as_ptr()) as *const u8));
                            break '__lbl_disable_pwr_reg;
                        }
                    }
                    return (0 as i32);
                } // label: set_reset_gpio_input
                if (((*((*(info)).board)).reset_gpio) >= ((0 as i32))) {
                    retval = gpio_direction_input((((*((*(info)).board)).reset_gpio) as u32));
                }
            } // label: disable_pwr_reg
            if !((*(info)).avdd_reg).is_null() {
                regulator_disable((*(info)).avdd_reg);
            }
        } // label: disable_bus_reg
        if !((*(info)).vdd_reg).is_null() {
            regulator_disable((*(info)).vdd_reg);
        }
    } // label: exit
    return retval;
    0 as i32
}

// source line 3988
unsafe extern "C" fn fts_gpio_setup(mut gpio: i32, mut config: bool, mut dir: i32, mut state: i32) -> i32 {
    let mut retval: i32 = (0 as i32);
    let mut buf: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    if config {
        snprintf((((&raw mut (buf))) as *mut u8), (((16 as i32)) as u64), ((b"fts_gpio_%u\n\0".as_ptr()) as *const u8), gpio);
        retval = gpio_request(((gpio) as u32), (((((&raw mut (buf))) as *mut u8)) as *const u8));
        if (retval) != 0 {
            logError((1 as i32), ((b"%s %s: Failed to get gpio %d (code: %d)\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_gpio_setup\0".as_ptr()) as *const u8), gpio, retval);
            return retval;
        }
        if ((dir) == ((0 as i32))) {
            retval = gpio_direction_input(((gpio) as u32));
        } else {
            retval = gpio_direction_output(((gpio) as u32), state);
        }
        if (retval) != 0 {
            logError((1 as i32), ((b"%s %s: Failed to set gpio %d direction\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_gpio_setup\0".as_ptr()) as *const u8), gpio);
            return retval;
        }
    } else {
        gpio_free(((gpio) as u32));
    }
    return retval;
}

// source line 4025
unsafe extern "C" fn fts_set_gpio(mut info: *mut fts_ts_info) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut bdata: *mut fts_hw_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_hw_platform_data);
    '__lbl_err_gpio_irq: {
        '__lbl_err_gpio_reset: {
            bdata = (*(info)).board;
            retval = fts_gpio_setup((*(bdata)).irq_gpio, ((1 as i32)) != 0, (0 as i32), (0 as i32));
            if ((retval) < ((0 as i32))) {
                logError((1 as i32), ((b"%s %s: Failed to configure irq GPIO\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_set_gpio\0".as_ptr()) as *const u8));
                break '__lbl_err_gpio_irq;
            }
            if (((*(bdata)).reset_gpio) >= ((0 as i32))) {
                retval = fts_gpio_setup((*(bdata)).reset_gpio, ((1 as i32)) != 0, (1 as i32), (0 as i32));
                if ((retval) < ((0 as i32))) {
                    logError((1 as i32), ((b"%s %s: Failed to configure reset GPIO\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_set_gpio\0".as_ptr()) as *const u8));
                    break '__lbl_err_gpio_reset;
                }
            }
            if (((*(bdata)).reset_gpio) >= ((0 as i32))) {
                gpio_set_value((((*(bdata)).reset_gpio) as u32), (0 as i32));
                msleep((((10 as i32)) as u32));
                gpio_set_value((((*(bdata)).reset_gpio) as u32), (1 as i32));
            }
            return (0 as i32);
        } // label: err_gpio_reset
        fts_gpio_setup((*(bdata)).irq_gpio, ((0 as i32)) != 0, (0 as i32), (0 as i32));
        (*(bdata)).reset_gpio = ((1 as i32)).wrapping_neg();
    } // label: err_gpio_irq
    return retval;
    0 as i32
}

// source line 4069
unsafe extern "C" fn parse_dt(mut dev: *mut device, mut bdata: *mut fts_hw_platform_data) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut np: *mut device_node = (*(dev)).of_node;
    (*(bdata)).irq_gpio = of_get_named_gpio(((np) as *const device_node), ((b"st,irq-gpio\0".as_ptr()) as *const u8), (0 as i32));
    logError((0 as i32), ((b"%s irq_gpio = %d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(bdata)).irq_gpio);
    if of_property_read_bool(((np) as *const device_node), ((b"st,reset-gpio\0".as_ptr()) as *const u8)) {
        (*(bdata)).reset_gpio = of_get_named_gpio(((np) as *const device_node), ((b"st,reset-gpio\0".as_ptr()) as *const u8), (0 as i32));
        logError((0 as i32), ((b"%s reset_gpio =%d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(bdata)).reset_gpio);
    } else {
        (*(bdata)).reset_gpio = ((1 as i32)).wrapping_neg();
    }
    retval = of_property_read_u32(((np) as *const device_node), ((b"st,irq-flags\0".as_ptr()) as *const u8), (((&raw mut (*(bdata)).irq_flags)) as *mut u32));
    if (retval) != 0 {
        (*(bdata)).irq_flags = (((8 as i32)) as u32);
        logError((0 as i32), ((b"%s default use low level irq trigger flags:%d\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (*(bdata)).irq_flags);
    }
    retval = of_property_read_string(((np) as *const device_node), ((b"st,regulator_dvdd\0".as_ptr()) as *const u8), (((&raw mut (name))) as *mut *const u8));
    if ((retval) == (((22 as i32)).wrapping_neg())) {
        (*(bdata)).vdd_reg_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    } else {
        if ((retval) < ((0 as i32))) {
            return retval;
        } else {
            (*(bdata)).vdd_reg_name = name;
            logError((0 as i32), ((b"%s pwr_reg_name = %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), name);
        }
    }
    retval = of_property_read_string(((np) as *const device_node), ((b"st,regulator_avdd\0".as_ptr()) as *const u8), (((&raw mut (name))) as *mut *const u8));
    if ((retval) == (((22 as i32)).wrapping_neg())) {
        (*(bdata)).avdd_reg_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    } else {
        if ((retval) < ((0 as i32))) {
            return retval;
        } else {
            (*(bdata)).avdd_reg_name = name;
            logError((0 as i32), ((b"%s bus_reg_name = %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), name);
        }
    }
    return (0 as i32);
}

// source line 4116
unsafe extern "C" fn st_check_dt(mut np: *mut device_node) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    count = of_count_phandle_with_args(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if ((count) <= ((0 as i32))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            node = of_parse_phandle(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), i);
            panel = of_drm_find_panel(((node) as *const device_node));
            of_node_put(node);
            if (!(__kforge_is_err(((panel) as *const core::ffi::c_void)))) {
                active_panel = panel;
                return (0 as i32);
            }
        }
    }
    return ((__kforge_ptr_err(((panel) as *const core::ffi::c_void))) as i32);
}

// source line 4140
unsafe extern "C" fn st_check_default_tp(mut dt: *mut device_node, mut prop: *const u8) -> i32 {
    let mut active_tp: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut count: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut score: i32 = 0 as i32;
    let mut active: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        active_tp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
        score = (0 as i32);
        count = of_property_count_strings((((*(dt)).parent) as *const device_node), prop);
        if ((((count) <= ((0 as i32)))) || (((count) > ((3 as i32))))) {
            return ((19 as i32)).wrapping_neg();
        }
        active_tp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *const u8);
        if (!(!(active_tp).is_null())) {
            logError((0 as i32), ((b"active_tp alloc failed\n\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        ret = of_property_read_string_array((((*(dt)).parent) as *const device_node), prop, active_tp, ((count) as u64));
        if ((ret) < ((0 as i32))) {
            logError((0 as i32), ((b"fail to read %s %d\n\0".as_ptr()) as *const u8), prop, ret);
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                active = (*(active_tp).wrapping_offset((i) as isize));
                if ((active) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
                    tmp = of_device_is_compatible(((dt) as *const device_node), active);
                    if ((tmp) > ((0 as i32))) {
                        { let __old = score; let __nv = (__old).wrapping_add(1); score = __nv; __old };
                        break '__kf_loop_1;
                    }
                }
            }
        }
        if ((score) <= ((0 as i32))) {
            logError((0 as i32), ((b"not match this driver\n\0".as_ptr()) as *const u8));
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    kfree(((active_tp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4188
unsafe extern "C" fn st_ts_suspend_helper(mut data: *mut core::ffi::c_void) -> i32 {
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    if (((!(!(info).is_null()))) || ((!((*(info)).ready)))) {
        return (0 as i32);
    }
    queue_work((*(info)).event_wq, (((&raw mut (*(info)).suspend_work)) as *mut work_struct));
    return (0 as i32);
}

// source line 4200
unsafe extern "C" fn st_ts_resume_helper(mut data: *mut core::ffi::c_void) -> i32 {
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    if (((!(!(info).is_null()))) || ((!((*(info)).ready)))) {
        return (0 as i32);
    }
    queue_work((*(info)).event_wq, (((&raw mut (*(info)).resume_work)) as *mut work_struct));
    return (0 as i32);
}

// source line 4212
unsafe extern "C" fn st_ts_enable_touch_irq(mut data: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    if enable {
        ret = fts_enableInterrupt(info);
    } else {
        ret = fts_disableInterrupt(info);
    }
    return ret;
}

// source line 4225
unsafe extern "C" fn st_ts_pre_la_tui_enable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    mutex_lock((((&raw mut (*(info)).tui_transition_lock)) as *mut mutex));
    fts_disableInterrupt(info);
    flush_work((((&raw mut (*(info)).resume_work)) as *mut work_struct));
    flush_work((((&raw mut (*(info)).work)) as *mut work_struct));
    return (0 as i32);
}

// source line 4237
unsafe extern "C" fn st_ts_post_la_tui_enable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    cancel_work_sync((((&raw mut (*(info)).work)) as *mut work_struct));
    release_all_touches(info);
    mutex_unlock((((&raw mut (*(info)).tui_transition_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 4247
unsafe extern "C" fn st_ts_post_le_tui_enable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut error: i32 = 0 as i32;
    let mut readData: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    logError((1 as i32), ((b"%s Reading chip id\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    error = fts_writeReadU8UX(info, (((251 as i32)) as u8), (((4 as i32)) as u32), (((536870912 as i32)) as u64), (((&raw mut (readData))) as *mut u8), (2 as i32), (1 as i32));
    logError((1 as i32), ((b"%s chip id: %02X %02X!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), (((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
    if (((((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((54 as i32)))) || ((((((*((((&raw mut (readData))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((64 as i32))))) {
        logError((1 as i32), ((b"%s wrong chip id detected!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return (((2147483654 as u32)) as i32);
    }
    logError((1 as i32), ((b"%s chip id read successful!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    return (0 as i32);
}

// source line 4268
unsafe extern "C" fn st_ts_pre_le_tui_disable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    flush_work((((&raw mut (*(info)).work)) as *mut work_struct));
    return (0 as i32);
}

// source line 4277
unsafe extern "C" fn st_ts_post_le_tui_disable(mut data: *mut core::ffi::c_void) -> i32 {
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    cancel_work_sync((((&raw mut (*(info)).work)) as *mut work_struct));
    release_all_touches(info);
    return (0 as i32);
}

// source line 4286
unsafe extern "C" fn st_ts_get_irq_num(mut data: *mut core::ffi::c_void) -> i32 {
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    return (*(info)).irq;
}

// source line 4293
unsafe extern "C" fn st_ts_set_irq_num(mut data: *mut core::ffi::c_void, mut irq: i32) -> i32 {
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    (*(info)).irq = irq;
    return (0 as i32);
}

// source line 4302
unsafe extern "C" fn st_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut info: *mut fts_ts_info = ((data) as *mut fts_ts_info);
    if (!((mutex_trylock((((&raw mut (*(info)).tui_transition_lock)) as *mut mutex))) != 0)) {
        return (((1 as i32)) as u32);
    }
    fts_interrupt_handler(irq, data);
    mutex_unlock((((&raw mut (*(info)).tui_transition_lock)) as *mut mutex));
    return (((1 as i32)) as u32);
}

// source line 4317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_get_touch_type(mut np: *mut device_node) -> i32 {
    let mut touch_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = of_property_read_string(((np) as *const device_node), ((b"st,touch-type\0".as_ptr()) as *const u8), (((&raw mut (touch_type))) as *mut *const u8));
    if (ret) != 0 {
        logError((1 as i32), ((b"%s %s: No touch type\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"fts_get_touch_type\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((strcmp(touch_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
        ret = (0 as i32);
    } else {
        if (!((strcmp(touch_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
            ret = (1 as i32);
        } else {
            ret = ((22 as i32)).wrapping_neg();
        }
    }
    return ret;
}

// source line 4338
unsafe extern "C" fn st_ts_fill_qts_vendor_data(mut qts_vendor_data: *mut qts_vendor_data, mut info: *mut fts_ts_info) {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut touch_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = (0 as i32);
    node = (*((*(info)).dev)).of_node;
    rc = of_property_read_string(((node) as *const device_node), ((b"st,touch-type\0".as_ptr()) as *const u8), (((&raw mut (touch_type))) as *mut *const u8));
    if (rc) != 0 {
        logError((1 as i32), ((b"%s %s: No touch type\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_ts_fill_qts_vendor_data\0".as_ptr()) as *const u8));
        return;
    }
    if (!((strcmp(touch_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
        (*(qts_vendor_data)).client_type = (0 as u32);
    } else {
        (*(qts_vendor_data)).client_type = (((1 as i32)) as u32);
    }
    if (((((*(info)).bus_type) as i32)) == ((24 as i32))) {
        (*(qts_vendor_data)).client = (*(info)).i2c_client;
        (*(qts_vendor_data)).spi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spi_device);
        (*(qts_vendor_data)).bus_type = (((1 as i32)) as u32);
    } else {
        (*(qts_vendor_data)).client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
        (*(qts_vendor_data)).spi = (*(info)).spi_client;
        (*(qts_vendor_data)).bus_type = (((2 as i32)) as u32);
    }
    (*(qts_vendor_data)).vendor_data = ((info) as *mut core::ffi::c_void);
    (*(qts_vendor_data)).schedule_suspend = ((0 as i32)) != 0;
    (*(qts_vendor_data)).schedule_resume = ((0 as i32)) != 0;
    (*(qts_vendor_data)).irq_gpio_flags = (*((*(info)).board)).irq_flags;
    (*(qts_vendor_data)).irq_gpio = (((*((*(info)).board)).irq_gpio) as u32);
    (*(qts_vendor_data)).reset_gpio = (((*((*(info)).board)).reset_gpio) as u32);
    ((*(qts_vendor_data)).qts_vendor_ops).suspend = Some(st_ts_suspend_helper);
    ((*(qts_vendor_data)).qts_vendor_ops).resume = Some(st_ts_resume_helper);
    ((*(qts_vendor_data)).qts_vendor_ops).enable_touch_irq = Some(st_ts_enable_touch_irq);
    ((*(qts_vendor_data)).qts_vendor_ops).get_irq_num = Some(st_ts_get_irq_num);
    ((*(qts_vendor_data)).qts_vendor_ops).set_irq_num = Some(st_ts_set_irq_num);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_la_tui_enable = Some(st_ts_pre_la_tui_enable);
    ((*(qts_vendor_data)).qts_vendor_ops).post_la_tui_enable = Some(st_ts_post_la_tui_enable);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_la_tui_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).post_la_tui_disable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_le_tui_enable = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>::None);
    ((*(qts_vendor_data)).qts_vendor_ops).post_le_tui_enable = Some(st_ts_post_le_tui_enable);
    ((*(qts_vendor_data)).qts_vendor_ops).pre_le_tui_disable = Some(st_ts_pre_le_tui_disable);
    ((*(qts_vendor_data)).qts_vendor_ops).post_le_tui_disable = Some(st_ts_post_le_tui_disable);
    ((*(qts_vendor_data)).qts_vendor_ops).irq_handler = Some(st_irq_handler);
}

// source line 4390
unsafe extern "C" fn st_ts_set_input_property(mut info: *mut fts_ts_info) -> i32 {
    let mut retval: i32 = (0 as i32);
    (*(info)).input_dev = input_allocate_device();
    if (!(!((*(info)).input_dev).is_null())) {
        logError((1 as i32), ((b"%s ERROR: No such input device defined!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return ((19 as i32)).wrapping_neg();
    }
    ((*((*(info)).input_dev)).dev).parent = (*(info)).dev;
    (*((*(info)).input_dev)).name = ((b"fts\0".as_ptr()) as *const u8);
    snprintf((((&raw mut (fts_ts_phys))) as *mut u8), (64u64), ((b"%s/input0\0".as_ptr()) as *const u8), (*((*(info)).input_dev)).name);
    (*((*(info)).input_dev)).phys = (((((&raw mut (fts_ts_phys))) as *mut u8)) as *const u8);
    ((*((*(info)).input_dev)).id).bustype = (*(info)).bus_type;
    ((*((*(info)).input_dev)).id).vendor = (((1 as i32)) as u16);
    ((*((*(info)).input_dev)).id).product = (((2 as i32)) as u16);
    ((*((*(info)).input_dev)).id).version = (((256 as i32)) as u16);
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(info)).input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((0 as u64), (((((&raw mut (*((*(info)).input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((0 as u64), (((((&raw mut (*((*(info)).input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(info)).input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*((*(info)).input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((1 as i32)) as u64), (((((&raw mut (*((*(info)).input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(info)).input_dev)).evbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((3 as i32)) as u64), (((((&raw mut (*((*(info)).input_dev)).evbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((3 as i32)) as u64), (((((&raw mut (*((*(info)).input_dev)).evbit)) as *mut u64)) as *mut u64)); } });
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(info)).input_dev)).keybit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((330 as i32)) as u64), (((((&raw mut (*((*(info)).input_dev)).keybit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((330 as i32)) as u64), (((((&raw mut (*((*(info)).input_dev)).keybit)) as *mut u64)) as *mut u64)); } });
    input_mt_init_slots((*(info)).input_dev, (((10 as i32)) as u32), (((2 as i32)) as u32));
    input_set_abs_params((*(info)).input_dev, (((53 as i32)) as u32), (0 as i32), (1440 as i32), (0 as i32), (0 as i32));
    input_set_abs_params((*(info)).input_dev, (((54 as i32)) as u32), (0 as i32), (3200 as i32), (0 as i32), (0 as i32));
    input_set_abs_params((*(info)).input_dev, (((48 as i32)) as u32), (0 as i32), (127 as i32), (0 as i32), (0 as i32));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(info)).input_report_mutex)) as *mut mutex), ((b"&(info->input_report_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(info)).fts_int)) as *mut mutex), ((b"&info->fts_int\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    retval = input_register_device((*(info)).input_dev);
    if (retval) != 0 {
        logError((1 as i32), ((b"%s ERROR: No such input device\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        input_free_device((*(info)).input_dev);
        return retval;
    }
    return (0 as i32);
}

// source line 4482
unsafe extern "C" fn st_ts_pinctrl_init(mut info: *mut fts_ts_info) -> i32 {
    let mut retval: i32 = 0 as i32;
    '__lbl_err_pinctrl_get: {
        '__lbl_err_pinctrl_lookup: {
            retval = (0 as i32);
            (*(info)).pinctrl = devm_pinctrl_get((*(info)).dev);
            if IS_ERR_OR_NULL((((*(info)).pinctrl) as *const core::ffi::c_void)) {
                logError((1 as i32), ((b"Failed to get pinctrl, please check dts\0".as_ptr()) as *const u8));
                retval = ((__kforge_ptr_err((((*(info)).pinctrl) as *const core::ffi::c_void))) as i32);
                break '__lbl_err_pinctrl_get;
            }
            (*(info)).pins_active = pinctrl_lookup_state((*(info)).pinctrl, ((b"pmx_ts_active\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(info)).pins_active) as *const core::ffi::c_void)) {
                logError((1 as i32), ((b"Pin state[active] not found\0".as_ptr()) as *const u8));
                retval = ((__kforge_ptr_err((((*(info)).pins_active) as *const core::ffi::c_void))) as i32);
                break '__lbl_err_pinctrl_lookup;
            }
            (*(info)).pins_suspend = pinctrl_lookup_state((*(info)).pinctrl, ((b"pmx_ts_suspend\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(info)).pins_suspend) as *const core::ffi::c_void)) {
                logError((1 as i32), ((b"Pin state[suspend] not found\0".as_ptr()) as *const u8));
                retval = ((__kforge_ptr_err((((*(info)).pins_suspend) as *const core::ffi::c_void))) as i32);
                break '__lbl_err_pinctrl_lookup;
            }
            return (0 as i32);
        } // label: err_pinctrl_lookup
        if !((*(info)).pinctrl).is_null() {
            devm_pinctrl_put((*(info)).pinctrl);
        }
    } // label: err_pinctrl_get
    (*(info)).pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
    (*(info)).pins_suspend = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    (*(info)).pins_active = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    return retval;
    0 as i32
}

// source line 4519
unsafe extern "C" fn st_ts_set_regulators_gpio(mut info: *mut fts_ts_info) -> i32 {
    let mut retval: i32 = (0 as i32);
    retval = st_ts_pinctrl_init(info);
    if (retval) != 0 {
        logError((1 as i32), ((b"%s ERROR: %s: Failed to init pinctrl\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_ts_set_regulators_gpio\0".as_ptr()) as *const u8));
        return retval;
    }
    retval = fts_set_pinctrl_state(info, ((1 as i32)) != 0);
    if (retval) != 0 {
        return retval;
    }
    logError((1 as i32), ((b"%s SET Regulators:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    retval = fts_get_reg(info, ((1 as i32)) != 0);
    if (retval) != 0 {
        logError((1 as i32), ((b"%s ERROR: %s: Failed to get regulators\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_ts_set_regulators_gpio\0".as_ptr()) as *const u8));
        return retval;
    }
    retval = fts_enable_reg(info, ((1 as i32)) != 0);
    if (retval) != 0 {
        logError((1 as i32), ((b"%s %s: ERROR Failed to enable regulators\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_ts_set_regulators_gpio\0".as_ptr()) as *const u8));
        return retval;
    }
    logError((1 as i32), ((b"%s SET GPIOS:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    retval = fts_set_gpio(info);
    if (retval) != 0 {
        logError((1 as i32), ((b"%s %s: ERROR Failed to set up GPIO's\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_ts_set_regulators_gpio\0".as_ptr()) as *const u8));
        return retval;
    }
    (*(info)).irq = gpio_to_irq((((*((*(info)).board)).irq_gpio) as u32));
    return (0 as i32);
}

// source line 4570
unsafe extern "C" fn st_fts_probe_entry(mut info: *mut fts_ts_info) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut dp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut qts_vendor_data: qts_vendor_data = core::mem::zeroed::<qts_vendor_data>();
    let mut qts_en: bool = false;
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__4: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__3: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_ProbeErrorExit_1: {
        '__lbl_ProbeErrorExit_2: {
            '__lbl_ProbeErrorExit_4: {
                '__lbl_ProbeErrorExit_5: {
                    '__lbl_ProbeErrorExit_6: {
                        retval = (0 as i32);
                        dp = (*((*(info)).dev)).of_node;
                        qts_en = ((0 as i32)) != 0;
                        logError((1 as i32), ((b"%s %s: driver probe begin!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_fts_probe_entry\0".as_ptr()) as *const u8));
                        logError((1 as i32), ((b"%s driver ver. %s\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"5.2.20\0".as_ptr()) as *mut u8));
                        if !(dp).is_null() {
                            (*(info)).board = ((devm_kzalloc((*(info)).dev, (40u64), (3264 as u32))) as *mut fts_hw_platform_data);
                            if (!(!((*(info)).board).is_null())) {
                                logError((1 as i32), ((b"%s ERROR:info.board kzalloc failed\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                                retval = ((19 as i32)).wrapping_neg();
                                break '__lbl_ProbeErrorExit_1;
                            }
                            parse_dt((*(info)).dev, (*(info)).board);
                        }
                        retval = st_ts_set_regulators_gpio(info);
                        if (retval) != 0 {
                            break '__lbl_ProbeErrorExit_2;
                        }
                        logError((1 as i32), ((b"%s SET Event Handler:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        (*(info)).wakesrc = wakeup_source_register((*(info)).dev, ((b"fts_tp\0".as_ptr()) as *const u8));
                        qts_en = of_property_read_bool(((dp) as *const device_node), ((b"st,qts_en\0".as_ptr()) as *const u8));
                        if qts_en {
                            {
                                __mutex_init((((&raw mut (*(info)).tui_transition_lock)) as *mut mutex), ((b"&info->tui_transition_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                            }
                            st_ts_fill_qts_vendor_data((((&raw mut (qts_vendor_data))) as *mut qts_vendor_data), info);
                            retval = qts_client_register((((&raw mut (qts_vendor_data))) as *mut qts_vendor_data));
                            if (retval) != 0 {
                                { {
}
_printk(((b"\x013qts client register failed, rc %d\n\0".as_ptr()) as *const u8), retval) };
                                break '__lbl_ProbeErrorExit_4;
                            }
                            (*(info)).qts_en = qts_en;
                        }
                        (*(info)).event_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"fts-event-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"fts-event-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
}
_res } };
                        if (!(!((*(info)).event_wq).is_null())) {
                            logError((1 as i32), ((b"%s ERROR: Cannot create work thread\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                            retval = ((12 as i32)).wrapping_neg();
                            break '__lbl_ProbeErrorExit_4;
                        }
                        {
                            {
                                __init_work((((&raw mut (*(info)).work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(info)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(info)).work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(info)).work)) as *mut work_struct))).func = Some(fts_event_handler);
                            }
                        }
                        {
                            {
                                __init_work((((&raw mut (*(info)).resume_work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(info)).resume_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(info)).resume_work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(info)).resume_work)) as *mut work_struct))).func = Some(fts_resume_work);
                            }
                        }
                        {
                            {
                                __init_work((((&raw mut (*(info)).suspend_work)) as *mut work_struct), (0 as i32));
                                (*((((&raw mut (*(info)).suspend_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(info)).suspend_work)) as *mut work_struct))).entry)) as *mut list_head));
                                (*((((&raw mut (*(info)).suspend_work)) as *mut work_struct))).func = Some(fts_suspend_work);
                            }
                        }
                        logError((1 as i32), ((b"%s SET Input Device Property:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        retval = st_ts_set_input_property(info);
                        if (retval) != 0 {
                            logError((1 as i32), ((b"%s %s: ERROR Failed to set up Input Device\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_fts_probe_entry\0".as_ptr()) as *const u8));
                            break '__lbl_ProbeErrorExit_5;
                        }
                        (*(info)).touch_id = (0 as u64);
                        (*(info)).gesture_enabled = (0 as i32);
                        (*(info)).glove_enabled = (0 as i32);
                        (*(info)).charger_enabled = (0 as i32);
                        (*(info)).cover_enabled = (0 as i32);
                        (*(info)).grip_enabled = (0 as i32);
                        (*(info)).resume_bit = (1 as i32);
                        (*(info)).is_primary = ((if ((fts_get_touch_type(dp)) == ((0 as i32))) { (1 as i32) } else { (0 as i32) })) != 0;
                        logError((1 as i32), ((b"%s Init Core Lib:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        initCore(info);
                        fts_system_reset(info);
                        logError((1 as i32), ((b"%s Device Initialization:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        retval = fts_init(info);
                        if (retval) != 0 {
                            logError((1 as i32), ((b"%s Cannot initialize the device ERROR %08X\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), retval);
                            break '__lbl_ProbeErrorExit_6;
                        }
                        logError((1 as i32), ((b"%s SET Auto Fw Update:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        (*(info)).fwu_workqueue = { { let mut _res__4: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__5: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__4 = alloc_workqueue_noprof(((b"fts-fwu-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__4 = alloc_workqueue_noprof(((b"fts-fwu-queue\0".as_ptr()) as *const u8), (((50 as i32)) as u32), (1 as i32));
}
_res__4 } };
                        if (!(!((*(info)).fwu_workqueue).is_null())) {
                            logError((1 as i32), ((b"%s ERROR: Cannot create fwu work thread\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                            retval = ((19 as i32)).wrapping_neg();
                            break '__lbl_ProbeErrorExit_6;
                        }
                        {
                            {
                                {
                                    __init_work((((&raw mut (*((((&raw mut (*(info)).fwu_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                    (*((((&raw mut (*((((&raw mut (*(info)).fwu_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(info)).fwu_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                    (*((((&raw mut (*((((&raw mut (*(info)).fwu_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(fts_fw_update_auto);
                                }
                            }
                            timer_init_key((((&raw mut (*((((&raw mut (*(info)).fwu_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                        }
                        logError((1 as i32), ((b"%s SET Device File Nodes:\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        ((*(info)).attrs).attrs = (((&raw mut (fts_attr_group))) as *mut *mut attribute);
                        retval = sysfs_create_group((((&raw mut (*((*(info)).dev)).kobj)) as *mut kobject), (((((&raw mut (*(info)).attrs)) as *mut attribute_group)) as *const attribute_group));
                        if (retval) != 0 {
                            logError((1 as i32), ((b"%s ERROR: Cannot create sysfs structure!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                            break '__lbl_ProbeErrorExit_6;
                        }
                        queue_delayed_work((*(info)).fwu_workqueue, (((&raw mut (*(info)).fwu_work)) as *mut delayed_work), msecs_to_jiffies((((1000 as i32)) as u32)));
                        fts_crash_cleaner_register(info);
                        logError((1 as i32), ((b"%s Probe Finished!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
                        return (0 as i32);
                    } // label: ProbeErrorExit_6
                    fts_crash_cleaner_unregister(info);
                    input_unregister_device((*(info)).input_dev);
                } // label: ProbeErrorExit_5
                destroy_workqueue((*(info)).event_wq);
            } // label: ProbeErrorExit_4
            if (*(info)).qts_en {
                qts_client_unregister();
            }
            wakeup_source_unregister((*(info)).wakesrc);
            fts_enable_reg(info, ((0 as i32)) != 0);
            fts_gpio_setup((*((*(info)).board)).reset_gpio, ((0 as i32)) != 0, (0 as i32), (0 as i32));
        } // label: ProbeErrorExit_2
        fts_get_reg(info, ((0 as i32)) != 0);
    } // label: ProbeErrorExit_1
    if (!(IS_ERR_OR_NULL((((*(info)).notifier_cookie) as *const core::ffi::c_void)))) {
        panel_event_notifier_unregister((*(info)).notifier_cookie);
    }
    if (!(IS_ERR_OR_NULL((((qts_vendor_data).notifier_cookie) as *const core::ffi::c_void)))) {
        panel_event_notifier_unregister((qts_vendor_data).notifier_cookie);
    }
    return retval;
    0 as i32
}

// source line 4765
unsafe extern "C" fn st_fts_i2c_probe(mut client: *mut i2c_client) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut info: *mut fts_ts_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_info);
    let mut dp: *mut device_node = ((*(client)).dev).of_node;
    logError((1 as i32), ((b"%s %s: I2C probe begin!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_fts_i2c_probe\0".as_ptr()) as *const u8));
    if (!(i2c_check_functionality((*(client)).adapter, (((1 as i32)) as u32)))) {
        logError((1 as i32), ((b"%s %s: I2C not supported\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_fts_i2c_probe\0".as_ptr()) as *const u8));
        return ((19 as i32)).wrapping_neg();
    }
    ret = st_check_dt(dp);
    if ((ret) == (((517 as i32)).wrapping_neg())) {
        return ret;
    }
    if (ret) != 0 {
        if (!((st_check_default_tp(dp, ((b"qcom,touch-active\0".as_ptr()) as *const u8))) != 0)) {
            ret = ((517 as i32)).wrapping_neg();
        } else {
            ret = ((19 as i32)).wrapping_neg();
        }
        return ret;
    }
    info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((744u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((744u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fts_ts_info);
    if (!(!(info).is_null())) {
        logError((1 as i32), ((b"%s %s: allocate memory for fts_ts_info fail\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_fts_i2c_probe\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    (*(info)).i2c_client = client;
    (*(info)).dev = (((&raw mut (*(client)).dev)) as *mut device);
    (*(info)).bus_type = (((24 as i32)) as u16);
    (*(info)).reset_gpio = ((1 as i32)).wrapping_neg();
    (*(info)).disable_irq_count = (1 as i32);
    i2c_set_clientdata(client, ((info) as *mut core::ffi::c_void));
    ret = st_fts_probe_entry(info);
    if (ret) != 0 {
        logError((1 as i32), ((b"%s %s: ST Touch Screen(I2C BUS) driver probe fail\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_fts_i2c_probe\0".as_ptr()) as *const u8));
        kfree(((info) as *const core::ffi::c_void));
        return ret;
    }
    return (0 as i32);
}

// source line 4822
unsafe extern "C" fn st_fts_spi_probe(mut spi: *mut spi_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut info: *mut fts_ts_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_info);
    let mut dp: *mut device_node = ((*(spi)).dev).of_node;
    logError((1 as i32), ((b"%s %s: SPI probe begin!\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_fts_spi_probe\0".as_ptr()) as *const u8));
    ret = st_check_dt(dp);
    if ((ret) == (((517 as i32)).wrapping_neg())) {
        return ret;
    }
    if (ret) != 0 {
        if (!((st_check_default_tp(dp, ((b"qcom,touch-active\0".as_ptr()) as *const u8))) != 0)) {
            ret = ((517 as i32)).wrapping_neg();
        } else {
            ret = ((19 as i32)).wrapping_neg();
        }
        return ret;
    }
    logError((1 as i32), ((b"%s SPI interface...\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
    (*(spi)).mode = (0 as u32);
    (*(spi)).max_speed_hz = (((7000000 as i32)) as u32);
    (*(spi)).bits_per_word = (((8 as i32)) as u8);
    if ((spi_setup(spi)) < ((0 as i32))) {
        logError((1 as i32), ((b"%s Unsupported SPI functionality\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8));
        return ((5 as i32)).wrapping_neg();
    }
    info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((744u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((744u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut fts_ts_info);
    if (!(!(info).is_null())) {
        logError((1 as i32), ((b"%s %s: allocate memory for fts_ts_info fail\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_fts_spi_probe\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    (*(info)).spi_client = spi;
    (*(info)).dev = (((&raw mut (*(spi)).dev)) as *mut device);
    (*(info)).bus_type = (((28 as i32)) as u16);
    spi_set_drvdata(spi, ((info) as *mut core::ffi::c_void));
    (*(info)).io_tx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((1088 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((1088 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    (*(info)).io_rx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((1088 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((1088 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((!(!((*(info)).io_tx).is_null()))) || ((!(!((*(info)).io_rx).is_null())))) {
        kfree((((*(info)).io_tx) as *const core::ffi::c_void));
        kfree((((*(info)).io_rx) as *const core::ffi::c_void));
        kfree(((info) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(info)).io_lock)) as *mut mutex), ((b"&info->io_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    ret = st_fts_probe_entry(info);
    if (ret) != 0 {
        logError((1 as i32), ((b"%s %s: ST Touch Screen(SPI BUS) driver probe fail\n\0".as_ptr()) as *const u8), (((&raw mut (tag))) as *mut u8), ((b"st_fts_spi_probe\0".as_ptr()) as *const u8));
        mutex_destroy((((&raw mut (*(info)).io_lock)) as *mut mutex));
        kfree((((*(info)).io_tx) as *const core::ffi::c_void));
        kfree((((*(info)).io_rx) as *const core::ffi::c_void));
        kfree(((info) as *const core::ffi::c_void));
        return ret;
    }
    return (0 as i32);
}

// source line 4901
unsafe extern "C" fn st_fts_remove_entry(mut info: *mut fts_ts_info) {
    fts_crash_cleaner_unregister(info);
    sysfs_remove_group((((&raw mut (*((*(info)).dev)).kobj)) as *mut kobject), (((((&raw mut (*(info)).attrs)) as *mut attribute_group)) as *const attribute_group));
    fts_interrupt_uninstall(info);
    qts_client_unregister();
    if (!(IS_ERR_OR_NULL((((*(info)).notifier_cookie) as *const core::ffi::c_void)))) {
        panel_event_notifier_unregister((*(info)).notifier_cookie);
    }
    input_unregister_device((*(info)).input_dev);
    destroy_workqueue((*(info)).event_wq);
    wakeup_source_unregister((*(info)).wakesrc);
    destroy_workqueue((*(info)).fwu_workqueue);
    fts_enable_reg(info, ((0 as i32)) != 0);
    fts_get_reg(info, ((0 as i32)) != 0);
    mutex_destroy((((&raw mut (*(info)).io_lock)) as *mut mutex));
    kfree((((*(info)).io_tx) as *const core::ffi::c_void));
    kfree((((*(info)).io_rx) as *const core::ffi::c_void));
    kfree(((info) as *const core::ffi::c_void));
}

// source line 4944
unsafe extern "C" fn st_fts_i2c_remove(mut client: *mut i2c_client) {
    st_fts_remove_entry(((i2c_get_clientdata(((client) as *const i2c_client))) as *mut fts_ts_info));
}

// source line 4949
unsafe extern "C" fn st_fts_spi_remove(mut spi: *mut spi_device) {
    st_fts_remove_entry(((spi_get_drvdata(((spi) as *const spi_device))) as *mut fts_ts_info));
}

// source line 4993
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn fts_driver_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (fts_i2c_driver))) as *mut i2c_driver));
    { let __old = ret; let __nv = (__old | (__spi_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (fts_spi_driver))) as *mut spi_driver)))); ret = __nv; __nv };
    return ret;
}

// source line 5003
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn fts_driver_exit() {
    i2c_del_driver((((&raw mut (fts_i2c_driver))) as *mut i2c_driver));
    spi_unregister_driver((((&raw mut (fts_spi_driver))) as *mut spi_driver));
}

