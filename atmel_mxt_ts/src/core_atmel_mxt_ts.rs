// ===========================================================================
// LAYER 1: Module Core Logic — atmel_mxt_ts
// Source: qcom/opensource/touch-drivers/atmel_mxt/atmel_mxt_ts.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

extern "C" {
    #[link_name = "__kabi_wrap_atmel_mxt_ts_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut dev_attr_fw_version: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fw_version\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(mxt_fw_version_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_hw_version: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"hw_version\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(mxt_hw_version_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_object: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"object\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(mxt_object_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_update_fw: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"update_fw\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(mxt_update_fw_store);
__init } };
    pub static mut mxt_attrs: [*mut attribute; 5] = unsafe { { let mut __init: [*mut attribute; 5] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_fw_version).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_hw_version).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_object).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_update_fw).attr)) as *mut attribute);
__init[4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mxt_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (mxt_attrs))) as *mut *mut attribute);
__init } };
    pub static mut active_panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    pub static mxt_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(mxt_suspend);
__init.resume = Some(mxt_resume);
__init.freeze = Some(mxt_suspend);
__init.thaw = Some(mxt_resume);
__init.poweroff = Some(mxt_suspend);
__init.restore = Some(mxt_resume);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static mxt_of_match: [of_device_id; 6] = unsafe { { let mut __init: [of_device_id; 6] = core::mem::zeroed();
__init[0].compatible[0] = 97u8;
__init[0].compatible[1] = 116u8;
__init[0].compatible[2] = 109u8;
__init[0].compatible[3] = 101u8;
__init[0].compatible[4] = 108u8;
__init[0].compatible[5] = 44u8;
__init[0].compatible[6] = 109u8;
__init[0].compatible[7] = 97u8;
__init[0].compatible[8] = 120u8;
__init[0].compatible[9] = 116u8;
__init[0].compatible[10] = 111u8;
__init[0].compatible[11] = 117u8;
__init[0].compatible[12] = 99u8;
__init[0].compatible[13] = 104u8;
__init[1].compatible[0] = 97u8;
__init[1].compatible[1] = 116u8;
__init[1].compatible[2] = 109u8;
__init[1].compatible[3] = 101u8;
__init[1].compatible[4] = 108u8;
__init[1].compatible[5] = 44u8;
__init[1].compatible[6] = 113u8;
__init[1].compatible[7] = 116u8;
__init[1].compatible[8] = 54u8;
__init[1].compatible[9] = 48u8;
__init[1].compatible[10] = 50u8;
__init[1].compatible[11] = 50u8;
__init[1].compatible[12] = 52u8;
__init[1].compatible[13] = 48u8;
__init[1].compatible[14] = 95u8;
__init[1].compatible[15] = 116u8;
__init[1].compatible[16] = 115u8;
__init[2].compatible[0] = 97u8;
__init[2].compatible[1] = 116u8;
__init[2].compatible[2] = 109u8;
__init[2].compatible[3] = 101u8;
__init[2].compatible[4] = 108u8;
__init[2].compatible[5] = 44u8;
__init[2].compatible[6] = 97u8;
__init[2].compatible[7] = 116u8;
__init[2].compatible[8] = 109u8;
__init[2].compatible[9] = 101u8;
__init[2].compatible[10] = 108u8;
__init[2].compatible[11] = 95u8;
__init[2].compatible[12] = 109u8;
__init[2].compatible[13] = 120u8;
__init[2].compatible[14] = 116u8;
__init[2].compatible[15] = 95u8;
__init[2].compatible[16] = 116u8;
__init[2].compatible[17] = 115u8;
__init[3].compatible[0] = 97u8;
__init[3].compatible[1] = 116u8;
__init[3].compatible[2] = 109u8;
__init[3].compatible[3] = 101u8;
__init[3].compatible[4] = 108u8;
__init[3].compatible[5] = 44u8;
__init[3].compatible[6] = 97u8;
__init[3].compatible[7] = 116u8;
__init[3].compatible[8] = 109u8;
__init[3].compatible[9] = 101u8;
__init[3].compatible[10] = 108u8;
__init[3].compatible[11] = 95u8;
__init[3].compatible[12] = 109u8;
__init[3].compatible[13] = 120u8;
__init[3].compatible[14] = 116u8;
__init[3].compatible[15] = 95u8;
__init[3].compatible[16] = 116u8;
__init[3].compatible[17] = 112u8;
__init[4].compatible[0] = 97u8;
__init[4].compatible[1] = 116u8;
__init[4].compatible[2] = 109u8;
__init[4].compatible[3] = 101u8;
__init[4].compatible[4] = 108u8;
__init[4].compatible[5] = 44u8;
__init[4].compatible[6] = 109u8;
__init[4].compatible[7] = 88u8;
__init[4].compatible[8] = 84u8;
__init[4].compatible[9] = 50u8;
__init[4].compatible[10] = 50u8;
__init[4].compatible[11] = 52u8;
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static mxt_id: [i2c_device_id; 6] = unsafe { { let mut __init: [i2c_device_id; 6] = core::mem::zeroed();
__init[0].name[0] = 113u8;
__init[0].name[1] = 116u8;
__init[0].name[2] = 54u8;
__init[0].name[3] = 48u8;
__init[0].name[4] = 50u8;
__init[0].name[5] = 50u8;
__init[0].name[6] = 52u8;
__init[0].name[7] = 48u8;
__init[0].name[8] = 95u8;
__init[0].name[9] = 116u8;
__init[0].name[10] = 115u8;
__init[0].driver_data = (0 as u64);
__init[1].name[0] = 97u8;
__init[1].name[1] = 116u8;
__init[1].name[2] = 109u8;
__init[1].name[3] = 101u8;
__init[1].name[4] = 108u8;
__init[1].name[5] = 95u8;
__init[1].name[6] = 109u8;
__init[1].name[7] = 120u8;
__init[1].name[8] = 116u8;
__init[1].name[9] = 95u8;
__init[1].name[10] = 116u8;
__init[1].name[11] = 115u8;
__init[1].driver_data = (0 as u64);
__init[2].name[0] = 97u8;
__init[2].name[1] = 116u8;
__init[2].name[2] = 109u8;
__init[2].name[3] = 101u8;
__init[2].name[4] = 108u8;
__init[2].name[5] = 95u8;
__init[2].name[6] = 109u8;
__init[2].name[7] = 120u8;
__init[2].name[8] = 116u8;
__init[2].name[9] = 95u8;
__init[2].name[10] = 116u8;
__init[2].name[11] = 112u8;
__init[2].driver_data = (0 as u64);
__init[3].name[0] = 109u8;
__init[3].name[1] = 97u8;
__init[3].name[2] = 120u8;
__init[3].name[3] = 116u8;
__init[3].name[4] = 111u8;
__init[3].name[5] = 117u8;
__init[3].name[6] = 99u8;
__init[3].name[7] = 104u8;
__init[3].driver_data = (0 as u64);
__init[4].name[0] = 109u8;
__init[4].name[1] = 88u8;
__init[4].name[2] = 84u8;
__init[4].name[3] = 50u8;
__init[4].name[4] = 50u8;
__init[4].name[5] = 52u8;
__init[4].driver_data = (0 as u64);
__init } };
    pub static mut mxt_driver: i2c_driver = unsafe { { let mut __init: i2c_driver = core::mem::zeroed();
__init.driver.name = ((b"atmel_mxt_ts\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (mxt_of_match))) as *const of_device_id);
__init.driver.acpi_match_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const acpi_device_id);
__init.driver.pm = (((&raw const (mxt_pm_ops))) as *const dev_pm_ops);
__init.probe = Some(mxt_probe);
__init.remove = Some(mxt_remove);
__init.id_table = (((&raw const (mxt_id))) as *const i2c_device_id);
__init } };
}
use __globals::dev_attr_fw_version;
use __globals::dev_attr_hw_version;
use __globals::dev_attr_object;
use __globals::dev_attr_update_fw;
use __globals::mxt_attrs;
use __globals::mxt_attr_group;
use __globals::active_panel;
use __globals::mxt_pm_ops;
use __globals::mxt_of_match;
use __globals::mxt_id;
use __globals::mxt_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_atmel_mxt_ts__of__mxt_of_match\n.set __mod_device_table__kmod_atmel_mxt_ts__of__mxt_of_match, mxt_of_match\n.type __mod_device_table__kmod_atmel_mxt_ts__of__mxt_of_match, %object\n.size __mod_device_table__kmod_atmel_mxt_ts__of__mxt_of_match, 1200");
core::arch::global_asm!(".globl __mod_device_table__kmod_atmel_mxt_ts__i2c__mxt_id\n.set __mod_device_table__kmod_atmel_mxt_ts__i2c__mxt_id, mxt_id\n.type __mod_device_table__kmod_atmel_mxt_ts__i2c__mxt_id, %object\n.size __mod_device_table__kmod_atmel_mxt_ts__i2c__mxt_id, 192");
core::arch::global_asm!(".globl init_module\n.set init_module, mxt_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, mxt_driver_exit");

// source line 413
unsafe extern "C" fn mxt_obj_size(mut obj: *const mxt_object) -> u64 {
    return ((((((core::ptr::read_unaligned(((&raw const (*(obj)).size_minus_one)) as *const u8)) as i32)).wrapping_add((1 as i32)))) as u64);
}

// source line 418
unsafe extern "C" fn mxt_obj_instances(mut obj: *const mxt_object) -> u64 {
    return ((((((core::ptr::read_unaligned(((&raw const (*(obj)).instances_minus_one)) as *const u8)) as i32)).wrapping_add((1 as i32)))) as u64);
}

// source line 425
unsafe extern "C" fn mxt_object_readable(mut r#type: u32) -> bool {
    match ((r#type) as i128) {
        6 | 7 | 8 | 53 | 9 | 15 | 23 | 52 | 100 | 20 | 22 | 24 | 27 | 40 | 41 | 42 | 47 | 48 | 18 | 19 | 25 | 28 | 38 | 43 | 46 | 71 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    false
}

// source line 460
unsafe extern "C" fn mxt_dump_message(mut data: *mut mxt_data, mut message: *mut u8) {
    {  };
}

// source line 466
unsafe extern "C" fn mxt_wait_for_completion(mut data: *mut mxt_data, mut comp: *mut completion, mut timeout_ms: u32) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut timeout: u64 = msecs_to_jiffies(timeout_ms);
    let mut ret: i64 = wait_for_completion_interruptible_timeout(comp, timeout);
    if ((ret) < ((0 as i64))) {
        return ((ret) as i32);
    } else {
        if ((ret) == ((0 as i64))) {
            { {
}
_dev_err(((dev) as *const device), ((b"Wait for completion timed out.\n\0".as_ptr()) as *const u8));
 };
            return ((110 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 484
unsafe extern "C" fn mxt_bootloader_read(mut data: *mut mxt_data, mut val: *mut u8, mut count: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut msg: i2c_msg = core::mem::zeroed::<i2c_msg>();
    (msg).addr = (((*(data)).bootloader_addr) as u16);
    (msg).flags = (((((((*((*(data)).client)).flags) as i32)) & ((16 as i32)))) as u16);
    { let __lp = ((&raw mut (msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u16))); *__lp = __nv; __nv };
    (msg).len = ((count) as u16);
    (msg).buf = (*(data)).read_buf;
    ret = i2c_transfer((*((*(data)).client)).adapter, (((&raw mut (msg))) as *mut i2c_msg), (1 as i32));
    if ((ret) == ((1 as i32))) {
        memcpy(((val) as *mut core::ffi::c_void), (((msg).buf) as *const core::ffi::c_void), ((count) as u64));
        ret = (0 as i32);
    } else {
        ret = (if ((ret) < ((0 as i32))) { ret } else { ((5 as i32)).wrapping_neg() });
        { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"%s: i2c recv failed (%d)\n\0".as_ptr()) as *const u8), ((b"mxt_bootloader_read\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 509
unsafe extern "C" fn mxt_bootloader_write(mut data: *mut mxt_data, mut val: *const u8, mut count: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut msg: i2c_msg = core::mem::zeroed::<i2c_msg>();
    (msg).addr = (((*(data)).bootloader_addr) as u16);
    (msg).flags = (((((((*((*(data)).client)).flags) as i32)) & ((16 as i32)))) as u16);
    (msg).len = ((count) as u16);
    (msg).buf = ((val) as *mut u8);
    ret = i2c_transfer((*((*(data)).client)).adapter, (((&raw mut (msg))) as *mut i2c_msg), (1 as i32));
    if ((ret) == ((1 as i32))) {
        ret = (0 as i32);
    } else {
        ret = (if ((ret) < ((0 as i32))) { ret } else { ((5 as i32)).wrapping_neg() });
        { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"%s: i2c send failed (%d)\n\0".as_ptr()) as *const u8), ((b"mxt_bootloader_write\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 532
unsafe extern "C" fn mxt_lookup_bootloader_address(mut data: *mut mxt_data, mut retry: bool) -> i32 {
    let mut appmode: u8 = (((*((*(data)).client)).addr) as u8);
    let mut bootloader: u8 = 0 as u8;
    let mut family_id: u8 = (((if !((*(data)).info).is_null() { (((*((*(data)).info)).family_id) as i32) } else { (0 as i32) })) as u8);
    let __kf_sw_s_1: usize = match ((((appmode) as i32)) as i128) {
        74 => 0,
        75 => 1,
        76 => 2,
        77 => 3,
        90 => 4,
        91 => 5,
        _ => 6,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 1 {
            if (((((retry) as i32)) != 0) || (((((family_id) as i32)) >= ((162 as i32))))) {
                bootloader = ((((((appmode) as i32)).wrapping_sub((36 as i32)))) as u8);
                break '__kf_sw_1;
            }
        }
        if __kf_sw_s_1 <= 5 {
            bootloader = ((((((appmode) as i32)).wrapping_sub((38 as i32)))) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"Appmode i2c address 0x%02x not found\n\0".as_ptr()) as *const u8), ((appmode) as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(data)).bootloader_addr = bootloader;
    return (0 as i32);
}

// source line 565
unsafe extern "C" fn mxt_probe_bootloader(mut data: *mut mxt_data, mut alt_address: bool) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut error: i32 = 0 as i32;
    let mut val: u8 = 0 as u8;
    let mut crc_failure: bool = false;
    error = mxt_lookup_bootloader_address(data, alt_address);
    if (error) != 0 {
        return error;
    }
    error = mxt_bootloader_read(data, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
    if (error) != 0 {
        return error;
    }
    crc_failure = ((((((val) as i32)) & ((!((63 as i32)))))) == ((64 as i32)));
    { {
}
_dev_err(((dev) as *const device), ((b"Detected bootloader, status:%02X%s\n\0".as_ptr()) as *const u8), ((val) as i32), (if (((crc_failure) as i32)) != 0 { ((b", APP_CRC_FAIL\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
 };
    return (0 as i32);
}

// source line 589
unsafe extern "C" fn mxt_get_bootloader_version(mut data: *mut mxt_data, mut val: u8) -> u8 {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut ver: u8 = (0 as u8);
    let mut buf: *mut u8 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (((((((val) as u64)) & ((32 as u64)))) != 0) && (!(buf).is_null())) {
        if ((mxt_bootloader_read(data, buf, (((3 as i32)) as u32))) != ((0 as i32))) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: i2c failure\n\0".as_ptr()) as *const u8), ((b"mxt_get_bootloader_version\0".as_ptr()) as *const u8));
 };
            return val;
        }
        {  };
        ver = (*((buf).wrapping_offset(((0 as i32)) as isize)));
        kfree(((buf) as *const core::ffi::c_void));
        return ver;
    } else {
        {  };
        return val;
    }
    0 as u8
}

// source line 613
unsafe extern "C" fn mxt_check_bootloader(mut data: *mut mxt_data, mut state: u32, mut wait: bool) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut val: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                dev = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: recheck
            1 => {
                if wait {
                    ret = mxt_wait_for_completion(data, (((&raw mut (*(data)).bl_completion)) as *mut completion), (((300 as i32)) as u32));
                    if (ret) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"Update wait error %d\n\0".as_ptr()) as *const u8), ret);
 };
                        return ret;
                    }
                }
                ret = mxt_bootloader_read(data, (((&raw mut (val))) as *mut u8), (((1 as i32)) as u32));
                if (ret) != 0 {
                    return ret;
                }
                if ((state) == ((((192 as i32)) as u32))) {
                    val = mxt_get_bootloader_version(data, val);
                }
                match ((state) as i128) {
                    192 | 128 | 64 => '__kf_sw_1: {
                        { let __old = val; let __nv = (__old & ((((!((63 as i32)))) as u8))); val = __nv; __nv };
                        break '__kf_sw_1;
                    },
                    4 => '__kf_sw_1: {
                        if ((((val) as i32)) == ((2 as i32))) {
                            __kforge_lbl = 1; continue '__kforge_sm;
                        } else {
                            if ((((val) as i32)) == ((3 as i32))) {
                                { {
}
_dev_err(((dev) as *const device), ((b"Bootloader CRC fail\n\0".as_ptr()) as *const u8));
 };
                                return ((22 as i32)).wrapping_neg();
                            }
                        }
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        return ((22 as i32)).wrapping_neg();
                    },
                }
                if ((((val) as u32)) != (state)) {
                    { {
}
_dev_err(((dev) as *const device), ((b"Invalid bootloader state %02X != %02X\n\0".as_ptr()) as *const u8), ((val) as i32), state);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 676
unsafe extern "C" fn mxt_send_bootloader_cmd(mut data: *mut mxt_data, mut unlock: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut buf: *mut u8 = (*(data)).cmd_buf;
    if unlock {
        (*(buf)) = (((220 as i32)) as u8);
        (*((buf).wrapping_offset(((1 as i32)) as isize))) = (((170 as i32)) as u8);
    } else {
        (*(buf)) = (((1 as i32)) as u8);
        (*((buf).wrapping_offset(((1 as i32)) as isize))) = (((1 as i32)) as u8);
    }
    ret = mxt_bootloader_write(data, ((buf) as *const u8), (((2 as i32)) as u32));
    if (ret) != 0 {
        return ret;
    }
    return (0 as i32);
}

// source line 696
unsafe extern "C" fn __mxt_read_reg(mut data: *mut mxt_data, mut reg: u16, mut len: u16, mut val: *mut core::ffi::c_void) -> i32 {
    let mut xfer: [i2c_msg; 2] = core::mem::zeroed::<[i2c_msg; 2]>();
    let mut ret: i32 = 0 as i32;
    let mut buf: *mut u8 = (*(data)).cmd_buf;
    let mut client: *mut i2c_client = (*(data)).client;
    (*(buf)) = ((((((reg) as i32)) & ((255 as i32)))) as u8);
    (*((buf).wrapping_offset(((1 as i32)) as isize))) = ((((((((reg) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    ((*((((&raw mut (xfer))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).addr = (*(client)).addr;
    ((*((((&raw mut (xfer))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).flags = (0 as u16);
    ((*((((&raw mut (xfer))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).len = (((2 as i32)) as u16);
    ((*((((&raw mut (xfer))) as *mut i2c_msg)).wrapping_offset(((0 as i32)) as isize))).buf = buf;
    ((*((((&raw mut (xfer))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).addr = (*(client)).addr;
    ((*((((&raw mut (xfer))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).flags = (((1 as i32)) as u16);
    ((*((((&raw mut (xfer))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).len = len;
    ((*((((&raw mut (xfer))) as *mut i2c_msg)).wrapping_offset(((1 as i32)) as isize))).buf = ((val) as *mut u8);
    ret = i2c_transfer((*(client)).adapter, (((&raw mut (xfer))) as *mut i2c_msg), (2 as i32));
    if ((ret) == ((2 as i32))) {
        ret = (0 as i32);
    } else {
        if ((ret) >= ((0 as i32))) {
            ret = ((5 as i32)).wrapping_neg();
        }
        { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"%s: i2c transfer failed (%d)\n\0".as_ptr()) as *const u8), ((b"__mxt_read_reg\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 731
unsafe extern "C" fn __mxt_write_reg(mut client: *mut i2c_client, mut reg: u16, mut len: u16, mut val: *const core::ffi::c_void) -> i32 {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut count: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    count = ((((((len) as i32)).wrapping_add((2 as i32)))) as u64);
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((((reg) as i32)) & ((255 as i32)))) as u8);
    (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((((((((reg) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
    memcpy(((((((buf).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), val, ((len) as u64));
    ret = i2c_master_send(((client) as *const i2c_client), ((buf) as *const u8), ((count) as i32));
    if ((((ret) as u64)) == (count)) {
        ret = (0 as i32);
    } else {
        if ((ret) >= ((0 as i32))) {
            ret = ((5 as i32)).wrapping_neg();
        }
        {  };
    }
    kfree(((buf) as *const core::ffi::c_void));
    return ret;
}

// source line 761
unsafe extern "C" fn mxt_write_reg(mut client: *mut i2c_client, mut reg: u16, mut val: u8) -> i32 {
    return __mxt_write_reg(client, reg, (((1 as i32)) as u16), (((((&raw mut (val))) as *mut u8)) as *const core::ffi::c_void));
}

// source line 767
unsafe extern "C" fn mxt_get_object(mut data: *mut mxt_data, mut r#type: u8) -> *mut mxt_object {
    let mut object: *mut mxt_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_object);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*((*(data)).info)).object_num) as i32)))) { break '__kf_loop_1; }
            object = ((*(data)).object_table).wrapping_offset((i) as isize);
            if ((((core::ptr::read_unaligned(((&raw mut (*(object)).r#type)) as *const u8)) as i32)) == (((r#type) as i32))) {
                return object;
            }
        }
    }
    { {
}
_dev_warn((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"Invalid object type T%u\n\0".as_ptr()) as *const u8), ((r#type) as i32));
 };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_object);
}

// source line 782
unsafe extern "C" fn mxt_proc_t6_messages(mut data: *mut mxt_data, mut msg: *mut u8) {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut status: u8 = (*(msg).wrapping_offset(((1 as i32)) as isize));
    let mut crc: u32 = (((((((((*(msg).wrapping_offset(((2 as i32)) as isize))) as i32)) | ((((((*(msg).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(msg).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) as u32);
    if ((crc) != ((*(data)).config_crc)) {
        (*(data)).config_crc = crc;
        {  };
    }
    complete((((&raw mut (*(data)).crc_completion)) as *mut completion));
    if (((((status) as u64)) & ((128 as u64)))) != 0 {
        complete((((&raw mut (*(data)).reset_completion)) as *mut completion));
    }
    if ((((status) as i32)) != ((((*(data)).t6_status) as i32))) {
        {  };
    }
    (*(data)).t6_status = status;
}

// source line 815
unsafe extern "C" fn mxt_write_object(mut data: *mut mxt_data, mut r#type: u8, mut offset: u8, mut val: u8) -> i32 {
    let mut object: *mut mxt_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_object);
    let mut reg: u16 = 0 as u16;
    object = mxt_get_object(data, r#type);
    if (((!(!(object).is_null()))) || (((((offset) as u64)) >= (mxt_obj_size(((object) as *const mxt_object)))))) {
        return ((22 as i32)).wrapping_neg();
    }
    reg = core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16);
    return mxt_write_reg((*(data)).client, ((((((reg) as i32)).wrapping_add(((offset) as i32)))) as u16), val);
}

// source line 829
unsafe extern "C" fn mxt_input_button(mut data: *mut mxt_data, mut message: *mut u8) {
    let mut input: *mut input_dev = (*(data)).input_dev;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(data)).t19_num_keys))) { break '__kf_loop_1; }
            if (((*((*(data)).t19_keymap).wrapping_offset((i) as isize))) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            input_report_key(input, (*((*(data)).t19_keymap).wrapping_offset((i) as isize)), (((!(((((((*(message).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0))) as i32));
        }
    }
}

// source line 844
unsafe extern "C" fn mxt_input_sync(mut data: *mut mxt_data) {
    input_mt_report_pointer_emulation((*(data)).input_dev, ((*(data)).t19_num_keys) != 0);
    input_sync((*(data)).input_dev);
}

// source line 851
unsafe extern "C" fn mxt_proc_t9_message(mut data: *mut mxt_data, mut message: *mut u8) {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut input_dev: *mut input_dev = (*(data)).input_dev;
    let mut id: i32 = 0 as i32;
    let mut status: u8 = 0 as u8;
    let mut x: i32 = 0 as i32;
    let mut y: i32 = 0 as i32;
    let mut area: i32 = 0 as i32;
    let mut amplitude: i32 = 0 as i32;
    id = (((((*(message).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_sub((((*(data)).T9_reportid_min) as i32)));
    status = (*(message).wrapping_offset(((1 as i32)) as isize));
    x = (((((((*(message).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))) | ((((((((*(message).wrapping_offset(((4 as i32)) as isize))) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))));
    y = (((((((*(message).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((4 as i32)) as u32))) | ((((((*(message).wrapping_offset(((4 as i32)) as isize))) as i32)) & ((15 as i32)))));
    if (((*(data)).max_x) < ((((1024 as i32)) as u32))) {
        { let __old = x; let __nv = (__old >> (((2 as i32)) as u32)); x = __nv; __nv };
    }
    if (((*(data)).max_y) < ((((1024 as i32)) as u32))) {
        { let __old = y; let __nv = (__old >> (((2 as i32)) as u32)); y = __nv; __nv };
    }
    area = (((*(message).wrapping_offset(((5 as i32)) as isize))) as i32);
    amplitude = (((*(message).wrapping_offset(((6 as i32)) as isize))) as i32);
    {  };
    input_mt_slot(input_dev, id);
    if (((((status) as u64)) & ((128 as u64)))) != 0 {
        if (((((status) as u64)) & ((32 as u64)))) != 0 {
            input_mt_report_slot_inactive(input_dev);
            mxt_input_sync(data);
        }
        if (!((amplitude) != 0)) {
            amplitude = (1 as i32);
        }
        if (*(data)).xy_switch {
            let mut __tmp: i32 = x;
            x = y;
            y = __tmp;
        }
        if (*(data)).invertx {
            x = (((((*(data)).max_x).wrapping_sub(((x) as u32)))) as i32);
        }
        if (*(data)).inverty {
            y = (((((*(data)).max_y).wrapping_sub(((y) as u32)))) as i32);
        }
        input_mt_report_slot_state(input_dev, (0 as u32), ((1 as i32)) != 0);
        input_report_abs(input_dev, (((53 as i32)) as u32), ((((((x) as u32)).wrapping_sub((*(data)).disp_minx))) as i32));
        input_report_abs(input_dev, (((54 as i32)) as u32), ((((((y) as u32)).wrapping_sub((*(data)).disp_miny))) as i32));
        input_report_abs(input_dev, (((58 as i32)) as u32), amplitude);
        input_report_abs(input_dev, (((48 as i32)) as u32), area);
    } else {
        input_mt_report_slot_inactive(input_dev);
    }
    (*(data)).update_input = ((1 as i32)) != 0;
}

// source line 930
unsafe extern "C" fn mxt_proc_t100_message(mut data: *mut mxt_data, mut message: *mut u8) {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut input_dev: *mut input_dev = (*(data)).input_dev;
    let mut id: i32 = 0 as i32;
    let mut status: u8 = 0 as u8;
    let mut r#type: u8 = (0 as u8);
    let mut x: u16 = 0 as u16;
    let mut y: u16 = 0 as u16;
    let mut distance: i32 = (0 as i32);
    let mut tool: i32 = (0 as i32);
    let mut major: u8 = (0 as u8);
    let mut pressure: u8 = (0 as u8);
    let mut orientation: u8 = (0 as u8);
    id = (((((((*(message).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_sub((((*(data)).T100_reportid_min) as i32)))).wrapping_sub((2 as i32)));
    if ((id) < ((0 as i32))) {
        return;
    }
    status = (*(message).wrapping_offset(((1 as i32)) as isize));
    x = get_unaligned_le16(((((((message).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void));
    y = get_unaligned_le16(((((((message).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void));
    if (((((status) as u64)) & ((128 as u64)))) != 0 {
        r#type = ((((((((status) as i32)) & ((112 as i32)))) >> (((4 as i32)) as u32))) as u8);
        match ((((r#type) as i32)) as i128) {
            4 => '__kf_sw_1: {
                tool = (0 as i32);
                distance = (1 as i32);
                if ((*(data)).t100_aux_vect) != 0 {
                    orientation = (*(message).wrapping_offset(((*(data)).t100_aux_vect) as isize));
                }
                break '__kf_sw_1;
            },
            1 | 5 => '__kf_sw_1: {
                tool = (0 as i32);
                distance = (0 as i32);
                if ((*(data)).t100_aux_area) != 0 {
                    major = (*(message).wrapping_offset(((*(data)).t100_aux_area) as isize));
                }
                if ((*(data)).t100_aux_ampl) != 0 {
                    pressure = (*(message).wrapping_offset(((*(data)).t100_aux_ampl) as isize));
                }
                if ((*(data)).t100_aux_vect) != 0 {
                    orientation = (*(message).wrapping_offset(((*(data)).t100_aux_vect) as isize));
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                tool = (1 as i32);
                major = (((1 as i32)) as u8);
                if ((*(data)).t100_aux_ampl) != 0 {
                    pressure = (*(message).wrapping_offset(((*(data)).t100_aux_ampl) as isize));
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {  };
                return;
            },
        }
    }
    if (((!((pressure) != 0))) && (((((r#type) as i32)) != ((4 as i32))))) {
        pressure = (((1 as i32)) as u8);
    }
    input_mt_slot(input_dev, id);
    if (((((status) as u64)) & ((128 as u64)))) != 0 {
        {  };
        if (*(data)).xy_switch {
            let mut __tmp: u16 = x;
            x = y;
            y = __tmp;
        }
        if (*(data)).invertx {
            x = (((((*(data)).max_x).wrapping_sub(((x) as u32)))) as u16);
        }
        if (*(data)).inverty {
            y = (((((*(data)).max_y).wrapping_sub(((y) as u32)))) as u16);
        }
        input_mt_report_slot_state(input_dev, ((tool) as u32), ((1 as i32)) != 0);
        input_report_abs(input_dev, (((53 as i32)) as u32), ((((((x) as u32)).wrapping_sub((*(data)).disp_minx))) as i32));
        input_report_abs(input_dev, (((54 as i32)) as u32), ((((((y) as u32)).wrapping_sub((*(data)).disp_miny))) as i32));
        input_report_abs(input_dev, (((48 as i32)) as u32), ((major) as i32));
        input_report_abs(input_dev, (((58 as i32)) as u32), ((pressure) as i32));
        input_report_abs(input_dev, (((59 as i32)) as u32), distance);
        input_report_abs(input_dev, (((52 as i32)) as u32), ((orientation) as i32));
    } else {
        {  };
        input_mt_report_slot_inactive(input_dev);
    }
    (*(data)).update_input = ((1 as i32)) != 0;
}

// source line 1048
unsafe extern "C" fn mxt_proc_message(mut data: *mut mxt_data, mut message: *mut u8) -> i32 {
    let mut report_id: u8 = (*(message).wrapping_offset(((0 as i32)) as isize));
    if ((((report_id) as i32)) == ((255 as i32))) {
        return (0 as i32);
    }
    if ((((report_id) as i32)) == ((((*(data)).T6_reportid) as i32))) {
        mxt_proc_t6_messages(data, message);
    } else {
        if (!(!((*(data)).input_dev).is_null())) {
            mxt_dump_message(data, message);
        } else {
            if ((((((report_id) as i32)) >= ((((*(data)).T9_reportid_min) as i32)))) && (((((report_id) as i32)) <= ((((*(data)).T9_reportid_max) as i32))))) {
                mxt_proc_t9_message(data, message);
            } else {
                if ((((((report_id) as i32)) >= ((((*(data)).T100_reportid_min) as i32)))) && (((((report_id) as i32)) <= ((((*(data)).T100_reportid_max) as i32))))) {
                    mxt_proc_t100_message(data, message);
                } else {
                    if ((((report_id) as i32)) == ((((*(data)).T19_reportid) as i32))) {
                        mxt_input_button(data, message);
                        (*(data)).update_input = ((1 as i32)) != 0;
                    } else {
                        mxt_dump_message(data, message);
                    }
                }
            }
        }
    }
    return (1 as i32);
}

// source line 1079
unsafe extern "C" fn mxt_read_and_process_messages(mut data: *mut mxt_data, mut count: u8) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_valid: u8 = (0 as u8);
    if ((((count) as i32)) > ((((*(data)).max_reportid) as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = __mxt_read_reg(data, (*(data)).T5_address, (((((((*(data)).T5_msg_size) as i32)).wrapping_mul(((count) as i32)))) as u16), (((*(data)).msg_buf) as *mut core::ffi::c_void));
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"Failed to read %u messages (%d)\n\0".as_ptr()) as *const u8), ((count) as i32), ret);
 };
        return ret;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((count) as i32)))) { break '__kf_loop_1; }
            ret = mxt_proc_message(data, ((*(data)).msg_buf).wrapping_offset(((((((*(data)).T5_msg_size) as i32)).wrapping_mul(i))) as isize));
            if ((ret) == ((1 as i32))) {
                { let __old = num_valid; let __nv = (__old).wrapping_add(1); num_valid = __nv; __old };
            }
        }
    }
    return ((num_valid) as i32);
}

// source line 1110
unsafe extern "C" fn mxt_process_messages_t44(mut data: *mut mxt_data) -> u32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = 0 as i32;
    let mut count: u8 = 0 as u8;
    let mut num_left: u8 = 0 as u8;
    '__lbl_end: {
        dev = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
        ret = __mxt_read_reg(data, (*(data)).T44_address, (((((((*(data)).T5_msg_size) as i32)).wrapping_add((1 as i32)))) as u16), (((*(data)).msg_buf) as *mut core::ffi::c_void));
        if (ret) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Failed to read T44 and T5 (%d)\n\0".as_ptr()) as *const u8), ret);
 };
            return (0 as u32);
        }
        count = (*((*(data)).msg_buf).wrapping_offset(((0 as i32)) as isize));
        if ((((count) as i32)) == ((0 as i32))) {
            return (0 as u32);
        }
        if ((((count) as i32)) > ((((*(data)).max_reportid) as i32))) {
            { {
}
_dev_warn(((dev) as *const device), ((b"T44 count %d exceeded max report id\n\0".as_ptr()) as *const u8), ((count) as i32));
 };
            count = (*(data)).max_reportid;
        }
        ret = mxt_proc_message(data, ((*(data)).msg_buf).wrapping_offset(((1 as i32)) as isize));
        if ((ret) < ((0 as i32))) {
            { {
}
_dev_warn(((dev) as *const device), ((b"Unexpected invalid message\n\0".as_ptr()) as *const u8));
 };
            return (0 as u32);
        }
        num_left = ((((((count) as i32)).wrapping_sub((1 as i32)))) as u8);
        if (num_left) != 0 {
            ret = mxt_read_and_process_messages(data, num_left);
            if ((ret) < ((0 as i32))) {
                break '__lbl_end;
            } else {
                if ((ret) != (((num_left) as i32))) {
                    { {
}
_dev_warn(((dev) as *const device), ((b"Unexpected invalid message\n\0".as_ptr()) as *const u8));
 };
                }
            }
        }
    } // label: end
    if (*(data)).update_input {
        mxt_input_sync(data);
        (*(data)).update_input = ((0 as i32)) != 0;
    }
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 1165
unsafe extern "C" fn mxt_process_messages_until_invalid(mut data: *mut mxt_data) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut count: i32 = 0 as i32;
    let mut read: i32 = 0 as i32;
    let mut tries: u8 = (((2 as i32)) as u8);
    count = (((*(data)).max_reportid) as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            read = mxt_read_and_process_messages(data, ((count) as u8));
            if ((read) < (count)) {
                return (0 as i32);
            }
        }
        if !(({ let __old = tries; let __nv = (__old).wrapping_sub(1); tries = __nv; __nv }) != 0) { break '__kf_loop_1; }
    }
    if (*(data)).update_input {
        mxt_input_sync(data);
        (*(data)).update_input = ((0 as i32)) != 0;
    }
    { {
}
_dev_err(((dev) as *const device), ((b"CHG pin isn't cleared\n\0".as_ptr()) as *const u8));
 };
    return ((16 as i32)).wrapping_neg();
}

// source line 1189
unsafe extern "C" fn mxt_process_messages(mut data: *mut mxt_data) -> u32 {
    let mut total_handled: i32 = 0 as i32;
    let mut num_handled: i32 = 0 as i32;
    let mut count: u8 = 0 as u8;
    '__lbl_update_count: {
        count = (*(data)).last_message_count;
        if ((((((count) as i32)) < ((1 as i32)))) || (((((count) as i32)) > ((((*(data)).max_reportid) as i32))))) {
            count = (((1 as i32)) as u8);
        }
        total_handled = mxt_read_and_process_messages(data, ((((((count) as i32)).wrapping_add((1 as i32)))) as u8));
        if ((total_handled) < ((0 as i32))) {
            return (0 as u32);
        } else {
            if ((total_handled) <= (((count) as i32))) {
                break '__lbl_update_count;
            }
        }
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                num_handled = mxt_read_and_process_messages(data, (((2 as i32)) as u8));
                if ((num_handled) < ((0 as i32))) {
                    return (0 as u32);
                }
                { let __old = total_handled; let __nv = __old.wrapping_add(num_handled); total_handled = __nv; __nv };
                if ((num_handled) < ((2 as i32))) {
                    break '__kf_loop_1;
                }
            }
            if !(((total_handled) < ((((*(data)).num_touchids) as i32)))) { break '__kf_loop_1; }
        }
    } // label: update_count
    (*(data)).last_message_count = ((total_handled) as u8);
    if (*(data)).update_input {
        mxt_input_sync(data);
        (*(data)).update_input = ((0 as i32)) != 0;
    }
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 1228
unsafe extern "C" fn mxt_interrupt(mut irq: i32, mut dev_id: *mut core::ffi::c_void) -> u32 {
    let mut data: *mut mxt_data = ((dev_id) as *mut mxt_data);
    if (*(data)).in_bootloader {
        complete((((&raw mut (*(data)).bl_completion)) as *mut completion));
        return (((1 as i32)) as u32);
    }
    if (!(!((*(data)).object_table).is_null())) {
        return (((1 as i32)) as u32);
    }
    if ((*(data)).T44_address) != 0 {
        return mxt_process_messages_t44(data);
    } else {
        return mxt_process_messages(data);
    }
    0 as u32
}

// source line 1248
unsafe extern "C" fn mxt_t6_command(mut data: *mut mxt_data, mut cmd_offset: u16, mut value: u8, mut wait: bool) -> i32 {
    let mut reg: u16 = 0 as u16;
    let mut command_register: u8 = 0 as u8;
    let mut timeout_counter: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    reg = (((((((*(data)).T6_address) as i32)).wrapping_add(((cmd_offset) as i32)))) as u16);
    ret = mxt_write_reg((*(data)).client, reg, value);
    if (ret) != 0 {
        return ret;
    }
    if (!(wait)) {
        return (0 as i32);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            msleep((((20 as i32)) as u32));
            ret = __mxt_read_reg(data, reg, (((1 as i32)) as u16), (((*(data)).read_buf) as *mut core::ffi::c_void));
            if (ret) != 0 {
                return ret;
            }
            command_register = (*((*(data)).read_buf));
        }
        if !(((((((command_register) as i32)) != ((0 as i32)))) && ((({ let __old = timeout_counter; let __nv = (__old).wrapping_add(1); timeout_counter = __nv; __old }) <= ((100 as i32)))))) { break '__kf_loop_1; }
    }
    if ((timeout_counter) > ((100 as i32))) {
        { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"Command failed!\n\0".as_ptr()) as *const u8));
 };
        return ((5 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1281
unsafe extern "C" fn mxt_acquire_irq(mut data: *mut mxt_data) -> i32 {
    let mut error: i32 = 0 as i32;
    enable_irq((*(data)).irq);
    if (*(data)).use_retrigen_workaround {
        error = mxt_process_messages_until_invalid(data);
        if (error) != 0 {
            return error;
        }
    }
    return (0 as i32);
}

// source line 1296
unsafe extern "C" fn mxt_soft_reset(mut data: *mut mxt_data) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut ret: i32 = (0 as i32);
    {  };
    disable_irq((*(data)).irq);
    reinit_completion((((&raw mut (*(data)).reset_completion)) as *mut completion));
    ret = mxt_t6_command(data, (0 as u16), (((1 as i32)) as u8), ((0 as i32)) != 0);
    if (ret) != 0 {
        return ret;
    }
    msleep((((100 as i32)) as u32));
    mxt_acquire_irq(data);
    ret = mxt_wait_for_completion(data, (((&raw mut (*(data)).reset_completion)) as *mut completion), (((3000 as i32)) as u32));
    if (ret) != 0 {
        return ret;
    }
    return (0 as i32);
}

// source line 1324
unsafe extern "C" fn mxt_update_crc(mut data: *mut mxt_data, mut cmd: u8, mut value: u8) {
    (*(data)).config_crc = (0 as u32);
    reinit_completion((((&raw mut (*(data)).crc_completion)) as *mut completion));
    mxt_t6_command(data, ((cmd) as u16), value, ((1 as i32)) != 0);
    mxt_wait_for_completion(data, (((&raw mut (*(data)).crc_completion)) as *mut completion), (((1000 as i32)) as u32));
}

// source line 1342
unsafe extern "C" fn mxt_calc_crc24(mut crc: *mut u32, mut firstbyte: u8, mut secondbyte: u8) {
    static crcpoly: u32 = (((8388635 as i32)) as u32);
    let mut result: u32 = 0 as u32;
    let mut data_word: u32 = ((((((((secondbyte) as i32)) << (((8 as i32)) as u32))) | (((firstbyte) as i32)))) as u32);
    result = (((((*(crc))) << (((1 as i32)) as u32))) ^ (data_word));
    if (((result) & ((((16777216 as i32)) as u32)))) != 0 {
        { let __old = result; let __nv = (__old ^ (crcpoly)); result = __nv; __nv };
    }
    (*(crc)) = result;
}

// source line 1357
unsafe extern "C" fn mxt_calculate_crc(mut base: *mut u8, mut start_off: i64, mut end_off: i64) -> u32 {
    let mut crc: u32 = (0 as u32);
    let mut ptr: *mut u8 = (base).wrapping_offset((start_off) as isize);
    let mut last_val: *mut u8 = ((base).wrapping_offset((end_off) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg());
    if ((end_off) < (start_off)) {
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    '__kf_loop_1: while ((ptr) < (last_val)) {
        mxt_calc_crc24((((&raw mut (crc))) as *mut u32), (*(ptr)), (*((ptr).wrapping_offset(((1 as i32)) as isize))));
        { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv };
    }
    if ((ptr) == (last_val)) {
        mxt_calc_crc24((((&raw mut (crc))) as *mut u32), (*(ptr)), (0 as u8));
    }
    { let __old = crc; let __nv = (__old & ((((16777215 as i32)) as u32))); crc = __nv; __nv };
    return crc;
}

// source line 1381
unsafe extern "C" fn mxt_check_retrigen(mut data: *mut mxt_data) -> i32 {
    let mut client: *mut i2c_client = (*(data)).client;
    let mut error: i32 = 0 as i32;
    let mut val: i32 = (0 as i32);
    let mut irqd: *mut irq_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_data);
    (*(data)).use_retrigen_workaround = ((0 as i32)) != 0;
    irqd = irq_get_irq_data((*(data)).irq);
    if (!(!(irqd).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if irqd_is_level_type(irqd) {
        return (0 as i32);
    }
    if ((*(data)).T18_address) != 0 {
        error = __mxt_read_reg(data, (((((*(data)).T18_address) as i32)) as u16), (((1 as i32)) as u16), (((((&raw mut (val))) as *mut i32)) as *mut core::ffi::c_void));
        if (error) != 0 {
            return error;
        }
        if (((((val) as u64)) & ((64 as u64)))) != 0 {
            return (0 as i32);
        }
    }
    { {
}
_dev_warn((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Enabling RETRIGEN workaround\n\0".as_ptr()) as *const u8));
 };
    (*(data)).use_retrigen_workaround = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 1413
unsafe extern "C" fn mxt_prepare_cfg_mem(mut data: *mut mxt_data, mut cfg: *mut mxt_cfg) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut object: *mut mxt_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_object);
    let mut r#type: u32 = 0 as u32;
    let mut instance: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut byte_offset: u32 = 0 as u32;
    let mut offset: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut reg: u16 = 0 as u16;
    let mut val: u8 = 0 as u8;
    '__kf_loop_1: while (((((*(cfg)).raw_pos) as u64)) < ((*(cfg)).raw_size)) {
        ret = sscanf(((((*(cfg)).raw).wrapping_offset(((*(cfg)).raw_pos) as isize)) as *const u8), ((b"%x %x %x%n\0".as_ptr()) as *const u8), (((&raw mut (r#type))) as *mut u32), (((&raw mut (instance))) as *mut u32), (((&raw mut (size))) as *mut u32), (((&raw mut (offset))) as *mut i32));
        if ((ret) == ((0 as i32))) {
            break '__kf_loop_1;
        } else {
            if ((ret) != ((3 as i32))) {
                { {
}
_dev_err(((dev) as *const device), ((b"Bad format: failed to parse object\n\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
        if (((((((*(cfg)).raw_pos).wrapping_add(((offset) as i64)))) as u64)) >= ((*(cfg)).raw_size)) {
            return ((22 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut (*(cfg)).raw_pos)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((offset) as i64)); *__lp = __nv; __nv };
        object = mxt_get_object(data, ((r#type) as u8));
        if (!(!(object).is_null())) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (size))) { break '__kf_loop_2; }
                    ret = sscanf(((((*(cfg)).raw).wrapping_offset(((*(cfg)).raw_pos) as isize)) as *const u8), ((b"%hhx%n\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u8), (((&raw mut (offset))) as *mut i32));
                    if ((((ret) != ((1 as i32)))) || ((((((((*(cfg)).raw_pos).wrapping_add(((offset) as i64)))) as u64)) >= ((*(cfg)).raw_size)))) {
                        { {
}
_dev_err(((dev) as *const device), ((b"Bad format in T%d at %d\n\0".as_ptr()) as *const u8), r#type, i);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    { let __lp = ((&raw mut (*(cfg)).raw_pos)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((offset) as i64)); *__lp = __nv; __nv };
                }
            }
            continue '__kf_loop_1;
        }
        if ((((size) as u64)) > (mxt_obj_size(((object) as *const mxt_object)))) {
            { {
}
_dev_warn(((dev) as *const device), ((b"Discarding %zu byte(s) in T%u\n\0".as_ptr()) as *const u8), ((((size) as u64)).wrapping_sub(mxt_obj_size(((object) as *const mxt_object)))), r#type);
 };
        } else {
            if ((mxt_obj_size(((object) as *const mxt_object))) > (((size) as u64))) {
                { {
}
_dev_warn(((dev) as *const device), ((b"Zeroing %zu byte(s) in T%d\n\0".as_ptr()) as *const u8), ((mxt_obj_size(((object) as *const mxt_object))).wrapping_sub(((size) as u64))), r#type);
 };
            }
        }
        if ((((instance) as u64)) >= (mxt_obj_instances(((object) as *const mxt_object)))) {
            { {
}
_dev_err(((dev) as *const device), ((b"Object instances exceeded!\n\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        reg = ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as u64)).wrapping_add(((mxt_obj_size(((object) as *const mxt_object))).wrapping_mul(((instance) as u64)))))) as u16);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (size))) { break '__kf_loop_3; }
                ret = sscanf(((((*(cfg)).raw).wrapping_offset(((*(cfg)).raw_pos) as isize)) as *const u8), ((b"%hhx%n\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u8), (((&raw mut (offset))) as *mut i32));
                if ((((ret) != ((1 as i32)))) || ((((((((*(cfg)).raw_pos).wrapping_add(((offset) as i64)))) as u64)) >= ((*(cfg)).raw_size)))) {
                    { {
}
_dev_err(((dev) as *const device), ((b"Bad format in T%d at %d\n\0".as_ptr()) as *const u8), r#type, i);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                { let __lp = ((&raw mut (*(cfg)).raw_pos)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((offset) as i64)); *__lp = __nv; __nv };
                if ((((i) as u64)) > (mxt_obj_size(((object) as *const mxt_object)))) {
                    continue '__kf_loop_3;
                }
                byte_offset = ((((((((reg) as i32)).wrapping_add(i))).wrapping_sub((*(cfg)).start_ofs))) as u32);
                if ((((byte_offset) >= ((0 as u32)))) && (((((byte_offset) as u64)) < ((*(cfg)).mem_size)))) {
                    (*(((*(cfg)).mem).wrapping_offset((byte_offset) as isize))) = val;
                } else {
                    { {
}
_dev_err(((dev) as *const device), ((b"Bad object: reg:%d, T%d, ofs=%d\n\0".as_ptr()) as *const u8), ((reg) as i32), ((core::ptr::read_unaligned(((&raw mut (*(object)).r#type)) as *const u8)) as i32), byte_offset);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1518
unsafe extern "C" fn mxt_upload_cfg_mem(mut data: *mut mxt_data, mut cfg: *mut mxt_cfg) -> i32 {
    let mut byte_offset: u32 = (0 as u32);
    let mut error: i32 = 0 as i32;
    '__kf_loop_1: while ((((byte_offset) as u64)) < ((*(cfg)).mem_size)) {
        let mut size: u32 = (((((*(cfg)).mem_size).wrapping_sub(((byte_offset) as u64)))) as u32);
        if ((size) > ((((256 as i32)) as u32))) {
            size = (((256 as i32)) as u32);
        }
        error = __mxt_write_reg((*(data)).client, (((((((*(cfg)).start_ofs) as u32)).wrapping_add(byte_offset))) as u16), ((size) as u16), ((((*(cfg)).mem).wrapping_offset((byte_offset) as isize)) as *const core::ffi::c_void));
        if (error) != 0 {
            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"Config write error, ret=%d\n\0".as_ptr()) as *const u8), error);
 };
            return error;
        }
        { let __old = byte_offset; let __nv = __old.wrapping_add(size); byte_offset = __nv; __nv };
    }
    return (0 as i32);
}

// source line 1566
unsafe extern "C" fn mxt_update_cfg(mut data: *mut mxt_data, mut fw: *const firmware) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut cfg: mxt_cfg = core::mem::zeroed::<mxt_cfg>();
    let mut ret: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut info_crc: u32 = 0 as u32;
    let mut config_crc: u32 = 0 as u32;
    let mut calculated_crc: u32 = 0 as u32;
    let mut crc_start: u16 = 0 as u16;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_release_raw: {
        '__lbl_release_mem: {
            dev = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
            crc_start = (0 as u16);
            (cfg).raw = kmemdup_nul((*(fw)).data, (*(fw)).size, (3264 as u32));
            if (!(!((cfg).raw).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (cfg).raw_size = (*(fw)).size;
            mxt_update_crc(data, (((3 as i32)) as u8), (((1 as i32)) as u8));
            if (memcmp((((cfg).raw) as *const core::ffi::c_void), ((b"OBP_RAW V1\0".as_ptr()) as *const core::ffi::c_void), strlen(((b"OBP_RAW V1\0".as_ptr()) as *const u8)))) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"Unrecognised config file\n\0".as_ptr()) as *const u8));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_release_raw;
            }
            (cfg).raw_pos = ((strlen(((b"OBP_RAW V1\0".as_ptr()) as *const u8))) as i64);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((7u64)))) { break '__kf_loop_1; }
                    ret = sscanf(((((cfg).raw).wrapping_offset(((cfg).raw_pos) as isize)) as *const u8), ((b"%hhx%n\0".as_ptr()) as *const u8), ((((((&raw mut (cfg).info)) as *mut mxt_info)) as *mut u8)).wrapping_offset((i) as isize), (((&raw mut (offset))) as *mut i32));
                    if ((((ret) != ((1 as i32)))) || ((((((((cfg).raw_pos).wrapping_add(((offset) as i64)))) as u64)) >= ((cfg).raw_size)))) {
                        { {
}
_dev_err(((dev) as *const device), ((b"Bad format\n\0".as_ptr()) as *const u8));
 };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_release_raw;
                    }
                    { let __lp = ((&raw mut (cfg).raw_pos)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((offset) as i64)); *__lp = __nv; __nv };
                }
            }
            if ((((((cfg).info).family_id) as i32)) != ((((*((*(data)).info)).family_id) as i32))) {
                { {
}
_dev_err(((dev) as *const device), ((b"Family ID mismatch!\n\0".as_ptr()) as *const u8));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_release_raw;
            }
            if ((((((cfg).info).variant_id) as i32)) != ((((*((*(data)).info)).variant_id) as i32))) {
                { {
}
_dev_err(((dev) as *const device), ((b"Variant ID mismatch!\n\0".as_ptr()) as *const u8));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_release_raw;
            }
            ret = sscanf(((((cfg).raw).wrapping_offset(((cfg).raw_pos) as isize)) as *const u8), ((b"%x%n\0".as_ptr()) as *const u8), (((&raw mut (info_crc))) as *mut u32), (((&raw mut (offset))) as *mut i32));
            if ((((ret) != ((1 as i32)))) || ((((((((cfg).raw_pos).wrapping_add(((offset) as i64)))) as u64)) >= ((cfg).raw_size)))) {
                { {
}
_dev_err(((dev) as *const device), ((b"Bad format: failed to parse Info CRC\n\0".as_ptr()) as *const u8));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_release_raw;
            }
            { let __lp = ((&raw mut (cfg).raw_pos)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((offset) as i64)); *__lp = __nv; __nv };
            ret = sscanf(((((cfg).raw).wrapping_offset(((cfg).raw_pos) as isize)) as *const u8), ((b"%x%n\0".as_ptr()) as *const u8), (((&raw mut (config_crc))) as *mut u32), (((&raw mut (offset))) as *mut i32));
            if ((((ret) != ((1 as i32)))) || ((((((((cfg).raw_pos).wrapping_add(((offset) as i64)))) as u64)) >= ((cfg).raw_size)))) {
                { {
}
_dev_err(((dev) as *const device), ((b"Bad format: failed to parse Config CRC\n\0".as_ptr()) as *const u8));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_release_raw;
            }
            { let __lp = ((&raw mut (cfg).raw_pos)) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((offset) as i64)); *__lp = __nv; __nv };
            if ((info_crc) == ((*(data)).info_crc)) {
                if ((((config_crc) == ((0 as u32)))) || ((((*(data)).config_crc) == ((0 as u32))))) {
                    { {
}
_dev_info(((dev) as *const device), ((b"CRC zero, attempting to apply config\n\0".as_ptr()) as *const u8));
 };
                } else {
                    if ((config_crc) == ((*(data)).config_crc)) {
                        {  };
                        ret = (0 as i32);
                        break '__lbl_release_raw;
                    } else {
                        { {
}
_dev_info(((dev) as *const device), ((b"Config CRC 0x%06X: does not match file 0x%06X\n\0".as_ptr()) as *const u8), (*(data)).config_crc, config_crc);
 };
                    }
                }
            } else {
                { {
}
_dev_warn(((dev) as *const device), ((b"Warning: Info CRC error - device=0x%06X file=0x%06X\n\0".as_ptr()) as *const u8), (*(data)).info_crc, info_crc);
 };
            }
            (cfg).start_ofs = (((((((((7 as i32)) as u64)).wrapping_add((((((*((*(data)).info)).object_num) as u64)).wrapping_mul((6u64)))))).wrapping_add((((3 as i32)) as u64)))) as i32);
            (cfg).mem_size = (((((((*(data)).mem_size) as i32)).wrapping_sub((cfg).start_ofs))) as u64);
            (cfg).mem = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((cfg).mem_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((cfg).mem_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!((cfg).mem).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_release_raw;
            }
            ret = mxt_prepare_cfg_mem(data, (((&raw mut (cfg))) as *mut mxt_cfg));
            if (ret) != 0 {
                break '__lbl_release_mem;
            }
            if ((*(data)).T71_address) != 0 {
                crc_start = (*(data)).T71_address;
            } else {
                if ((*(data)).T7_address) != 0 {
                    crc_start = (*(data)).T7_address;
                } else {
                    { {
}
_dev_warn(((dev) as *const device), ((b"Could not find CRC start\n\0".as_ptr()) as *const u8));
 };
                }
            }
            if ((((crc_start) as i32)) > ((cfg).start_ofs)) {
                calculated_crc = mxt_calculate_crc((cfg).mem, ((((((crc_start) as i32)).wrapping_sub((cfg).start_ofs))) as i64), (((cfg).mem_size) as i64));
                if ((((config_crc) > ((0 as u32)))) && (((config_crc) != (calculated_crc)))) {
                    { {
}
_dev_warn(((dev) as *const device), ((b"Config CRC in file inconsistent, calculated=%06X, file=%06X\n\0".as_ptr()) as *const u8), calculated_crc, config_crc);
 };
                }
            }
            ret = mxt_upload_cfg_mem(data, (((&raw mut (cfg))) as *mut mxt_cfg));
            if (ret) != 0 {
                break '__lbl_release_mem;
            }
            mxt_update_crc(data, (((1 as i32)) as u8), (((85 as i32)) as u8));
            ret = mxt_check_retrigen(data);
            if (ret) != 0 {
                break '__lbl_release_mem;
            }
            ret = mxt_soft_reset(data);
            if (ret) != 0 {
                break '__lbl_release_mem;
            }
            { {
}
_dev_info(((dev) as *const device), ((b"Config successfully updated\n\0".as_ptr()) as *const u8));
 };
            mxt_init_t7_power_cfg(data);
        } // label: release_mem
        kfree((((cfg).mem) as *const core::ffi::c_void));
    } // label: release_raw
    kfree((((cfg).raw) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1719
unsafe extern "C" fn mxt_free_input_device(mut data: *mut mxt_data) {
    if !((*(data)).input_dev).is_null() {
        input_unregister_device((*(data)).input_dev);
        (*(data)).input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    }
}

// source line 1727
unsafe extern "C" fn mxt_free_object_table(mut data: *mut mxt_data) {
    (*(data)).object_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_object);
    (*(data)).info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_info);
    kfree((((*(data)).raw_info_block) as *const core::ffi::c_void));
    (*(data)).raw_info_block = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    kfree((((*(data)).msg_buf) as *const core::ffi::c_void));
    (*(data)).msg_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(data)).T5_address = (0 as u16);
    (*(data)).T5_msg_size = (0 as u8);
    (*(data)).T6_reportid = (0 as u8);
    (*(data)).T7_address = (0 as u16);
    (*(data)).T71_address = (0 as u16);
    (*(data)).T9_reportid_min = (0 as u8);
    (*(data)).T9_reportid_max = (0 as u8);
    (*(data)).T18_address = (0 as u16);
    (*(data)).T19_reportid = (0 as u8);
    (*(data)).T44_address = (0 as u16);
    (*(data)).T100_reportid_min = (0 as u8);
    (*(data)).T100_reportid_max = (0 as u8);
    (*(data)).max_reportid = (0 as u8);
}

// source line 1754
unsafe extern "C" fn mxt_parse_object_table(mut data: *mut mxt_data, mut object_table: *mut mxt_object) -> i32 {
    let mut client: *mut i2c_client = (*(data)).client;
    let mut i: i32 = 0 as i32;
    let mut reportid: u8 = 0 as u8;
    let mut end_address: u16 = 0 as u16;
    reportid = (((1 as i32)) as u8);
    (*(data)).mem_size = (0 as u16);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*((*(data)).info)).object_num) as i32)))) { break '__kf_loop_1; }
            let mut object: *mut mxt_object = (object_table).wrapping_offset((i) as isize);
            let mut min_id: u8 = 0 as u8;
            let mut max_id: u8 = 0 as u8;
            {
                (((&raw mut (*(object)).start_address)) as *mut u16);
            }
            if (core::ptr::read_unaligned(((&raw mut (*(object)).num_report_ids)) as *const u8)) != 0 {
                min_id = reportid;
                { let __old = reportid; let __nv = __old.wrapping_add(((((((core::ptr::read_unaligned(((&raw mut (*(object)).num_report_ids)) as *const u8)) as u64)).wrapping_mul(mxt_obj_instances(((object) as *const mxt_object))))) as u8)); reportid = __nv; __nv };
                max_id = ((((((reportid) as i32)).wrapping_sub((1 as i32)))) as u8);
            } else {
                min_id = (0 as u8);
                max_id = (0 as u8);
            }
            {  };
            match ((((core::ptr::read_unaligned(((&raw mut (*(object)).r#type)) as *const u8)) as i32)) as i128) {
                5 => '__kf_sw_2: {
                    if (((((((*((*(data)).info)).family_id) as i32)) == ((128 as i32)))) && ((((((*((*(data)).info)).version) as i32)) < ((32 as i32))))) {
                        (*(data)).T5_msg_size = ((mxt_obj_size(((object) as *const mxt_object))) as u8);
                    } else {
                        (*(data)).T5_msg_size = ((((mxt_obj_size(((object) as *const mxt_object))).wrapping_sub((((1 as i32)) as u64)))) as u8);
                    }
                    (*(data)).T5_address = core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16);
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    (*(data)).T6_reportid = min_id;
                    (*(data)).T6_address = core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16);
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    (*(data)).T7_address = core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16);
                    break '__kf_sw_2;
                },
                71 => '__kf_sw_2: {
                    (*(data)).T71_address = core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16);
                    break '__kf_sw_2;
                },
                9 => '__kf_sw_2: {
                    (*(data)).multitouch = (((9 as i32)) as u8);
                    (*(data)).T9_reportid_min = min_id;
                    (*(data)).T9_reportid_max = ((((((((min_id) as i32)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(object)).num_report_ids)) as *const u8)) as i32)))).wrapping_sub((1 as i32)))) as u8);
                    (*(data)).num_touchids = core::ptr::read_unaligned(((&raw mut (*(object)).num_report_ids)) as *const u8);
                    break '__kf_sw_2;
                },
                18 => '__kf_sw_2: {
                    (*(data)).T18_address = core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16);
                    break '__kf_sw_2;
                },
                44 => '__kf_sw_2: {
                    (*(data)).T44_address = core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16);
                    break '__kf_sw_2;
                },
                19 => '__kf_sw_2: {
                    (*(data)).T19_reportid = min_id;
                    break '__kf_sw_2;
                },
                100 => '__kf_sw_2: {
                    (*(data)).multitouch = (((100 as i32)) as u8);
                    (*(data)).T100_reportid_min = min_id;
                    (*(data)).T100_reportid_max = max_id;
                    (*(data)).num_touchids = ((((((core::ptr::read_unaligned(((&raw mut (*(object)).num_report_ids)) as *const u8)) as i32)).wrapping_sub((2 as i32)))) as u8);
                    break '__kf_sw_2;
                },
                _ => {}
            }
            end_address = ((((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as u64)).wrapping_add(((mxt_obj_size(((object) as *const mxt_object))).wrapping_mul(mxt_obj_instances(((object) as *const mxt_object))))))).wrapping_sub((((1 as i32)) as u64)))) as u16);
            if ((((end_address) as i32)) >= ((((*(data)).mem_size) as i32))) {
                (*(data)).mem_size = ((((((end_address) as i32)).wrapping_add((1 as i32)))) as u16);
            }
        }
    }
    (*(data)).max_reportid = reportid;
    if ((((((*(data)).T44_address) as i32)) != 0) && ((((((*(data)).T5_address) as i32)) != ((((((*(data)).T44_address) as i32)).wrapping_add((1 as i32))))))) {
        { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Invalid T44 position\n\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(data)).msg_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((*(data)).max_reportid) as u64), (((*(data)).T5_msg_size) as u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((*(data)).max_reportid) as u64), (((*(data)).T5_msg_size) as u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!((*(data)).msg_buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1863
unsafe extern "C" fn mxt_read_info_block(mut data: *mut mxt_data) -> i32 {
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut error: i32 = 0 as i32;
    let mut size: u64 = 0 as u64;
    let mut id_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut num_objects: u8 = 0 as u8;
    let mut calculated_crc: u32 = 0 as u32;
    let mut crc_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_free_mem: {
        client = (*(data)).client;
        if !((*(data)).raw_info_block).is_null() {
            mxt_free_object_table(data);
        }
        size = (7u64);
        id_buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
        if (!(!(id_buf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        error = __mxt_read_reg(data, (0 as u16), ((size) as u16), id_buf);
        if (error) != 0 {
            break '__lbl_err_free_mem;
        }
        num_objects = (*(((id_buf) as *mut mxt_info))).object_num;
        { let __old = size; let __nv = __old.wrapping_add(((((((num_objects) as u64)).wrapping_mul((6u64)))).wrapping_add((((3 as i32)) as u64)))); size = __nv; __nv };
        buf = { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = krealloc_node_align_noprof(((id_buf) as *const core::ffi::c_void), size, (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = krealloc_node_align_noprof(((id_buf) as *const core::ffi::c_void), size, (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } };
        if (!(!(buf).is_null())) {
            error = ((12 as i32)).wrapping_neg();
            break '__lbl_err_free_mem;
        }
        id_buf = buf;
        error = __mxt_read_reg(data, (((7 as i32)) as u16), ((((size).wrapping_sub((((7 as i32)) as u64)))) as u16), (((id_buf) as *mut u8).wrapping_offset(((7 as i32)) as isize) as *mut core::ffi::c_void));
        if (error) != 0 {
            break '__lbl_err_free_mem;
        }
        crc_ptr = ((((((((id_buf) as *mut u8).wrapping_offset((size) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((3 as i32)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut u8);
        (*(data)).info_crc = (((((((((*(crc_ptr).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*(crc_ptr).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(crc_ptr).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) as u32);
        calculated_crc = mxt_calculate_crc(((id_buf) as *mut u8), (0 as i64), ((((size).wrapping_sub((((3 as i32)) as u64)))) as i64));
        if (((((*(data)).info_crc) == ((0 as u32)))) || ((((*(data)).info_crc) != (calculated_crc)))) {
            { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Info Block CRC error calculated=0x%06X read=0x%06X\n\0".as_ptr()) as *const u8), calculated_crc, (*(data)).info_crc);
 };
            error = ((5 as i32)).wrapping_neg();
            break '__lbl_err_free_mem;
        }
        (*(data)).raw_info_block = id_buf;
        (*(data)).info = ((id_buf) as *mut mxt_info);
        { {
}
_dev_info((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Family: %u Variant: %u Firmware V%u.%u.%02X Objects: %u\n\0".as_ptr()) as *const u8), (((*((*(data)).info)).family_id) as i32), (((*((*(data)).info)).variant_id) as i32), (((((*((*(data)).info)).version) as i32)) >> (((4 as i32)) as u32)), (((((*((*(data)).info)).version) as i32)) & ((15 as i32))), (((*((*(data)).info)).build) as i32), (((*((*(data)).info)).object_num) as i32));
 };
        error = mxt_parse_object_table(data, (((((id_buf) as *mut u8).wrapping_offset(((7 as i32)) as isize) as *mut core::ffi::c_void)) as *mut mxt_object));
        if (error) != 0 {
            { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Error %d parsing object table\n\0".as_ptr()) as *const u8), error);
 };
            mxt_free_object_table(data);
            break '__lbl_err_free_mem;
        }
        (*(data)).object_table = (((((id_buf) as *mut u8).wrapping_offset(((7 as i32)) as isize) as *mut core::ffi::c_void)) as *mut mxt_object);
        return (0 as i32);
    } // label: err_free_mem
    kfree(((id_buf) as *const core::ffi::c_void));
    return error;
    0 as i32
}

// source line 1951
unsafe extern "C" fn mxt_pinctrl_init(mut data: *mut mxt_data) -> i32 {
    let mut error: i32 = 0 as i32;
    (*(data)).ts_pinctrl = devm_pinctrl_get((((&raw mut (*((*(data)).client)).dev)) as *mut device));
    if IS_ERR_OR_NULL((((*(data)).ts_pinctrl) as *const core::ffi::c_void)) {
        {  };
        error = ((__kforge_ptr_err((((*(data)).ts_pinctrl) as *const core::ffi::c_void))) as i32);
        (*(data)).ts_pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
        return error;
    }
    (*(data)).gpio_state_active = pinctrl_lookup_state((*(data)).ts_pinctrl, ((b"pmx_ts_active\0".as_ptr()) as *const u8));
    if IS_ERR_OR_NULL((((*(data)).gpio_state_active) as *const core::ffi::c_void)) {
        {  };
        error = ((__kforge_ptr_err((((*(data)).gpio_state_active) as *const core::ffi::c_void))) as i32);
        (*(data)).ts_pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
        return error;
    }
    (*(data)).gpio_state_suspend = pinctrl_lookup_state((*(data)).ts_pinctrl, ((b"pmx_ts_suspend\0".as_ptr()) as *const u8));
    if IS_ERR_OR_NULL((((*(data)).gpio_state_suspend) as *const core::ffi::c_void)) {
        {  };
        error = ((__kforge_ptr_err((((*(data)).gpio_state_suspend) as *const core::ffi::c_void))) as i32);
        (*(data)).ts_pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
        return error;
    }
    return (0 as i32);
}

// source line 1988
unsafe extern "C" fn mxt_pinctrl_select(mut data: *mut mxt_data, mut on: bool) -> i32 {
    let mut pins_state: *mut pinctrl_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
    let mut error: i32 = 0 as i32;
    pins_state = (if (((on) as i32)) != 0 { (*(data)).gpio_state_active } else { (*(data)).gpio_state_suspend });
    if (!(IS_ERR_OR_NULL(((pins_state) as *const core::ffi::c_void)))) {
        error = pinctrl_select_state((*(data)).ts_pinctrl, pins_state);
        if (error) != 0 {
            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"can not set %s pins\n\0".as_ptr()) as *const u8), (if (((on) as i32)) != 0 { ((b"pmx_ts_active\0".as_ptr()) as *mut u8) } else { ((b"pmx_ts_suspend\0".as_ptr()) as *mut u8) }));
 };
            return error;
        }
    } else {
        { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"not a valid '%s' pinstate\n\0".as_ptr()) as *const u8), (if (((on) as i32)) != 0 { ((b"pmx_ts_active\0".as_ptr()) as *mut u8) } else { ((b"pmx_ts_suspend\0".as_ptr()) as *mut u8) }));
 };
    }
    return (0 as i32);
}

// source line 2012
unsafe extern "C" fn mxt_gpio_enable(mut data: *mut mxt_data, mut enable: bool) -> i32 {
    let mut error: i32 = 0 as i32;
    if !((*(data)).ts_pinctrl).is_null() {
        error = mxt_pinctrl_select(data, enable);
        if ((error) < ((0 as i32))) {
            return error;
        }
    }
    if enable {
        error = gpiod_direction_input((*(data)).irq_gpio);
        if (error) != 0 {
            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"unable to set dir for %d gpio(%d)\n\0".as_ptr()) as *const u8), desc_to_gpio((((*(data)).irq_gpio) as *const gpio_desc)), error);
 };
        }
        if !((*(data)).reset_gpio).is_null() {
            gpiod_set_value((*(data)).reset_gpio, (1 as i32));
        }
    } else {
        if !((*(data)).reset_gpio).is_null() {
            gpiod_set_value((*(data)).reset_gpio, (0 as i32));
        }
    }
    return (0 as i32);
}

// source line 2038
unsafe extern "C" fn mxt_regulator_enable(mut data: *mut mxt_data) -> i32 {
    let mut error: i32 = 0 as i32;
    '__lbl_err_dis_configure: {
        '__lbl_err_dis_avdd: {
            '__lbl_err_dis_vdd: {
                if (!((*(data)).use_regulator)) {
                    return (0 as i32);
                }
                gpiod_set_value((*(data)).reset_gpio, (0 as i32));
                error = mxt_regulator_configure(data, ((1 as i32)) != 0);
                if (error) != 0 {
                    { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"Failed to configure regulators on\n\0".as_ptr()) as *const u8));
 };
                    return error;
                }
                error = regulator_enable((*(data)).reg_avdd);
                if (error) != 0 {
                    { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"avdd enable failed, error=%d\n\0".as_ptr()) as *const u8), error);
 };
                    break '__lbl_err_dis_configure;
                }
                usleep_range((((10000 as i32)) as u64), (((15000 as i32)) as u64));
                error = regulator_enable((*(data)).reg_vdd);
                if (error) != 0 {
                    { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"vdd enable failed, error=%d\n\0".as_ptr()) as *const u8), error);
 };
                    break '__lbl_err_dis_avdd;
                }
                if (!(__kforge_is_err((((*(data)).reg_xvdd) as *const core::ffi::c_void)))) {
                    usleep_range((((10000 as i32)) as u64), (((15000 as i32)) as u64));
                    error = regulator_enable((*(data)).reg_xvdd);
                    if (error) != 0 {
                        { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"xvdd enable failed, error=%d\n\0".as_ptr()) as *const u8), error);
 };
                        break '__lbl_err_dis_vdd;
                    }
                }
                msleep((((150 as i32)) as u32));
                reinit_completion((((&raw mut (*(data)).bl_completion)) as *mut completion));
                gpiod_set_value((*(data)).reset_gpio, (1 as i32));
                mxt_wait_for_completion(data, (((&raw mut (*(data)).bl_completion)) as *mut completion), (((150 as i32)) as u32));
                return (0 as i32);
            } // label: err_dis_vdd
            regulator_disable((*(data)).reg_vdd);
        } // label: err_dis_avdd
        regulator_disable((*(data)).reg_avdd);
    } // label: err_dis_configure
    mxt_regulator_configure(data, ((0 as i32)) != 0);
    return error;
    0 as i32
}

// source line 2094
unsafe extern "C" fn mxt_regulator_disable(mut data: *mut mxt_data) {
    let mut error: i32 = 0 as i32;
    regulator_disable((*(data)).reg_vdd);
    regulator_disable((*(data)).reg_avdd);
    if (!(__kforge_is_err((((*(data)).reg_xvdd) as *const core::ffi::c_void)))) {
        regulator_disable((*(data)).reg_xvdd);
    }
    error = mxt_regulator_configure(data, ((0 as i32)) != 0);
    if (error) != 0 {
        { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"Failed to configure regulators off\n\0".as_ptr()) as *const u8));
 };
    }
}

// source line 2109
unsafe extern "C" fn mxt_regulator_parse(mut data: *mut mxt_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut error: i32 = 0 as i32;
    '__lbl_fail_put_vdd: {
        dev = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
        np = (*(dev)).of_node;
        error = (0 as i32);
        if (!(!((*(data)).reset_gpio).is_null())) {
            { {
}
_dev_warn(((dev) as *const device), ((b"Must have reset GPIO to use regulator support\n\0".as_ptr()) as *const u8));
 };
            return (0 as i32);
        }
        (*(data)).reg_vdd = regulator_get(dev, ((b"vdd\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(data)).reg_vdd) as *const core::ffi::c_void)) {
            error = ((__kforge_ptr_err((((*(data)).reg_vdd) as *const core::ffi::c_void))) as i32);
            { {
}
_dev_err(((dev) as *const device), ((b"Error %d getting vdd regulator\n\0".as_ptr()) as *const u8), error);
 };
            return error;
        }
        (*(data)).reg_avdd = regulator_get(dev, ((b"avdd\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(data)).reg_avdd) as *const core::ffi::c_void)) {
            error = ((__kforge_ptr_err((((*(data)).reg_avdd) as *const core::ffi::c_void))) as i32);
            { {
}
_dev_err(((dev) as *const device), ((b"Error %d getting avdd regulator\n\0".as_ptr()) as *const u8), error);
 };
            break '__lbl_fail_put_vdd;
        }
        (*(data)).reg_xvdd = regulator_get(dev, ((b"xvdd\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(data)).reg_xvdd) as *const core::ffi::c_void)) {
            error = ((__kforge_ptr_err((((*(data)).reg_xvdd) as *const core::ffi::c_void))) as i32);
            prop = of_find_property(((np) as *const device_node), ((b"xvdd-supply\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
            if ((!(prop).is_null()) && (((error) == (((517 as i32)).wrapping_neg())))) {
                return ((517 as i32)).wrapping_neg();
            }
            {  };
        }
        (*(data)).use_regulator = ((1 as i32)) != 0;
        { {
}
_dev_err(((dev) as *const device), ((b"Initialised regulators\n\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    } // label: fail_put_vdd
    regulator_put((*(data)).reg_vdd);
    return error;
    0 as i32
}

// source line 2154
unsafe extern "C" fn mxt_regulator_configure(mut data: *mut mxt_data, mut enable: bool) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut error: i32 = 0 as i32;
    '__lbl_err_vdd_load: {
        '__lbl_err_avdd_load: {
            '__lbl_err_xvdd_load: {
                dev = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
                error = (0 as i32);
                if (!(!((*(data)).reset_gpio).is_null())) {
                    { {
}
_dev_warn(((dev) as *const device), ((b"Must have reset GPIO to use regulator support\n\0".as_ptr()) as *const u8));
 };
                    return (0 as i32);
                }
                if (!(enable)) {
                    if ((regulator_count_voltages((*(data)).reg_avdd)) > ((0 as i32))) {
                        error = regulator_set_load((*(data)).reg_avdd, (0 as i32));
                        if (error) != 0 {
                            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"avdd set_load failed err=%d\n\0".as_ptr()) as *const u8), error);
 };
                            return error;
                        }
                    }
                    if ((regulator_count_voltages((*(data)).reg_vdd)) > ((0 as i32))) {
                        error = regulator_set_load((*(data)).reg_vdd, (0 as i32));
                        if (error) != 0 {
                            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"vdd set_load failed err=%d\n\0".as_ptr()) as *const u8), error);
 };
                            return error;
                        }
                    }
                    if (!(__kforge_is_err((((*(data)).reg_xvdd) as *const core::ffi::c_void)))) {
                        if ((regulator_count_voltages((*(data)).reg_xvdd)) > ((0 as i32))) {
                            error = regulator_set_load((*(data)).reg_xvdd, (0 as i32));
                            if (error) != 0 {
                                { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"xvdd set_load failed err=%d\n\0".as_ptr()) as *const u8), error);
 };
                            }
                        }
                    }
                } else {
                    if ((regulator_count_voltages((*(data)).reg_vdd)) > ((0 as i32))) {
                        error = regulator_set_load((*(data)).reg_vdd, (10000 as i32));
                        if (error) != 0 {
                            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"vdd set_load failed err=%d\n\0".as_ptr()) as *const u8), error);
 };
                            return error;
                        }
                        error = regulator_set_voltage((*(data)).reg_vdd, (1800000 as i32), (1800000 as i32));
                        if (error) != 0 {
                            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"vdd set_vtg failed err=%d\n\0".as_ptr()) as *const u8), error);
 };
                            break '__lbl_err_vdd_load;
                        }
                    }
                    if ((regulator_count_voltages((*(data)).reg_avdd)) > ((0 as i32))) {
                        error = regulator_set_load((*(data)).reg_avdd, (10000 as i32));
                        if (error) != 0 {
                            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"avdd set_load failed err=%d\n\0".as_ptr()) as *const u8), error);
 };
                            break '__lbl_err_vdd_load;
                        }
                        error = regulator_set_voltage((*(data)).reg_avdd, (3000000 as i32), (3300000 as i32));
                        if (error) != 0 {
                            { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"avdd set_vtg failed err=%d\n\0".as_ptr()) as *const u8), error);
 };
                            break '__lbl_err_avdd_load;
                        }
                    }
                    if (!(__kforge_is_err((((*(data)).reg_xvdd) as *const core::ffi::c_void)))) {
                        if ((regulator_count_voltages((*(data)).reg_xvdd)) > ((0 as i32))) {
                            error = regulator_set_load((*(data)).reg_xvdd, (10000 as i32));
                            if (error) != 0 {
                                { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"xvdd set_load failed err=%d\n\0".as_ptr()) as *const u8), error);
 };
                                break '__lbl_err_avdd_load;
                            }
                            error = regulator_set_voltage((*(data)).reg_xvdd, (2700000 as i32), (10000000 as i32));
                            if (error) != 0 {
                                { {
}
_dev_err((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"xvdd set_vtg failed err=%d\n\0".as_ptr()) as *const u8), error);
 };
                                break '__lbl_err_xvdd_load;
                            }
                        }
                    }
                }
                return error;
            } // label: err_xvdd_load
            regulator_set_load((*(data)).reg_xvdd, (0 as i32));
        } // label: err_avdd_load
        regulator_set_load((*(data)).reg_avdd, (0 as i32));
    } // label: err_vdd_load
    regulator_set_load((*(data)).reg_vdd, (0 as i32));
    return error;
    0 as i32
}

// source line 2257
unsafe extern "C" fn mxt_read_t9_resolution(mut data: *mut mxt_data) -> i32 {
    let mut error: i32 = 0 as i32;
    let mut orient: u8 = 0 as u8;
    let mut object: *mut mxt_object = mxt_get_object(data, (((9 as i32)) as u8));
    if (!(!(object).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((3 as i32)))) as u16), (((1u64)) as u16), (((((&raw mut (*(data)).xsize)) as *mut u8)) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((4 as i32)))) as u16), (((1u64)) as u16), (((((&raw mut (*(data)).ysize)) as *mut u8)) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((18 as i32)))) as u16), (((4u64)) as u16), (((*(data)).read_buf) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    (*(data)).max_x = ((get_unaligned_le16((((*(data)).read_buf) as *const core::ffi::c_void))) as u32);
    (*(data)).max_y = ((get_unaligned_le16(((((*(data)).read_buf).wrapping_offset(((2u64)) as isize)) as *const core::ffi::c_void))) as u32);
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((9 as i32)))) as u16), (((1 as i32)) as u16), (((*(data)).read_buf) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    orient = (*((*(data)).read_buf));
    if (((((*(data)).xy_switch) as u64)) != (((((orient) as u64)) & ((1 as u64))))) {
        { {
}
_dev_warn((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"T9 data->xy_switch:%d\n\0".as_ptr()) as *const u8), (((*(data)).xy_switch) as i32));
 };
    }
    if (((((*(data)).invertx) as u64)) != (((((orient) as u64)) & ((2 as u64))))) {
        { {
}
_dev_warn((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"T9 data->data->invertx:%d\n\0".as_ptr()) as *const u8), (((*(data)).invertx) as i32));
 };
    }
    if (((((*(data)).inverty) as u64)) != (((((orient) as u64)) & ((4 as u64))))) {
        { {
}
_dev_warn((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"T9 data->data->inverty:%d\n\0".as_ptr()) as *const u8), (((*(data)).inverty) as i32));
 };
    }
    return (0 as i32);
}

// source line 2313
unsafe extern "C" fn mxt_read_t100_config(mut data: *mut mxt_data) -> i32 {
    let mut error: i32 = 0 as i32;
    let mut object: *mut mxt_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_object);
    let mut cfg: u8 = 0 as u8;
    let mut tchaux: u8 = 0 as u8;
    let mut aux: u8 = 0 as u8;
    object = mxt_get_object(data, (((100 as i32)) as u8));
    if (!(!(object).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((13 as i32)))) as u16), (((2u64)) as u16), (((*(data)).read_buf) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    (*(data)).max_x = ((get_unaligned_le16((((*(data)).read_buf) as *const core::ffi::c_void))) as u32);
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((24 as i32)))) as u16), (((2u64)) as u16), (((*(data)).read_buf) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    (*(data)).max_y = ((get_unaligned_le16((((*(data)).read_buf) as *const core::ffi::c_void))) as u32);
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((9 as i32)))) as u16), (((1u64)) as u16), (((((&raw mut (*(data)).xsize)) as *mut u8)) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((20 as i32)))) as u16), (((1u64)) as u16), (((((&raw mut (*(data)).ysize)) as *mut u8)) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((1 as i32)))) as u16), (((1 as i32)) as u16), (((*(data)).read_buf) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    cfg = (*((*(data)).read_buf));
    if (((((*(data)).xy_switch) as u64)) != (((((cfg) as u64)) & ((32 as u64))))) {
        { {
}
_dev_warn((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"T100 data->xy_switch:%d\n\0".as_ptr()) as *const u8), (((*(data)).xy_switch) as i32));
 };
    }
    if (((((*(data)).invertx) as u64)) != (((((cfg) as u64)) & ((128 as u64))))) {
        { {
}
_dev_warn((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"T100 data->data->invertx:%d\n\0".as_ptr()) as *const u8), (((*(data)).invertx) as i32));
 };
    }
    if (((((*(data)).inverty) as u64)) != (((((cfg) as u64)) & ((64 as u64))))) {
        { {
}
_dev_warn((((((&raw mut (*((*(data)).client)).dev)) as *mut device)) as *const device), ((b"T100 data->data->inverty:%d\n\0".as_ptr()) as *const u8), (((*(data)).inverty) as i32));
 };
    }
    error = __mxt_read_reg(data, ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add((3 as i32)))) as u16), (((1 as i32)) as u16), (((*(data)).read_buf) as *mut core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    tchaux = (*((*(data)).read_buf));
    aux = (((6 as i32)) as u8);
    if (((((tchaux) as u64)) & ((1 as u64)))) != 0 {
        (*(data)).t100_aux_vect = { let __old = aux; let __nv = (__old).wrapping_add(1); aux = __nv; __old };
    }
    if (((((tchaux) as u64)) & ((2 as u64)))) != 0 {
        (*(data)).t100_aux_ampl = { let __old = aux; let __nv = (__old).wrapping_add(1); aux = __nv; __old };
    }
    if (((((tchaux) as u64)) & ((4 as u64)))) != 0 {
        (*(data)).t100_aux_area = { let __old = aux; let __nv = (__old).wrapping_add(1); aux = __nv; __old };
    }
    {  };
    return (0 as i32);
}

// source line 2406
unsafe extern "C" fn mxt_set_up_as_touchpad(mut input_dev: *mut input_dev, mut data: *mut mxt_data) {
    let mut i: i32 = 0 as i32;
    (*(input_dev)).name = ((b"Atmel maXTouch Touchpad\0".as_ptr()) as *const u8);
    (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { { generic___set_bit((((2 as i32)) as u64), (((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as *mut u64)); } } else { { generic___set_bit((((2 as i32)) as u64), (((((&raw mut (*(input_dev)).propbit)) as *mut u64)) as *mut u64)); } });
    input_abs_set_res(input_dev, (0 as u32), (20 as i32));
    input_abs_set_res(input_dev, (((1 as i32)) as u32), (20 as i32));
    input_abs_set_res(input_dev, (((53 as i32)) as u32), (20 as i32));
    input_abs_set_res(input_dev, (((54 as i32)) as u32), (20 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(data)).t19_num_keys))) { break '__kf_loop_1; }
            if (((*((*(data)).t19_keymap).wrapping_offset((i) as isize))) != ((0 as u32))) {
                input_set_capability(input_dev, (((1 as i32)) as u32), (*((*(data)).t19_keymap).wrapping_offset((i) as isize)));
            }
        }
    }
}

// source line 2428
unsafe extern "C" fn mxt_initialize_input_device(mut data: *mut mxt_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    let mut error: i32 = 0 as i32;
    let mut num_mt_slots: u32 = 0 as u32;
    let mut mt_flags: u32 = 0 as u32;
    let mut __tmp: u32 = 0 as u32;
    '__lbl_err_free_mem: {
        dev = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
        mt_flags = (0 as u32);
        match (((((*(data)).multitouch) as i32)) as i128) {
            9 => '__kf_sw_1: {
                num_mt_slots = (((((((((*(data)).T9_reportid_max) as i32)).wrapping_sub((((*(data)).T9_reportid_min) as i32)))).wrapping_add((1 as i32)))) as u32);
                error = mxt_read_t9_resolution(data);
                if (error) != 0 {
                    { {
}
_dev_warn(((dev) as *const device), ((b"Failed to initialize T9 resolution\n\0".as_ptr()) as *const u8));
 };
                }
                break '__kf_sw_1;
            },
            100 => '__kf_sw_1: {
                num_mt_slots = (((*(data)).num_touchids) as u32);
                error = mxt_read_t100_config(data);
                if (error) != 0 {
                    { {
}
_dev_warn(((dev) as *const device), ((b"Failed to read T100 config\n\0".as_ptr()) as *const u8));
 };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_dev_err(((dev) as *const device), ((b"Invalid multitouch object\n\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            },
        }
        if (((*(data)).max_x) == ((0 as u32))) {
            (*(data)).max_x = (((1023 as i32)) as u32);
        }
        if (((*(data)).max_y) == ((0 as u32))) {
            (*(data)).max_y = (((1023 as i32)) as u32);
        }
        if (*(data)).xy_switch {
            __tmp = (*(data)).max_x;
            (*(data)).max_x = (*(data)).max_y;
            (*(data)).max_y = __tmp;
        }
        { {
}
_dev_info(((dev) as *const device), ((b"Touchscreen size X%uY%u\n\0".as_ptr()) as *const u8), (*(data)).max_x, (*(data)).max_y);
 };
        input_dev = input_allocate_device();
        if (!(!(input_dev).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(input_dev)).name = ((b"Atmel maXTouch Touchscreen\0".as_ptr()) as *const u8);
        (*(input_dev)).phys = (((((&raw mut (*(data)).phys)) as *mut u8)) as *const u8);
        ((*(input_dev)).id).bustype = (((24 as i32)) as u16);
        ((*(input_dev)).dev).parent = dev;
        (*(input_dev)).open = Some(mxt_input_open);
        (*(input_dev)).close = Some(mxt_input_close);
        input_set_capability(input_dev, (((1 as i32)) as u32), (((330 as i32)) as u32));
        if (((((*(data)).disp_maxx) == ((0 as u32)))) || ((((*(data)).disp_maxx) > ((*(data)).max_x)))) {
            (*(data)).disp_maxx = (*(data)).max_x;
        }
        if (((((*(data)).disp_maxy) == ((0 as u32)))) || ((((*(data)).disp_maxy) > ((*(data)).max_y)))) {
            (*(data)).disp_maxy = (*(data)).max_y;
        }
        if (((((((*(data)).multitouch) as i32)) == ((9 as i32)))) || ((((((((*(data)).multitouch) as i32)) == ((100 as i32)))) && (((((*(data)).t100_aux_ampl) as i32)) != 0)))) {
            input_set_abs_params(input_dev, (((24 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
        }
        if ((*(data)).t19_num_keys) != 0 {
            mxt_set_up_as_touchpad(input_dev, data);
            { let __old = mt_flags; let __nv = (__old | ((((1 as i32)) as u32))); mt_flags = __nv; __nv };
        } else {
            { let __old = mt_flags; let __nv = (__old | ((((2 as i32)) as u32))); mt_flags = __nv; __nv };
        }
        error = input_mt_init_slots(input_dev, num_mt_slots, mt_flags);
        if (error) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Error %d initialising slots\n\0".as_ptr()) as *const u8), error);
 };
            break '__lbl_err_free_mem;
        }
        if (((((*(data)).multitouch) as i32)) == ((100 as i32))) {
            input_set_abs_params(input_dev, (((55 as i32)) as u32), (0 as i32), (15 as i32), (0 as i32), (0 as i32));
            input_set_abs_params(input_dev, (((59 as i32)) as u32), (0 as i32), (1 as i32), (0 as i32), (0 as i32));
        }
        input_set_abs_params(input_dev, (((53 as i32)) as u32), (0 as i32), (((((*(data)).disp_maxx).wrapping_sub((*(data)).disp_minx))) as i32), (0 as i32), (0 as i32));
        input_set_abs_params(input_dev, (((54 as i32)) as u32), (0 as i32), (((((*(data)).disp_maxy).wrapping_sub((*(data)).disp_miny))) as i32), (0 as i32), (0 as i32));
        if (((((((*(data)).multitouch) as i32)) == ((9 as i32)))) || ((((((((*(data)).multitouch) as i32)) == ((100 as i32)))) && (((((*(data)).t100_aux_area) as i32)) != 0)))) {
            input_set_abs_params(input_dev, (((48 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
        }
        if (((((((*(data)).multitouch) as i32)) == ((9 as i32)))) || ((((((((*(data)).multitouch) as i32)) == ((100 as i32)))) && (((((*(data)).t100_aux_ampl) as i32)) != 0)))) {
            input_set_abs_params(input_dev, (((58 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
        }
        if (((((((*(data)).multitouch) as i32)) == ((100 as i32)))) && (((((*(data)).t100_aux_vect) as i32)) != 0)) {
            input_set_abs_params(input_dev, (((52 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
        }
        if (((((((*(data)).multitouch) as i32)) == ((100 as i32)))) && (((((*(data)).t100_aux_vect) as i32)) != 0)) {
            input_set_abs_params(input_dev, (((52 as i32)) as u32), (0 as i32), (255 as i32), (0 as i32), (0 as i32));
        }
        input_set_drvdata(input_dev, ((data) as *mut core::ffi::c_void));
        error = input_register_device(input_dev);
        if (error) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Error %d registering input device\n\0".as_ptr()) as *const u8), error);
 };
            break '__lbl_err_free_mem;
        }
        (*(data)).input_dev = input_dev;
        return (0 as i32);
    } // label: err_free_mem
    input_free_device(input_dev);
    return error;
    0 as i32
}

// source line 2568
unsafe extern "C" fn mxt_config_cb(mut cfg: *const firmware, mut ctx: *mut core::ffi::c_void) {
    mxt_configure_objects(((ctx) as *mut mxt_data), cfg);
    release_firmware(cfg);
}

// source line 2574
unsafe extern "C" fn mxt_initialize(mut data: *mut mxt_data) -> i32 {
    let mut client: *mut i2c_client = (*(data)).client;
    let mut recovery_attempts: i32 = (0 as i32);
    let mut error: i32 = 0 as i32;
    '__kf_loop_1: while ((1 as i32)) != 0 {
        error = mxt_read_info_block(data);
        if (!((error) != 0)) {
            break '__kf_loop_1;
        }
        error = mxt_probe_bootloader(data, ((0 as i32)) != 0);
        if (error) != 0 {
            { {
}
_dev_info((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Trying alternate bootloader address\n\0".as_ptr()) as *const u8));
 };
            mxt_soft_reset(data);
            error = mxt_probe_bootloader(data, ((1 as i32)) != 0);
            if (error) != 0 {
                { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Fail probe boot, continue\n\0".as_ptr()) as *const u8));
 };
            }
        }
        if (({ let __old = recovery_attempts; let __nv = (__old).wrapping_add(1); recovery_attempts = __nv; __nv }) > ((10 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Could not recover from bootloader mode\n\0".as_ptr()) as *const u8));
 };
            (*(data)).in_bootloader = ((1 as i32)) != 0;
            return (0 as i32);
        }
        mxt_send_bootloader_cmd(data, ((0 as i32)) != 0);
        msleep((((3000 as i32)) as u32));
    }
    error = mxt_check_retrigen(data);
    if (error) != 0 {
        return error;
    }
    error = mxt_acquire_irq(data);
    if (error) != 0 {
        return error;
    }
    error = request_firmware_nowait((((&raw mut (__this_module))) as *mut module), ((1 as i32)) != 0, ((b"maxtouch.cfg\0".as_ptr()) as *const u8), (((&raw mut (*(client)).dev)) as *mut device), (3264 as u32), ((data) as *mut core::ffi::c_void), Some(mxt_config_cb));
    if (error) != 0 {
        { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Failed to invoke firmware loader: %d\n\0".as_ptr()) as *const u8), error);
 };
        return error;
    }
    return (0 as i32);
}

// source line 2633
unsafe extern "C" fn mxt_set_t7_power_cfg(mut data: *mut mxt_data, mut sleep: u8) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut error: i32 = 0 as i32;
    let mut new_config: *mut t7_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t7_config);
    let mut deepsleep: t7_config = { let mut __init: t7_config = core::mem::zeroed();
__init.active = (0 as u8);
__init.idle = (0 as u8);
__init };
    if ((((sleep) as i32)) == ((1 as i32))) {
        new_config = (((&raw mut (deepsleep))) as *mut t7_config);
    } else {
        new_config = (((&raw mut (*(data)).t7_cfg)) as *mut t7_config);
    }
    error = __mxt_write_reg((*(data)).client, (*(data)).T7_address, (((2u64)) as u16), ((new_config) as *const core::ffi::c_void));
    if (error) != 0 {
        return error;
    }
    {  };
    return (0 as i32);
}

// source line 2656
unsafe extern "C" fn mxt_init_t7_power_cfg(mut data: *mut mxt_data) -> i32 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut error: i32 = 0 as i32;
    let mut retry: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                dev = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
                retry = ((0 as i32)) != 0;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: recheck
            1 => {
                error = __mxt_read_reg(data, (*(data)).T7_address, (((2u64)) as u16), (((((&raw mut (*(data)).t7_cfg)) as *mut t7_config)) as *mut core::ffi::c_void));
                if (error) != 0 {
                    return error;
                }
                if ((((((core::ptr::read_unaligned(((&raw mut ((*(data)).t7_cfg).active)) as *const u8)) as i32)) == ((0 as i32)))) || (((((core::ptr::read_unaligned(((&raw mut ((*(data)).t7_cfg).idle)) as *const u8)) as i32)) == ((0 as i32))))) {
                    if (!(retry)) {
                        {  };
                        mxt_soft_reset(data);
                        retry = ((1 as i32)) != 0;
                        __kforge_lbl = 1; continue '__kforge_sm;
                    } else {
                        {  };
                        core::ptr::write_unaligned(((&raw mut ((*(data)).t7_cfg).active)) as *mut u8, (((20 as i32)) as u8));
                        core::ptr::write_unaligned(((&raw mut ((*(data)).t7_cfg).idle)) as *mut u8, (((100 as i32)) as u8));
                        return mxt_set_t7_power_cfg(data, (0 as u8));
                    }
                }
                {  };
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3107
unsafe extern "C" fn mxt_debug_init(mut data: *mut mxt_data) {
}

// source line 3112
unsafe extern "C" fn mxt_configure_objects(mut data: *mut mxt_data, mut cfg: *const firmware) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut error: i32 = mxt_init_t7_power_cfg(data);
    if (error) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"Failed to initialize power cfg\n\0".as_ptr()) as *const u8));
 };
        return error;
    }
    if !(cfg).is_null() {
        error = mxt_update_cfg(data, cfg);
        if (error) != 0 {
            { {
}
_dev_warn(((dev) as *const device), ((b"Error %d updating config\n\0".as_ptr()) as *const u8), error);
 };
        }
    }
    if ((*(data)).multitouch) != 0 {
        error = mxt_initialize_input_device(data);
        if (error) != 0 {
            return error;
        }
    } else {
        { {
}
_dev_warn(((dev) as *const device), ((b"No touch object detected\n\0".as_ptr()) as *const u8));
 };
    }
    mxt_debug_init(data);
    enable_irq((*(data)).irq);
    return (0 as i32);
}

// source line 3145
unsafe extern "C" fn mxt_fw_version_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut data: *mut mxt_data = ((dev_get_drvdata(((dev) as *const device))) as *mut mxt_data);
    let mut info: *mut mxt_info = (*(data)).info;
    return ((scnprintf(buf, (4096 as u64), ((b"%u.%u.%02X\n\0".as_ptr()) as *const u8), (((((*(info)).version) as i32)) >> (((4 as i32)) as u32)), (((((*(info)).version) as i32)) & ((15 as i32))), (((*(info)).build) as i32))) as i64);
}

// source line 3155
unsafe extern "C" fn mxt_hw_version_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut data: *mut mxt_data = ((dev_get_drvdata(((dev) as *const device))) as *mut mxt_data);
    let mut info: *mut mxt_info = (*(data)).info;
    return ((scnprintf(buf, (4096 as u64), ((b"%u.%u\n\0".as_ptr()) as *const u8), (((*(info)).family_id) as i32), (((*(info)).variant_id) as i32))) as i64);
}

// source line 3164
unsafe extern "C" fn mxt_show_instance(mut buf: *mut u8, mut count: i32, mut object: *mut mxt_object, mut instance: i32, mut val: *const u8) -> i64 {
    let mut i: i32 = 0 as i32;
    if ((mxt_obj_instances(((object) as *const mxt_object))) > ((((1 as i32)) as u64))) {
        { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"Instance %u\n\0".as_ptr()) as *const u8), instance)); count = __nv; __nv };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (mxt_obj_size(((object) as *const mxt_object))))) { break '__kf_loop_1; }
            { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"\t[%2u]: %02x (%d)\n\0".as_ptr()) as *const u8), i, (((*(val).wrapping_offset((i) as isize))) as i32), (((*(val).wrapping_offset((i) as isize))) as i32))); count = __nv; __nv };
        }
    }
    { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
    return ((count) as i64);
}

// source line 3182
unsafe extern "C" fn mxt_object_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut data: *mut mxt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_data);
    let mut object: *mut mxt_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_object);
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut error: i32 = 0 as i32;
    let mut obuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut size: u16 = 0 as u16;
    let mut addr: u16 = 0 as u16;
    '__lbl_done: {
        data = ((dev_get_drvdata(((dev) as *const device))) as *mut mxt_data);
        count = (0 as i32);
        obuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(obuf).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        error = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*((*(data)).info)).object_num) as i32)))) { break '__kf_loop_1; }
                object = ((*(data)).object_table).wrapping_offset((i) as isize);
                if (!(mxt_object_readable(((core::ptr::read_unaligned(((&raw mut (*(object)).r#type)) as *const u8)) as u32)))) {
                    continue '__kf_loop_1;
                }
                { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"T%u:\n\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(object)).r#type)) as *const u8)) as i32))); count = __nv; __nv };
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u64)) < (mxt_obj_instances(((object) as *const mxt_object))))) { break '__kf_loop_2; }
                        size = ((mxt_obj_size(((object) as *const mxt_object))) as u16);
                        addr = ((((((core::ptr::read_unaligned(((&raw mut (*(object)).start_address)) as *const u16)) as i32)).wrapping_add(((j).wrapping_mul(((size) as i32)))))) as u16);
                        error = __mxt_read_reg(data, addr, size, ((obuf) as *mut core::ffi::c_void));
                        if (error) != 0 {
                            break '__lbl_done;
                        }
                        count = ((mxt_show_instance(buf, count, object, j, ((obuf) as *const u8))) as i32);
                    }
                }
            }
        }
    } // label: done
    kfree(((obuf) as *const core::ffi::c_void));
    return (({ let __kf_elvis = error; if (__kf_elvis) != 0 { __kf_elvis } else { count } }) as i64);
    0 as i64
}

// source line 3224
unsafe extern "C" fn mxt_check_firmware_format(mut dev: *mut device, mut fw: *const firmware) -> i32 {
    let mut pos: u32 = (0 as u32);
    let mut c: u8 = 0 as u8;
    '__kf_loop_1: while ((((pos) as u64)) < ((*(fw)).size)) {
        c = (*(((*(fw)).data).wrapping_offset((pos) as isize)));
        if ((((((((c) as i32)) < ((48 as i32)))) || (((((((c) as i32)) > ((57 as i32)))) && (((((c) as i32)) < ((65 as i32)))))))) || (((((c) as i32)) > ((70 as i32))))) {
            return (0 as i32);
        }
        { let __old = pos; let __nv = (__old).wrapping_add(1); pos = __nv; __old };
    }
    { {
}
_dev_err(((dev) as *const device), ((b"Aborting: firmware file must be in binary format\n\0".as_ptr()) as *const u8));
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 3248
unsafe extern "C" fn mxt_load_fw(mut dev: *mut device, mut r#fn: *const u8) -> i32 {
    let mut data: *mut mxt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_data);
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut frame_size: u32 = 0 as u32;
    let mut pos: u32 = 0 as u32;
    let mut retry: u32 = 0 as u32;
    let mut frame: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_release_firmware: {
        '__lbl_disable_irq: {
            data = ((dev_get_drvdata(((dev) as *const device))) as *mut mxt_data);
            fw = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            pos = (0 as u32);
            retry = (0 as u32);
            frame = (0 as u32);
            ret = request_firmware((((&raw mut (fw))) as *mut *const firmware), r#fn, dev);
            if (ret) != 0 {
                { {
}
_dev_err(((dev) as *const device), ((b"Unable to open firmware %s\n\0".as_ptr()) as *const u8), r#fn);
 };
                return ret;
            }
            ret = mxt_check_firmware_format(dev, fw);
            if (ret) != 0 {
                break '__lbl_release_firmware;
            }
            if (!((*(data)).in_bootloader)) {
                (*(data)).in_bootloader = ((1 as i32)) != 0;
                ret = mxt_t6_command(data, (0 as u16), (((165 as i32)) as u8), ((0 as i32)) != 0);
                if (ret) != 0 {
                    break '__lbl_release_firmware;
                }
                msleep((((200 as i32)) as u32));
                ret = mxt_lookup_bootloader_address(data, ((0 as i32)) != 0);
                if (ret) != 0 {
                    break '__lbl_release_firmware;
                }
                mxt_free_input_device(data);
                mxt_free_object_table(data);
            } else {
                enable_irq((*(data)).irq);
            }
            reinit_completion((((&raw mut (*(data)).bl_completion)) as *mut completion));
            ret = mxt_check_bootloader(data, (((192 as i32)) as u32), ((0 as i32)) != 0);
            if (ret) != 0 {
                ret = mxt_check_bootloader(data, (((128 as i32)) as u32), ((0 as i32)) != 0);
                if (ret) != 0 {
                    break '__lbl_disable_irq;
                }
            } else {
                { {
}
_dev_info(((dev) as *const device), ((b"Unlocking bootloader\n\0".as_ptr()) as *const u8));
 };
                ret = mxt_send_bootloader_cmd(data, ((1 as i32)) != 0);
                if (ret) != 0 {
                    break '__lbl_disable_irq;
                }
            }
            '__kf_loop_1: while ((((pos) as u64)) < ((*(fw)).size)) {
                ret = mxt_check_bootloader(data, (((128 as i32)) as u32), ((1 as i32)) != 0);
                if (ret) != 0 {
                    break '__lbl_disable_irq;
                }
                frame_size = (((((((((*(((*(fw)).data).wrapping_offset((pos) as isize)))) as i32)) << (((8 as i32)) as u32))) | ((((*((((*(fw)).data).wrapping_offset((pos) as isize)).wrapping_offset(((1 as i32)) as isize)))) as i32)))) as u32);
                { let __old = frame_size; let __nv = __old.wrapping_add((((2 as i32)) as u32)); frame_size = __nv; __nv };
                ret = mxt_bootloader_write(data, ((*(fw)).data).wrapping_offset((pos) as isize), frame_size);
                if (ret) != 0 {
                    break '__lbl_disable_irq;
                }
                ret = mxt_check_bootloader(data, (((4 as i32)) as u32), ((1 as i32)) != 0);
                if (ret) != 0 {
                    { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old };
                    msleep(((retry).wrapping_mul((((20 as i32)) as u32))));
                    if ((retry) > ((((20 as i32)) as u32))) {
                        { {
}
_dev_err(((dev) as *const device), ((b"Retry count exceeded\n\0".as_ptr()) as *const u8));
 };
                        break '__lbl_disable_irq;
                    }
                } else {
                    retry = (0 as u32);
                    { let __old = pos; let __nv = __old.wrapping_add(frame_size); pos = __nv; __nv };
                    { let __old = frame; let __nv = (__old).wrapping_add(1); frame = __nv; __old };
                }
                if (({ let __a: u32 = frame; let __b: u32 = (((50 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
                    {  };
                }
            }
            ret = mxt_wait_for_completion(data, (((&raw mut (*(data)).bl_completion)) as *mut completion), (((3000 as i32)) as u32));
            if (ret) != 0 {
                break '__lbl_disable_irq;
            }
            {  };
            mxt_wait_for_completion(data, (((&raw mut (*(data)).bl_completion)) as *mut completion), (((3000 as i32)) as u32));
            (*(data)).in_bootloader = ((0 as i32)) != 0;
        } // label: disable_irq
        disable_irq((*(data)).irq);
    } // label: release_firmware
    release_firmware(fw);
    return ret;
    0 as i32
}

// source line 3369
unsafe extern "C" fn mxt_update_fw_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut data: *mut mxt_data = ((dev_get_drvdata(((dev) as *const device))) as *mut mxt_data);
    let mut error: i32 = mxt_load_fw(dev, ((b"maxtouch.fw\0".as_ptr()) as *const u8));
    if (error) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"The firmware update failed(%d)\n\0".as_ptr()) as *const u8), error);
 };
        count = ((error) as u64);
    } else {
        { {
}
_dev_info(((dev) as *const device), ((b"The firmware update succeeded\n\0".as_ptr()) as *const u8));
 };
        error = mxt_initialize(data);
        if (error) != 0 {
            return ((error) as i64);
        }
    }
    return ((count) as i64);
}

// source line 3408
unsafe extern "C" fn mxt_start(mut data: *mut mxt_data) {
    if (((!((*(data)).suspended))) || (((((*(data)).in_bootloader) as i32)) != 0)) {
        return;
    }
    mxt_gpio_enable(data, ((1 as i32)) != 0);
    mxt_regulator_enable(data);
    match (((*(data)).suspend_mode) as i128) {
        1 => '__kf_sw_1: {
            mxt_soft_reset(data);
            mxt_write_object(data, (((9 as i32)) as u8), (0 as u8), (((131 as i32)) as u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            mxt_set_t7_power_cfg(data, (0 as u8));
            mxt_t6_command(data, (((2 as i32)) as u16), (((1 as i32)) as u8), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
    }
    mxt_acquire_irq(data);
    (*(data)).suspended = ((0 as i32)) != 0;
}

// source line 3442
unsafe extern "C" fn mxt_stop(mut data: *mut mxt_data) {
    if ((((((*(data)).suspended) as i32)) != 0) || (((((*(data)).in_bootloader) as i32)) != 0)) {
        return;
    }
    disable_irq((*(data)).irq);
    match (((*(data)).suspend_mode) as i128) {
        1 => '__kf_sw_1: {
            mxt_write_object(data, (((9 as i32)) as u8), (0 as u8), (0 as u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            mxt_set_t7_power_cfg(data, (((1 as i32)) as u8));
            break '__kf_sw_1;
        },
    }
    mxt_regulator_disable(data);
    mxt_gpio_enable(data, ((0 as i32)) != 0);
    (*(data)).suspended = ((1 as i32)) != 0;
}

// source line 3470
unsafe extern "C" fn mxt_input_open(mut dev: *mut input_dev) -> i32 {
    return (0 as i32);
}

// source line 3480
unsafe extern "C" fn mxt_input_close(mut dev: *mut input_dev) {
}

// source line 3489
unsafe extern "C" fn mxt_parse_device_properties(mut data: *mut mxt_data) -> i32 {
    static keymap_property: [u8; 18] = [108u8, 105u8, 110u8, 117u8, 120u8, 44u8, 103u8, 112u8, 105u8, 111u8, 45u8, 107u8, 101u8, 121u8, 109u8, 97u8, 112u8, 0u8];
    let mut dev: *mut device = (((&raw mut (*((*(data)).client)).dev)) as *mut device);
    let mut keymap: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut n_keys: i32 = 0 as i32;
    let mut error: i32 = 0 as i32;
    if device_property_present(((dev) as *const device), (((&raw const (keymap_property))) as *const u8)) {
        n_keys = device_property_read_u32_array(((dev) as *const device), (((&raw const (keymap_property))) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (0 as u64));
        if ((n_keys) <= ((0 as i32))) {
            error = (if ((n_keys) < ((0 as i32))) { n_keys } else { ((22 as i32)).wrapping_neg() });
            { {
}
_dev_err(((dev) as *const device), ((b"invalid/malformed '%s' property: %d\n\0".as_ptr()) as *const u8), (((&raw const (keymap_property))) as *const u8), error);
 };
            return error;
        }
        keymap = ((devm_kmalloc_array(dev, ((n_keys) as u64), (4u64), (3264 as u32))) as *mut u32);
        if (!(!(keymap).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        error = device_property_read_u32_array(((dev) as *const device), (((&raw const (keymap_property))) as *const u8), keymap, ((n_keys) as u64));
        if (error) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"failed to parse '%s' property: %d\n\0".as_ptr()) as *const u8), (((&raw const (keymap_property))) as *const u8), error);
 };
            return error;
        }
        (*(data)).t19_keymap = keymap;
        (*(data)).t19_num_keys = ((n_keys) as u32);
    }
    return (0 as i32);
}

// source line 3529
unsafe extern "C" fn mxt_check_dedicated_touch(mut dt: *mut device_node, mut prop: *const u8, mut active_prop: *const u8) -> i32 {
    let mut active_touch: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut compatible: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = (0 as i32);
    ret = of_property_read_string((((*(dt)).parent) as *const device_node), active_prop, (((&raw mut (active_touch))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x016 %s:not dedicated active touch\n\0".as_ptr()) as *const u8), ((b"mxt_check_dedicated_touch\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    ret = of_property_read_string(((dt) as *const device_node), prop, (((&raw mut (compatible))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013 %s:fail to read %s %d\n\0".as_ptr()) as *const u8), ((b"mxt_check_dedicated_touch\0".as_ptr()) as *const u8), ((b"compatible\0".as_ptr()) as *mut u8), ret) };
        return ((19 as i32)).wrapping_neg();
    }
    temp = strnstr(active_touch, compatible, strlen(active_touch));
    if (!(!(temp).is_null())) {
        { {
}
_printk(((b"\x016 %s:no match compatible, %s, %s\n\0".as_ptr()) as *const u8), ((b"mxt_check_dedicated_touch\0".as_ptr()) as *const u8), compatible, active_touch) };
        return ((19 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 3562
unsafe extern "C" fn mxt_check_dt(mut np: *mut device_node) -> i32 {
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

// source line 3587
unsafe extern "C" fn mxt_get_dt_coords(mut dev: *mut device, mut name: *mut u8, mut data: *mut mxt_data) -> i32 {
    let mut coords: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut np: *mut device_node = (*(dev)).of_node;
    let mut coords_size: u64 = 0 as u64;
    let mut error: i32 = 0 as i32;
    prop = of_find_property(((np) as *const device_node), ((name) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
    if (!(!(prop).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(prop)).value).is_null())) {
        return ((61 as i32)).wrapping_neg();
    }
    coords_size = { let __a: u64 = (((*(prop)).length) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((coords_size) != ((((4 as i32)) as u64))) {
        { {
}
_dev_err(((dev) as *const device), ((b"invalid %s\n\0".as_ptr()) as *const u8), name);
 };
        return ((22 as i32)).wrapping_neg();
    }
    error = of_property_read_u32_array(((np) as *const device_node), ((name) as *const u8), (((&raw mut (coords))) as *mut u32), coords_size);
    if (((error) != 0) && (((error) != (((22 as i32)).wrapping_neg())))) {
        { {
}
_dev_err(((dev) as *const device), ((b"Unable to read %s\n\0".as_ptr()) as *const u8), name);
 };
        return error;
    }
    if ((strcmp(((name) as *const u8), ((b"atmel,panel-coords\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        (*(data)).panel_minx = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
        (*(data)).panel_miny = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
        (*(data)).panel_maxx = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
        (*(data)).panel_maxy = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    } else {
        if ((strcmp(((name) as *const u8), ((b"atmel,display-coords\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            (*(data)).disp_minx = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
            (*(data)).disp_miny = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
            (*(data)).disp_maxx = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
            (*(data)).disp_maxy = (*((((&raw mut (coords))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
        } else {
            { {
}
_dev_err(((dev) as *const device), ((b"unsupported property %s\n\0".as_ptr()) as *const u8), name);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 3651
unsafe extern "C" fn mxt_panel_notifier_callback(mut tag: u32, mut notification: *mut panel_event_notification, mut client_data: *mut core::ffi::c_void) {
    let mut mxt: *mut mxt_data = ((client_data) as *mut mxt_data);
    let mut input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    if (!(!(notification).is_null())) {
        { {
}
_printk(((b"\x013Invalid notification\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if (!(!(mxt).is_null())) {
        { {
}
_printk(((b"\x013Invalid mxt data\n\0".as_ptr()) as *const u8)) };
        return;
    }
    (0 as i32);
    input_dev = (*(mxt)).input_dev;
    match (((*(notification)).notif_type) as i128) {
        2 => '__kf_sw_1: {
            if (!(((*(notification)).notif_data).early_trigger)) {
                if !(input_dev).is_null() {
                    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
                }
                mxt_start(mxt);
                if !(input_dev).is_null() {
                    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if !(input_dev).is_null() {
                mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
            }
            mxt_stop(mxt);
            if !(input_dev).is_null() {
                mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 3700
unsafe extern "C" fn mxt_register_for_panel_events(mut dt: *mut device_node, mut data: *mut mxt_data) {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    cookie = panel_event_notifier_register((((1 as i32)) as u32), (0 as u32), active_panel, Some(mxt_panel_notifier_callback), ((data) as *mut core::ffi::c_void));
    if (!(!(cookie).is_null())) {
        { {
}
_printk(((b"\x013Failed to register for panel events\n\0".as_ptr()) as *const u8)) };
        return;
    }
    (0 as i32);
    (*(data)).notifier_cookie = cookie;
}

// source line 3720
unsafe extern "C" fn mxt_probe(mut client: *mut i2c_client) -> i32 {
    let mut data: *mut mxt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mxt_data);
    let mut error: i32 = 0 as i32;
    let mut dt: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_err_disable_regulator: {
        '__lbl_err_free_object: {
            error = (0 as i32);
            dt = ((*(client)).dev).of_node;
            if (!(device_property_present((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"compatible\0".as_ptr()) as *const u8)))) {
                return ((6 as i32)).wrapping_neg();
            }
            error = mxt_check_dt(dt);
            if ((error) == (((517 as i32)).wrapping_neg())) {
                return error;
            }
            if (error) != 0 {
                if (!((mxt_check_dedicated_touch(dt, ((b"compatible\0".as_ptr()) as *const u8), ((b"qcom,i2c-touch-active\0".as_ptr()) as *const u8))) != 0)) {
                    return ((517 as i32)).wrapping_neg();
                } else {
                    return ((19 as i32)).wrapping_neg();
                }
            }
            data = ((devm_kzalloc((((&raw mut (*(client)).dev)) as *mut device), (2240u64), (3264 as u32))) as *mut mxt_data);
            if (!(!(data).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            snprintf((((&raw mut (*(data)).phys)) as *mut u8), (64u64), ((b"i2c-%u-%04x/input0\0".as_ptr()) as *const u8), (*((*(client)).adapter)).nr, (((*(client)).addr) as i32));
            (*(data)).client = client;
            (*(data)).irq = (((*(client)).irq) as u32);
            i2c_set_clientdata(client, ((data) as *mut core::ffi::c_void));
            error = mxt_get_dt_coords((((&raw mut (*(client)).dev)) as *mut device), ((b"atmel,display-coords\0".as_ptr()) as *mut u8), data);
            if (error) != 0 {
                return error;
            }
            (*(data)).xy_switch = of_property_read_bool(((dt) as *const device_node), ((b"atmel,xy_switch\0".as_ptr()) as *const u8));
            (*(data)).invertx = of_property_read_bool(((dt) as *const device_node), ((b"atmel,invertx\0".as_ptr()) as *const u8));
            (*(data)).inverty = of_property_read_bool(((dt) as *const device_node), ((b"atmel,inverty\0".as_ptr()) as *const u8));
            (*(data)).cmd_buf = ((devm_kzalloc((((&raw mut (*(client)).dev)) as *mut device), (((64 as i32)) as u64), (3264 as u32))) as *mut u8);
            if (!(!((*(data)).cmd_buf).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(data)).read_buf = ((*(data)).cmd_buf).wrapping_offset(((32 as i32)) as isize);
            init_completion((((&raw mut (*(data)).bl_completion)) as *mut completion));
            init_completion((((&raw mut (*(data)).reset_completion)) as *mut completion));
            init_completion((((&raw mut (*(data)).crc_completion)) as *mut completion));
            (*(data)).suspend_mode = (((1 as i32)) as u32);
            error = mxt_parse_device_properties(data);
            if (error) != 0 {
                return error;
            }
            error = mxt_pinctrl_init(data);
            if (error) != 0 {
                { {
}
_dev_info((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"No pinctrl support\n\0".as_ptr()) as *const u8));
 };
            }
            (*(data)).reset_gpio = devm_gpiod_get_optional((((&raw mut (*(client)).dev)) as *mut device), ((b"reset\0".as_ptr()) as *const u8), (((3 as i32)) as u32));
            (*(data)).irq_gpio = devm_gpiod_get_optional((((&raw mut (*(client)).dev)) as *mut device), ((b"irq\0".as_ptr()) as *const u8), (((1 as i32)) as u32));
            if __kforge_is_err((((*(data)).reset_gpio) as *const core::ffi::c_void)) {
                error = ((__kforge_ptr_err((((*(data)).reset_gpio) as *const core::ffi::c_void))) as i32);
                { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Failed to get reset gpio: %d\n\0".as_ptr()) as *const u8), error);
 };
                return error;
            }
            gpiod_direction_input((*(data)).irq_gpio);
            gpiod_direction_output((*(data)).reset_gpio, (0 as i32));
            error = mxt_regulator_parse(data);
            if (error) != 0 {
                { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Failed to parse regulators\n\0".as_ptr()) as *const u8));
 };
                return error;
            }
            error = mxt_regulator_enable(data);
            if (error) != 0 {
                { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Error %d enabling regulators\n\0".as_ptr()) as *const u8), error);
 };
                return error;
            }
            error = devm_request_threaded_irq((((&raw mut (*(client)).dev)) as *mut device), (((*(client)).irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(mxt_interrupt), (((8192 as i32)) as u64), (((((&raw mut (*(client)).name)) as *mut u8)) as *const u8), ((data) as *mut core::ffi::c_void));
            if (error) != 0 {
                { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Failed to register interrupt\n\0".as_ptr()) as *const u8));
 };
                break '__lbl_err_disable_regulator;
            }
            disable_irq((((*(client)).irq) as u32));
            if !((*(data)).reset_gpio).is_null() {
                gpiod_set_value((*(data)).reset_gpio, (0 as i32));
                msleep((((20 as i32)) as u32));
                gpiod_set_value((*(data)).reset_gpio, (1 as i32));
                msleep((((100 as i32)) as u32));
            }
            error = mxt_gpio_enable(data, ((1 as i32)) != 0);
            if (error) != 0 {
                { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Failed to configure gpios\n\0".as_ptr()) as *const u8));
 };
            }
            (*(data)).irq = (({ let __lp = ((&raw mut (*((*(data)).client)).irq)) as *mut i32; let __v: i32 = gpiod_to_irq((((*(data)).irq_gpio) as *const gpio_desc)); *__lp = __v; __v }) as u32);
            error = mxt_initialize(data);
            if (error) != 0 {
                break '__lbl_err_disable_regulator;
            }
            error = sysfs_create_group((((&raw mut ((*(client)).dev).kobj)) as *mut kobject), (((&raw const (mxt_attr_group))) as *const attribute_group));
            if (error) != 0 {
                { {
}
_dev_err((((((&raw mut (*(client)).dev)) as *mut device)) as *const device), ((b"Failure %d creating sysfs group\n\0".as_ptr()) as *const u8), error);
 };
                break '__lbl_err_free_object;
            }
            if !(active_panel).is_null() {
                mxt_register_for_panel_events(dt, data);
            }
            return (0 as i32);
        } // label: err_free_object
        mxt_free_input_device(data);
        mxt_free_object_table(data);
    } // label: err_disable_regulator
    mxt_regulator_disable(data);
    return error;
    0 as i32
}

// source line 3891
unsafe extern "C" fn mxt_remove(mut client: *mut i2c_client) {
    let mut data: *mut mxt_data = ((i2c_get_clientdata(((client) as *const i2c_client))) as *mut mxt_data);
    if ((!(active_panel).is_null()) && (!((*(data)).notifier_cookie).is_null())) {
        panel_event_notifier_unregister((*(data)).notifier_cookie);
    }
    disable_irq((*(data)).irq);
    mxt_regulator_disable(data);
    sysfs_remove_group((((&raw mut ((*(client)).dev).kobj)) as *mut kobject), (((&raw const (mxt_attr_group))) as *const attribute_group));
    mxt_free_input_device(data);
    mxt_free_object_table(data);
}

// source line 3924
unsafe extern "C" fn mxt_suspend(mut dev: *mut device) -> i32 {
    return (0 as i32);
}

// source line 3947
unsafe extern "C" fn mxt_resume(mut dev: *mut device) -> i32 {
    return (0 as i32);
}

// source line 63
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn mxt_driver_init() -> i32 {
    return i2c_register_driver((((&raw mut (__this_module))) as *mut module), (((&raw mut (mxt_driver))) as *mut i2c_driver));
}

// source line 71
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn mxt_driver_exit() {
    i2c_del_driver((((&raw mut (mxt_driver))) as *mut i2c_driver));
}

