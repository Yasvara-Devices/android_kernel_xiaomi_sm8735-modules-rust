// ===========================================================================
// LAYER 1: Module Core Logic — spss_utils
// Source: qcom/opensource/spu-kernel/drivers/spss_utils.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

extern "C" {
    #[link_name = "__kabi_wrap_spss_utils_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut firmware_type: u32 = (((116 as i32)) as u32);
    pub static mut dev_firmware_name: *const u8 = (core::ptr::null::<core::ffi::c_void>() as *const u8);
    pub static mut test_firmware_name: *const u8 = (core::ptr::null::<core::ffi::c_void>() as *const u8);
    pub static mut prod_firmware_name: *const u8 = (core::ptr::null::<core::ffi::c_void>() as *const u8);
    pub static mut none_firmware_name: *const u8 = ((b"nospss\0".as_ptr()) as *const u8);
    pub static mut firmware_name: *const u8 = ((b"NA\0".as_ptr()) as *const u8);
    pub static mut spss_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    pub static mut spss_debug_reg_addr: u32 = 0 as u32;
    pub static mut spss_debug_reg_addr1: u32 = 0 as u32;
    pub static mut spss_debug_reg_addr3: u32 = 0 as u32;
    pub static mut spss_emul_type_reg_addr: u32 = 0 as u32;
    pub static mut iar_notif_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut iar_nb: *mut notifier_block = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
    pub static mut is_iar_active: bool = false;
    pub static mut is_ssr_disabled: bool = false;
    pub static mut pil_addr: u32 = 0 as u32;
    pub static mut pil_size: u32 = 0 as u32;
    pub static mut saved_fw_cmac: [u32; 4] = [0 as u32; 4];
    pub static mut calc_fw_cmac: [u32; 4] = [0 as u32; 4];
    pub static mut saved_apps_cmac: [[u32; 4]; 7] = [[0 as u32; 4]; 7];
    pub static mut calc_apps_cmac: [[u32; 4]; 7] = [[0 as u32; 4]; 7];
    pub static mut cmac_mem: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut cmac_mem_addr: u64 = 0 as u64;
    pub static mut spss_events: [completion; 8] = [unsafe { core::mem::zeroed() }; 8];
    pub static mut spss_events_signaled: [bool; 8] = [false; 8];
    pub static mut event_lock: mutex = unsafe { core::mem::zeroed() };
    pub static mut spss_utils_dev: *mut spss_utils_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spss_utils_device);
    pub static mut dev_attr_firmware_name: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"firmware_name\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(firmware_name_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_test_fuse_state: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"test_fuse_state\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(test_fuse_state_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_spss_debug_reg: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"spss_debug_reg\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(spss_debug_reg_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_calc_fw_cmac: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"calc_fw_cmac\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(calc_fw_cmac_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_calc_apps_cmac: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"calc_apps_cmac\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(calc_apps_cmac_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static spss_utils_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(spss_utils_ioctl);
__init.compat_ioctl = Some(spss_utils_ioctl);
__init } };
    pub static spss_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 115u8;
__init[0].compatible[8] = 115u8;
__init[0].compatible[9] = 45u8;
__init[0].compatible[10] = 117u8;
__init[0].compatible[11] = 116u8;
__init[0].compatible[12] = 105u8;
__init[0].compatible[13] = 108u8;
__init[0].compatible[14] = 115u8;
__init } };
    pub static mut spss_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(spss_probe);
__init.remove = Some(spss_remove);
__init.driver.name = ((b"spss_utils\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (spss_match_table))) as *const of_device_id);
__init } };
}
use __globals::firmware_type;
use __globals::dev_firmware_name;
use __globals::test_firmware_name;
use __globals::prod_firmware_name;
use __globals::none_firmware_name;
use __globals::firmware_name;
use __globals::spss_dev;
use __globals::spss_debug_reg_addr;
use __globals::spss_debug_reg_addr1;
use __globals::spss_debug_reg_addr3;
use __globals::spss_emul_type_reg_addr;
use __globals::iar_notif_handle;
use __globals::iar_nb;
use __globals::is_iar_active;
use __globals::is_ssr_disabled;
use __globals::pil_addr;
use __globals::pil_size;
use __globals::saved_fw_cmac;
use __globals::calc_fw_cmac;
use __globals::saved_apps_cmac;
use __globals::calc_apps_cmac;
use __globals::cmac_mem;
use __globals::cmac_mem_addr;
use __globals::spss_events;
use __globals::spss_events_signaled;
use __globals::event_lock;
use __globals::spss_utils_dev;
use __globals::dev_attr_firmware_name;
use __globals::dev_attr_test_fuse_state;
use __globals::dev_attr_spss_debug_reg;
use __globals::dev_attr_calc_fw_cmac;
use __globals::dev_attr_calc_apps_cmac;
use __globals::spss_utils_fops;
use __globals::spss_match_table;
use __globals::spss_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, spss_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, spss_exit");

// source line 157
unsafe extern "C" fn firmware_name_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    if (((((!(!(dev).is_null()))) || ((!(!(attr).is_null()))))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: invalid param.\n\0".as_ptr()) as *const u8), ((b"firmware_name_show\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((firmware_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
        ret = scnprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), ((b"unknown\0".as_ptr()) as *mut u8));
    } else {
        ret = scnprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), firmware_name);
    }
    return ((ret) as i64);
}

// source line 178
unsafe extern "C" fn test_fuse_state_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    if (((((!(!(dev).is_null()))) || ((!(!(attr).is_null()))))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: invalid param.\n\0".as_ptr()) as *const u8), ((b"test_fuse_state_show\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match ((firmware_type) as i128) {
        100 => '__kf_sw_1: {
            ret = scnprintf(buf, (4096 as u64), ((b"%s\0".as_ptr()) as *const u8), ((b"dev\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        116 => '__kf_sw_1: {
            ret = scnprintf(buf, (4096 as u64), ((b"%s\0".as_ptr()) as *const u8), ((b"test\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        112 => '__kf_sw_1: {
            ret = scnprintf(buf, (4096 as u64), ((b"%s\0".as_ptr()) as *const u8), ((b"prod\0".as_ptr()) as *mut u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((((22 as i32)).wrapping_neg()) as i64);
        },
    }
    return ((ret) as i64);
}

// source line 208
unsafe extern "C" fn spss_debug_reg_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut spss_debug_reg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut spss_debug_reg1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut spss_debug_reg3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val1: u32 = 0 as u32;
    let mut val2: u32 = 0 as u32;
    let mut val3: u32 = 0 as u32;
    let mut val4: u32 = 0 as u32;
    let mut val7: u32 = 0 as u32;
    let mut val8: u32 = 0 as u32;
    '__lbl_unmap_reg: {
        '__lbl_unmap_reg1: {
            '__lbl_unmap_reg3: {
                ret = (0 as i32);
                spss_debug_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                spss_debug_reg1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                spss_debug_reg3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                if (((((!(!(dev).is_null()))) || ((!(!(attr).is_null()))))) || ((!(!(buf).is_null())))) {
                    { {
}
_printk(((b"\x013spss_utils [%s]: invalid param.\n\0".as_ptr()) as *const u8), ((b"spss_debug_reg_show\0".as_ptr()) as *const u8)) };
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                (0 as i32);
                (0 as i32);
                (0 as i32);
                spss_debug_reg = __ioremap_prot(((spss_debug_reg_addr) as u64), (8 as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                spss_debug_reg1 = __ioremap_prot(((spss_debug_reg_addr1) as u64), (8 as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                spss_debug_reg3 = __ioremap_prot(((spss_debug_reg_addr3) as u64), (8 as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                if (!(!(spss_debug_reg).is_null())) {
                    { {
}
_printk(((b"\x013spss_utils [%s]: can't map SPSS debug reg addr\n\0".as_ptr()) as *const u8), ((b"spss_debug_reg_show\0".as_ptr()) as *const u8)) };
                    break '__lbl_unmap_reg;
                }
                if (!(!(spss_debug_reg1).is_null())) {
                    { {
}
_printk(((b"\x013spss_utils [%s]: can't map SPSS debug reg addr1\n\0".as_ptr()) as *const u8), ((b"spss_debug_reg_show\0".as_ptr()) as *const u8)) };
                    break '__lbl_unmap_reg1;
                }
                if (!(!(spss_debug_reg3).is_null())) {
                    { {
}
_printk(((b"\x013spss_utils [%s]: can't map SPSS debug reg addr3\n\0".as_ptr()) as *const u8), ((b"spss_debug_reg_show\0".as_ptr()) as *const u8)) };
                    break '__lbl_unmap_reg3;
                }
                val1 = readl_relaxed(((spss_debug_reg) as *const core::ffi::c_void));
                val2 = readl_relaxed((((((spss_debug_reg) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *const core::ffi::c_void));
                val3 = readl_relaxed(((spss_debug_reg1) as *const core::ffi::c_void));
                val4 = readl_relaxed((((((spss_debug_reg1) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *const core::ffi::c_void));
                val7 = readl_relaxed(((spss_debug_reg3) as *const core::ffi::c_void));
                val8 = readl_relaxed((((((spss_debug_reg3) as *mut u8)).wrapping_offset(((4u64)) as isize)) as *const core::ffi::c_void));
                ret = scnprintf(buf, (4096 as u64), ((b"MB0: val1[0x%x] val2[0x%x],\n MB1: val3[0x%x] val4[0x%x],\n MB3: val7[0x%x] val8[0x%x]\n\0".as_ptr()) as *const u8), val1, val2, val3, val4, val7, val8);
            } // label: unmap_reg3
            iounmap(((spss_debug_reg3) as *mut core::ffi::c_void));
        } // label: unmap_reg1
        iounmap(((spss_debug_reg1) as *mut core::ffi::c_void));
    } // label: unmap_reg
    iounmap(((spss_debug_reg) as *mut core::ffi::c_void));
    return ((ret) as i64);
    0 as i64
}

// source line 267
unsafe extern "C" fn calc_fw_cmac_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    if (((((!(!(dev).is_null()))) || ((!(!(attr).is_null()))))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: invalid param.\n\0".as_ptr()) as *const u8), ((b"calc_fw_cmac_show\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    spss_get_fw_calc_cmac();
    memcpy(((buf) as *mut core::ffi::c_void), (((((&raw mut (calc_fw_cmac))) as *mut u32)) as *const core::ffi::c_void), (16u64));
    return (((16u64)) as i64);
}

// source line 286
unsafe extern "C" fn calc_apps_cmac_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    if (((((!(!(dev).is_null()))) || ((!(!(attr).is_null()))))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: invalid param.\n\0".as_ptr()) as *const u8), ((b"calc_apps_cmac_show\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    spss_get_apps_calc_cmac();
    memcpy(((buf) as *mut core::ffi::c_void), (((((&raw mut (calc_apps_cmac))) as *mut [u32; 4])) as *const core::ffi::c_void), (112u64));
    return (((112u64)) as i64);
}

// source line 305
unsafe extern "C" fn spss_create_sysfs(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_remove_firmware_name: {
        '__lbl_remove_test_fuse_state: {
            '__lbl_remove_spss_debug_reg: {
                '__lbl_remove_calc_fw_cmac: {
                    ret = device_create_file(dev, (((((&raw mut (dev_attr_firmware_name))) as *mut device_attribute)) as *const device_attribute));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013spss_utils [%s]: failed to create sysfs file for firmware_name.\n\0".as_ptr()) as *const u8), ((b"spss_create_sysfs\0".as_ptr()) as *const u8)) };
                        return ret;
                    }
                    ret = device_create_file(dev, (((((&raw mut (dev_attr_test_fuse_state))) as *mut device_attribute)) as *const device_attribute));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013spss_utils [%s]: failed to create sysfs file for test_fuse_state.\n\0".as_ptr()) as *const u8), ((b"spss_create_sysfs\0".as_ptr()) as *const u8)) };
                        break '__lbl_remove_firmware_name;
                    }
                    ret = device_create_file(dev, (((((&raw mut (dev_attr_spss_debug_reg))) as *mut device_attribute)) as *const device_attribute));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013spss_utils [%s]: failed to create sysfs file for spss_debug_reg.\n\0".as_ptr()) as *const u8), ((b"spss_create_sysfs\0".as_ptr()) as *const u8)) };
                        break '__lbl_remove_test_fuse_state;
                    }
                    ret = device_create_file(dev, (((((&raw mut (dev_attr_calc_fw_cmac))) as *mut device_attribute)) as *const device_attribute));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013spss_utils [%s]: failed to create sysfs file for calc_fw_cmac.\n\0".as_ptr()) as *const u8), ((b"spss_create_sysfs\0".as_ptr()) as *const u8)) };
                        break '__lbl_remove_spss_debug_reg;
                    }
                    ret = device_create_file(dev, (((((&raw mut (dev_attr_calc_apps_cmac))) as *mut device_attribute)) as *const device_attribute));
                    if ((ret) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013spss_utils [%s]: failed to create sysfs file for calc_apps_cmac.\n\0".as_ptr()) as *const u8), ((b"spss_create_sysfs\0".as_ptr()) as *const u8)) };
                        break '__lbl_remove_calc_fw_cmac;
                    }
                    return (0 as i32);
                } // label: remove_calc_fw_cmac
                device_remove_file(dev, (((((&raw mut (dev_attr_calc_fw_cmac))) as *mut device_attribute)) as *const device_attribute));
            } // label: remove_spss_debug_reg
            device_remove_file(dev, (((((&raw mut (dev_attr_spss_debug_reg))) as *mut device_attribute)) as *const device_attribute));
        } // label: remove_test_fuse_state
        device_remove_file(dev, (((((&raw mut (dev_attr_test_fuse_state))) as *mut device_attribute)) as *const device_attribute));
    } // label: remove_firmware_name
    device_remove_file(dev, (((((&raw mut (dev_attr_firmware_name))) as *mut device_attribute)) as *const device_attribute));
    return ret;
    0 as i32
}

// source line 353
unsafe extern "C" fn spss_destroy_sysfs(mut dev: *mut device) {
    device_remove_file(dev, (((((&raw mut (dev_attr_calc_apps_cmac))) as *mut device_attribute)) as *const device_attribute));
    device_remove_file(dev, (((((&raw mut (dev_attr_calc_fw_cmac))) as *mut device_attribute)) as *const device_attribute));
    device_remove_file(dev, (((((&raw mut (dev_attr_spss_debug_reg))) as *mut device_attribute)) as *const device_attribute));
    device_remove_file(dev, (((((&raw mut (dev_attr_test_fuse_state))) as *mut device_attribute)) as *const device_attribute));
    device_remove_file(dev, (((((&raw mut (dev_attr_firmware_name))) as *mut device_attribute)) as *const device_attribute));
}

// source line 365
unsafe extern "C" fn spss_wait_for_event(mut req: *mut spss_ioc_wait_for_event) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut event_id: u32 = 0 as u32;
    let mut timeout_sec: u32 = 0 as u32;
    let mut timeleft: i64 = (((1 as i32)) as i64);
    event_id = core::ptr::read_unaligned(((&raw mut (*(req)).event_id)) as *const u32);
    timeout_sec = core::ptr::read_unaligned(((&raw mut (*(req)).timeout_sec)) as *const u32);
    if ((event_id) >= ((((8 as i32)) as u32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: event_id [%d] invalid\n\0".as_ptr()) as *const u8), ((b"spss_wait_for_event\0".as_ptr()) as *const u8), event_id) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (timeout_sec) != 0 {
        let mut jiffies: u64 = (0 as u64);
        jiffies = msecs_to_jiffies(((timeout_sec).wrapping_mul((((1000 as i32)) as u32))));
        timeleft = wait_for_completion_interruptible_timeout((((((((&raw mut (spss_events))) as *mut completion)).wrapping_offset((event_id) as isize))) as *mut completion), jiffies);
        ret = ((timeleft) as i32);
    } else {
        ret = wait_for_completion_interruptible((((((((&raw mut (spss_events))) as *mut completion)).wrapping_offset((event_id) as isize))) as *mut completion));
    }
    if ((timeleft) == ((0 as i64))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: wait for event [%d] timeout [%d] sec expired\n\0".as_ptr()) as *const u8), ((b"spss_wait_for_event\0".as_ptr()) as *const u8), event_id, timeout_sec) };
        core::ptr::write_unaligned(((&raw mut (*(req)).status)) as *mut u32, (((61153 as i32)) as u32));
    } else {
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013spss_utils [%s]: wait for event [%d] interrupted. ret [%d]\n\0".as_ptr()) as *const u8), ((b"spss_wait_for_event\0".as_ptr()) as *const u8), event_id, ret) };
            core::ptr::write_unaligned(((&raw mut (*(req)).status)) as *mut u32, (((61154 as i32)) as u32));
            if ((ret) == (((512 as i32)).wrapping_neg())) {
                return ret;
            }
        } else {
            (0 as i32);
            core::ptr::write_unaligned(((&raw mut (*(req)).status)) as *mut u32, (((43690 as i32)) as u32));
        }
    }
    return (0 as i32);
}

// source line 413
unsafe extern "C" fn spss_signal_event(mut req: *mut spss_ioc_signal_event) -> i32 {
    let mut event_id: u32 = 0 as u32;
    mutex_lock((((&raw mut (event_lock))) as *mut mutex));
    event_id = core::ptr::read_unaligned(((&raw mut (*(req)).event_id)) as *const u32);
    if ((event_id) >= ((((8 as i32)) as u32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: event_id [%d] invalid\n\0".as_ptr()) as *const u8), ((b"spss_signal_event\0".as_ptr()) as *const u8), event_id) };
        mutex_unlock((((&raw mut (event_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if (*((((&raw mut (spss_events_signaled))) as *mut bool)).wrapping_offset((event_id) as isize)) {
        { {
}
_printk(((b"\x013spss_utils [%s]: event_id [%d] already signaled\n\0".as_ptr()) as *const u8), ((b"spss_signal_event\0".as_ptr()) as *const u8), event_id) };
        mutex_unlock((((&raw mut (event_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    complete_all((((((((&raw mut (spss_events))) as *mut completion)).wrapping_offset((event_id) as isize))) as *mut completion));
    core::ptr::write_unaligned(((&raw mut (*(req)).status)) as *mut u32, (((43690 as i32)) as u32));
    (*((((&raw mut (spss_events_signaled))) as *mut bool)).wrapping_offset((event_id) as isize)) = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (event_lock))) as *mut mutex));
    return (0 as i32);
}

// source line 443
unsafe extern "C" fn spss_is_event_signaled(mut req: *mut spss_ioc_is_signaled) -> i32 {
    let mut event_id: u32 = 0 as u32;
    mutex_lock((((&raw mut (event_lock))) as *mut mutex));
    event_id = core::ptr::read_unaligned(((&raw mut (*(req)).event_id)) as *const u32);
    if ((event_id) >= ((((8 as i32)) as u32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: event_id [%d] invalid\n\0".as_ptr()) as *const u8), ((b"spss_is_event_signaled\0".as_ptr()) as *const u8), event_id) };
        mutex_unlock((((&raw mut (event_lock))) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if (*((((&raw mut (spss_events_signaled))) as *mut bool)).wrapping_offset((event_id) as isize)) {
        core::ptr::write_unaligned(((&raw mut (*(req)).status)) as *mut u32, (((43690 as i32)) as u32));
    } else {
        core::ptr::write_unaligned(((&raw mut (*(req)).status)) as *mut u32, (((65535 as i32)) as u32));
    }
    mutex_unlock((((&raw mut (event_lock))) as *mut mutex));
    return (0 as i32);
}

// source line 467
unsafe extern "C" fn spss_handle_set_fw_and_apps_cmac(mut req: *mut spss_ioc_set_fw_and_apps_cmac) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cmac_buf_size: u32 = core::ptr::read_unaligned(((&raw mut (*(req)).cmac_buf_size)) as *const u32);
    let mut cmac_buf_ptr: *mut core::ffi::c_void = { (1 as i32);
((core::ptr::read_unaligned(((&raw mut (*(req)).cmac_buf_ptr)) as *const u64)) as *mut core::ffi::c_void) };
    let mut num_of_cmacs: u32 = core::ptr::read_unaligned(((&raw mut (*(req)).num_of_cmacs)) as *const u32);
    let mut fw_and_apps_cmacs: [[u32; 4]; 8] = core::mem::zeroed::<[[u32; 4]; 8]>();
    (0 as i32);
    (0 as i32);
    (0 as i32);
    if ((((cmac_buf_size) as u64)) != ((128u64))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: cmac_buf_size [0x%x] invalid.\n\0".as_ptr()) as *const u8), ((b"spss_handle_set_fw_and_apps_cmac\0".as_ptr()) as *const u8), cmac_buf_size) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((num_of_cmacs) > ((((8 as i32)) as u32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: num_of_cmacs [0x%x] invalid.\n\0".as_ptr()) as *const u8), ((b"spss_handle_set_fw_and_apps_cmac\0".as_ptr()) as *const u8), num_of_cmacs) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((copy_from_user((((((&raw mut (fw_and_apps_cmacs))) as *mut [u32; 4])) as *mut core::ffi::c_void), ((cmac_buf_ptr) as *const core::ffi::c_void), ((cmac_buf_size) as u64))) as i32);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: copy_from_user() from cmac_buf_ptr failed.\n\0".as_ptr()) as *const u8), ((b"spss_handle_set_fw_and_apps_cmac\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (saved_fw_cmac))) as *mut u32)) as *mut core::ffi::c_void), (((((((((&raw mut (fw_and_apps_cmacs))) as *mut [u32; 4])).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (16u64));
    (0 as i32);
    memcpy((((((&raw mut (saved_apps_cmac))) as *mut [u32; 4])) as *mut core::ffi::c_void), (((((((((((((&raw mut (fw_and_apps_cmacs))) as *mut [u32; 4])).wrapping_offset(((1 as i32)) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *const core::ffi::c_void), (112u64));
    spss_set_saved_fw_cmac((((&raw mut (saved_fw_cmac))) as *mut u32), (16u64));
    spss_set_saved_uefi_apps_cmac();
    (0 as i32);
    return (0 as i32);
}

// source line 524
unsafe extern "C" fn spss_utils_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut buf: *mut core::ffi::c_void = ((arg) as *mut core::ffi::c_void);
    let mut data: [u8; 1024] = { let mut __init: [u8; 1024] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut size: u64 = (0 as u64);
    let mut req: *mut core::ffi::c_void = (((((&raw mut (data))) as *mut u8)) as *mut core::ffi::c_void);
    if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: invalid ioctl arg\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    size = ((((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)))) as u64);
    if (((size) != 0) && ((((cmd) & ((1073741824 as u32)))) != 0)) {
        if ((size) > ((1024u64))) {
            { {
}
_printk(((b"\x013spss_utils [%s]: cmd [0x%x] size [0x%x] too large\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd, ((size) as u32)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user((((((&raw mut (data))) as *mut u8)) as *mut core::ffi::c_void), ((((arg) as *mut core::ffi::c_void)) as *const core::ffi::c_void), size)) != 0 {
            { {
}
_printk(((b"\x013spss_utils [%s]: copy_from_user() failed, cmd [0x%x] size [0x%x]\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd, ((size) as u32)) };
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
    }
    match ((cmd) as i128) {
        3222295302 => '__kf_sw_1: {
            (0 as i32);
            is_iar_active = ((1 as i32)) != 0;
            if ((cmac_mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                cmac_mem = __ioremap_prot(cmac_mem_addr, (((4096 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                if (!(!(cmac_mem).is_null())) {
                    { {
}
_printk(((b"\x013spss_utils [%s]: can't map cmac_mem.\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8)) };
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
            }
            ret = spss_handle_set_fw_and_apps_cmac(((req) as *mut spss_ioc_set_fw_and_apps_cmac));
            if ((ret) < ((0 as i32))) {
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        3222033154 => '__kf_sw_1: {
            if ((size) != ((12u64))) {
                { {
}
_printk(((b"\x013spss_utils [%s]: cmd [0x%x] invalid size [0x%x]\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd, ((size) as u32)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            ret = spss_wait_for_event(((req) as *mut spss_ioc_wait_for_event));
            if ((ret) < ((0 as i32))) {
                return ((ret) as i64);
            }
            ret = ((copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u8)) as *const core::ffi::c_void), size)) as i32);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013spss_utils [%s]: cmd [0x%x] copy_to_user failed - %d\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd, ret) };
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        3221771011 => '__kf_sw_1: {
            if ((size) != ((8u64))) {
                { {
}
_printk(((b"\x013spss_utils [%s]: cmd [0x%x] invalid size [0x%x]\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd, ((size) as u32)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            ret = spss_signal_event(((req) as *mut spss_ioc_signal_event));
            if ((ret) < ((0 as i32))) {
                return ((ret) as i64);
            }
            ret = ((copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u8)) as *const core::ffi::c_void), size)) as i32);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013spss_utils [%s]: cmd [0x%x] copy_to_user failed - %d\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd, ret) };
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        3221771012 => '__kf_sw_1: {
            if ((size) != ((8u64))) {
                { {
}
_printk(((b"\x013spss_utils [%s]: cmd [0x%x] invalid size [0x%x]\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd, ((size) as u32)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            ret = spss_is_event_signaled(((req) as *mut spss_ioc_is_signaled));
            if ((ret) < ((0 as i32))) {
                return ((ret) as i64);
            }
            ret = ((copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u8)) as *const core::ffi::c_void), size)) as i32);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013spss_utils [%s]: cmd [0x%x] copy_to_user failed - %d\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd, ret) };
                return ((ret) as i64);
            }
            break '__kf_sw_1;
        },
        3221508869 => '__kf_sw_1: {
            if ((size) != ((4u64))) {
                { {
}
_printk(((b"\x013spss_utils [%s]: cmd [0x%x] invalid size [0x%x]\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd, ((size) as u32)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            if is_iar_active {
                let mut tmp: u32 = (0 as u32);
                memcpy((((((&raw mut (tmp))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u8)) as *const core::ffi::c_void), (4u64));
                is_ssr_disabled = (tmp) != 0;
                { {
}
_printk(((b"\x016spss_utils [%s]: SSR disabled state updated to: %d\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), ((is_ssr_disabled) as i32)) };
            }
            { {
}
_printk(((b"\x016spss_utils [%s]: is_iar_active [%d] is_ssr_disabled [%d].\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), ((is_iar_active) as i32), ((is_ssr_disabled) as i32)) };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013spss_utils [%s]: invalid ioctl cmd [0x%x]\n\0".as_ptr()) as *const u8), ((b"spss_utils_ioctl\0".as_ptr()) as *const u8), cmd) };
            return ((((515 as i32)).wrapping_neg()) as i64);
        },
    }
    return (0 as i64);
}

// source line 661
unsafe extern "C" fn spss_utils_create_chardev(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut baseminor: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut r#priv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_unreg_chrdev_region: {
        '__lbl_exit_destroy_class: {
            '__lbl_exit_destroy_device: {
                baseminor = (0 as u32);
                count = (((1 as i32)) as u32);
                r#priv = ((spss_utils_dev) as *mut core::ffi::c_void);
                (*(spss_utils_dev)).cdev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cdev);
                if (!(!((*(spss_utils_dev)).cdev).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                ret = alloc_chrdev_region((((&raw mut (*(spss_utils_dev)).device_no)) as *mut u32), baseminor, count, ((b"spss_utils\0".as_ptr()) as *const u8));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013spss_utils [%s]: alloc_chrdev_region failed %d\n\0".as_ptr()) as *const u8), ((b"spss_utils_create_chardev\0".as_ptr()) as *const u8), ret) };
                    return ret;
                }
                (*(spss_utils_dev)).driver_class = class_create(((b"spss_utils\0".as_ptr()) as *const u8));
                if __kforge_is_err((((*(spss_utils_dev)).driver_class) as *const core::ffi::c_void)) {
                    ret = ((12 as i32)).wrapping_neg();
                    { {
}
_printk(((b"\x013spss_utils [%s]: class_create failed %d\n\0".as_ptr()) as *const u8), ((b"spss_utils_create_chardev\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit_unreg_chrdev_region;
                }
                (*(spss_utils_dev)).class_dev = device_create((((*(spss_utils_dev)).driver_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(spss_utils_dev)).device_no, r#priv, ((b"spss_utils\0".as_ptr()) as *const u8));
                if __kforge_is_err((((*(spss_utils_dev)).class_dev) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013spss_utils [%s]: class_device_create failed %d\n\0".as_ptr()) as *const u8), ((b"spss_utils_create_chardev\0".as_ptr()) as *const u8), ret) };
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit_destroy_class;
                }
                cdev_init((*(spss_utils_dev)).cdev, (((&raw const (spss_utils_fops))) as *const file_operations));
                (*((*(spss_utils_dev)).cdev)).owner = (((&raw mut (__this_module))) as *mut module);
                ret = cdev_add((*(spss_utils_dev)).cdev, (((((*(spss_utils_dev)).device_no) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32)), (((1 as i32)) as u32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013spss_utils [%s]: cdev_add failed %d\n\0".as_ptr()) as *const u8), ((b"spss_utils_create_chardev\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_exit_destroy_device;
                }
                (0 as i32);
                return (0 as i32);
            } // label: exit_destroy_device
            device_destroy((((*(spss_utils_dev)).driver_class) as *const class), (*(spss_utils_dev)).device_no);
        } // label: exit_destroy_class
        class_destroy((((*(spss_utils_dev)).driver_class) as *const class));
    } // label: exit_unreg_chrdev_region
    unregister_chrdev_region((*(spss_utils_dev)).device_no, (((1 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 722
unsafe extern "C" fn spss_utils_destroy_chardev() {
    device_destroy((((*(spss_utils_dev)).driver_class) as *const class), (*(spss_utils_dev)).device_no);
    class_destroy((((*(spss_utils_dev)).driver_class) as *const class));
    unregister_chrdev_region((*(spss_utils_dev)).device_no, (((1 as i32)) as u32));
}

// source line 734
unsafe extern "C" fn get_pil_size(mut base_addr: u64) -> i32 {
    let mut spss_code_size_addr: u32 = (0 as u32);
    let mut spss_code_size_reg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __loc_pil_size: u32 = (0 as u32);
    spss_code_size_addr = ((((base_addr).wrapping_add((((4104 as i32)) as u64)))) as u32);
    spss_code_size_reg = __ioremap_prot(((spss_code_size_addr) as u64), (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
    if (!(!(spss_code_size_reg).is_null())) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't map spss_code_size_addr\n\0".as_ptr()) as *const u8), ((b"get_pil_size\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    __loc_pil_size = readl_relaxed(((spss_code_size_reg) as *const core::ffi::c_void));
    iounmap(((spss_code_size_reg) as *mut core::ffi::c_void));
    { let __old = __loc_pil_size; let __nv = __old.wrapping_mul((((4 as i32)) as u32)); __loc_pil_size = __nv; __nv };
    if ({ let __a: u32 = __loc_pil_size; let __b: u32 = (((4096 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
        { {
}
_printk(((b"\x013spss_utils [%s]: pil_size [0x%08x] is not 4K aligned.\n\0".as_ptr()) as *const u8), ((b"get_pil_size\0".as_ptr()) as *const u8), __loc_pil_size) };
        return ((14 as i32)).wrapping_neg();
    }
    return ((__loc_pil_size) as i32);
}

// source line 764
unsafe extern "C" fn spss_parse_dt(mut node: *mut device_node) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut spss_fuse1_addr: u32 = (0 as u32);
    let mut spss_fuse1_bit: u32 = (0 as u32);
    let mut spss_fuse1_mask: u32 = (0 as u32);
    let mut spss_fuse1_reg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut spss_fuse2_addr: u32 = (0 as u32);
    let mut spss_fuse2_bit: u32 = (0 as u32);
    let mut spss_fuse2_mask: u32 = (0 as u32);
    let mut spss_fuse2_reg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut r: resource = core::mem::zeroed::<resource>();
    let mut val1: u32 = (0 as u32);
    let mut val2: u32 = (0 as u32);
    let mut spss_emul_type_reg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut spss_emul_type_val: u32 = (0 as u32);
    let mut spss_regs_base_addr: u64 = (0 as u64);
    ret = of_property_read_string(((node) as *const device_node), ((b"qcom,spss-dev-firmware-name\0".as_ptr()) as *const u8), (((&raw mut (dev_firmware_name))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get dev fw name\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_string(((node) as *const device_node), ((b"qcom,spss-test-firmware-name\0".as_ptr()) as *const u8), (((&raw mut (test_firmware_name))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get test fw name\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_string(((node) as *const device_node), ((b"qcom,spss-prod-firmware-name\0".as_ptr()) as *const u8), (((&raw mut (prod_firmware_name))) as *mut *const u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get prod fw name\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,spss-fuse1-addr\0".as_ptr()) as *const u8), (((&raw mut (spss_fuse1_addr))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get fuse1 addr\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,spss-fuse2-addr\0".as_ptr()) as *const u8), (((&raw mut (spss_fuse2_addr))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get fuse2 addr\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,spss-fuse1-bit\0".as_ptr()) as *const u8), (((&raw mut (spss_fuse1_bit))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get fuse1 bit\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,spss-fuse2-bit\0".as_ptr()) as *const u8), (((&raw mut (spss_fuse2_bit))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get fuse2 bit\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    spss_fuse1_mask = (((((1 as u64)) << ((spss_fuse1_bit) as u32))) as u32);
    spss_fuse2_mask = (((((1 as u64)) << ((spss_fuse2_bit) as u32))) as u32);
    (0 as i32);
    (0 as i32);
    spss_fuse1_reg = __ioremap_prot(((spss_fuse1_addr) as u64), (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
    if (!(!(spss_fuse1_reg).is_null())) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't map fuse1 addr\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    spss_fuse2_reg = __ioremap_prot(((spss_fuse2_addr) as u64), (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
    if (!(!(spss_fuse2_reg).is_null())) {
        iounmap(((spss_fuse1_reg) as *mut core::ffi::c_void));
        { {
}
_printk(((b"\x013spss_utils [%s]: can't map fuse2 addr\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    val1 = readl_relaxed(((spss_fuse1_reg) as *const core::ffi::c_void));
    val2 = readl_relaxed(((spss_fuse2_reg) as *const core::ffi::c_void));
    (0 as i32);
    (0 as i32);
    (0 as i32);
    (0 as i32);
    if (((((val1) & (spss_fuse1_mask))) != 0) && ((((val2) & (spss_fuse2_mask))) != 0)) {
        firmware_type = (((112 as i32)) as u32);
    } else {
        if (((((val1) & (spss_fuse1_mask))) != 0) || ((((val2) & (spss_fuse2_mask))) != 0)) {
            firmware_type = (((116 as i32)) as u32);
        } else {
            firmware_type = (((112 as i32)) as u32);
        }
    }
    iounmap(((spss_fuse1_reg) as *mut core::ffi::c_void));
    iounmap(((spss_fuse2_reg) as *mut core::ffi::c_void));
    (0 as i32);
    ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,spss-debug-reg-addr\0".as_ptr()) as *const u8), (((&raw mut (spss_debug_reg_addr))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get debug regs addr\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,spss-debug-reg-addr1\0".as_ptr()) as *const u8), (((&raw mut (spss_debug_reg_addr1))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get debug regs addr1\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,spss-debug-reg-addr3\0".as_ptr()) as *const u8), (((&raw mut (spss_debug_reg_addr3))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get debug regs addr3\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ret;
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,spss-emul-type-reg-addr\0".as_ptr()) as *const u8), (((&raw mut (spss_emul_type_reg_addr))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't get spss-emulation-type-reg addr\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    spss_emul_type_reg = __ioremap_prot(((spss_emul_type_reg_addr) as u64), (4u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
    if (!(!(spss_emul_type_reg).is_null())) {
        { {
}
_printk(((b"\x013spss_utils [%s]: can't map soc-emulation-type reg addr\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    spss_emul_type_val = readl_relaxed(((spss_emul_type_reg) as *const core::ffi::c_void));
    (0 as i32);
    if (((((spss_emul_type_val) as u64)) & ((3 as u64)))) != 0 {
        if (((((spss_emul_type_val) as u64)) & ((1 as u64)))) != 0 {
            firmware_type = (((116 as i32)) as u32);
        } else {
            firmware_type = (((122 as i32)) as u32);
        }
        (0 as i32);
    }
    iounmap(((spss_emul_type_reg) as *mut core::ffi::c_void));
    np = of_parse_phandle(((node) as *const device_node), ((b"pil-mem\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!(np).is_null())) {
        { {
}
_printk(((b"\x013spss_utils [%s]: no pil-mem entry, check pil-addr\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,pil-addr\0".as_ptr()) as *const u8), (((&raw mut (pil_addr))) as *mut u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013spss_utils [%s]: can't get pil_addr\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
            return ((14 as i32)).wrapping_neg();
        }
    } else {
        ret = of_address_to_resource(np, (0 as i32), (((&raw mut (r))) as *mut resource));
        of_node_put(np);
        if (ret) != 0 {
            return ret;
        }
        pil_addr = (((r).start) as u32);
    }
    spss_regs_base_addr = ((((spss_debug_reg_addr) & ((4294901760 as u32)))) as u64);
    ret = get_pil_size(spss_regs_base_addr);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: failed to get pil_size.\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    pil_size = ((ret) as u32);
    (0 as i32);
    (0 as i32);
    cmac_mem_addr = ((((pil_addr).wrapping_add(pil_size))) as u64);
    { {
}
_printk(((b"\x016spss_utils [%s]: iar_buf_addr [0x%08x].\n\0".as_ptr()) as *const u8), ((b"spss_parse_dt\0".as_ptr()) as *const u8), ((cmac_mem_addr) as u32)) };
    memset((((((&raw mut (saved_fw_cmac))) as *mut u32)) as *mut core::ffi::c_void), (165 as i32), (16u64));
    memset((((((&raw mut (saved_apps_cmac))) as *mut [u32; 4])) as *mut core::ffi::c_void), (165 as i32), (112u64));
    return (0 as i32);
}

// source line 974
unsafe extern "C" fn spss_set_saved_fw_cmac(mut cmac: *mut u32, mut cmac_size: u64) -> i32 {
    let mut reg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    if ((cmac_mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: invalid cmac_mem.\n\0".as_ptr()) as *const u8), ((b"spss_set_saved_fw_cmac\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    reg = ((cmac_mem) as *mut u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ({ let __a: u64 = cmac_size; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            writel_relaxed((*(cmac).wrapping_offset((i) as isize)), (((reg).wrapping_offset((((((i) as u64)).wrapping_mul((4u64)))) as isize)) as *mut core::ffi::c_void));
        }
    }
    (0 as i32);
    return (0 as i32);
}

// source line 995
unsafe extern "C" fn spss_get_fw_calc_cmac() -> i32 {
    let mut reg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut cmac: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    if ((cmac_mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: invalid cmac_mem.\n\0".as_ptr()) as *const u8), ((b"spss_get_fw_calc_cmac\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    reg = ((cmac_mem) as *mut u8);
    { let __old = reg; let __nv = __old.wrapping_offset(((16 as i32)) as isize); reg = __nv; __nv };
    memset((((((&raw mut (calc_fw_cmac))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            val = readl_relaxed(((reg) as *const core::ffi::c_void));
            (*((((&raw mut (calc_fw_cmac))) as *mut u32)).wrapping_offset((i) as isize)) = val;
            { let __old = reg; let __nv = __old.wrapping_offset(((4u64)) as isize); reg = __nv; __nv };
        }
    }
    if (((*((((&raw mut (cmac))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((*((((&raw mut (cmac))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) {
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (calc_fw_cmac))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (cmac))) as *mut u32)) as *const core::ffi::c_void), (16u64));
    (0 as i32);
    return (0 as i32);
}

// source line 1032
unsafe extern "C" fn spss_get_apps_calc_cmac() -> i32 {
    let mut reg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    if ((cmac_mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: invalid cmac_mem.\n\0".as_ptr()) as *const u8), ((b"spss_get_apps_calc_cmac\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    reg = ((cmac_mem) as *mut u8);
    { let __old = reg; let __nv = __old.wrapping_offset(((16 as i32)) as isize); reg = __nv; __nv };
    { let __old = reg; let __nv = __old.wrapping_offset(((16 as i32)) as isize); reg = __nv; __nv };
    { let __old = reg; let __nv = __old.wrapping_offset(((16 as i32)) as isize); reg = __nv; __nv };
    memset((((((&raw mut (calc_apps_cmac))) as *mut [u32; 4])) as *mut core::ffi::c_void), (0 as i32), (112u64));
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u64)) < ((7 as u64)))) { break '__kf_loop_1; }
            let mut cmac: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
            memset((((((&raw mut (cmac))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_2; }
                    val = readl_relaxed(((reg) as *const core::ffi::c_void));
                    (*((((&raw mut (cmac))) as *mut u32)).wrapping_offset((i) as isize)) = val;
                    { let __old = reg; let __nv = __old.wrapping_offset(((4u64)) as isize); reg = __nv; __nv };
                }
            }
            { let __old = reg; let __nv = __old.wrapping_offset(((16 as i32)) as isize); reg = __nv; __nv };
            if (((*((((&raw mut (cmac))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((*((((&raw mut (cmac))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) {
                break '__kf_loop_1;
            }
            memcpy((((((((((&raw mut (calc_apps_cmac))) as *mut [u32; 4])).wrapping_offset((j) as isize))) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (cmac))) as *mut u32)) as *const core::ffi::c_void), (16u64));
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 1077
unsafe extern "C" fn spss_set_saved_uefi_apps_cmac() -> i32 {
    let mut reg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    if ((cmac_mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_printk(((b"\x013spss_utils [%s]: invalid cmac_mem.\n\0".as_ptr()) as *const u8), ((b"spss_set_saved_uefi_apps_cmac\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    reg = ((cmac_mem) as *mut u8);
    { let __old = reg; let __nv = __old.wrapping_offset(((32 as i32)) as isize); reg = __nv; __nv };
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((7 as i32)))) { break '__kf_loop_1; }
            if (((*((((((((&raw mut (saved_apps_cmac))) as *mut [u32; 4])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((*((((((((&raw mut (saved_apps_cmac))) as *mut [u32; 4])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) {
                break '__kf_loop_1;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_2; }
                    val = (*((((((((&raw mut (saved_apps_cmac))) as *mut [u32; 4])).wrapping_offset((j) as isize))) as *mut u32)).wrapping_offset((i) as isize));
                    writel_relaxed(val, ((reg) as *mut core::ffi::c_void));
                    { let __old = reg; let __nv = __old.wrapping_offset(((4u64)) as isize); reg = __nv; __nv };
                }
            }
            { let __old = reg; let __nv = __old.wrapping_offset(((16 as i32)) as isize); reg = __nv; __nv };
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 1111
unsafe extern "C" fn spss_utils_rproc_callback(mut nb: *mut notifier_block, mut code: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut event_id: i32 = 0 as i32;
    match ((code) as i128) {
        2 => '__kf_sw_1: {
            (0 as i32);
            mutex_lock((((&raw mut (event_lock))) as *mut mutex));
            {
                i = (1 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) <= ((2 as i32)))) { break '__kf_loop_2; }
                    reinit_completion((((((((&raw mut (spss_events))) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
                    (*((((&raw mut (spss_events_signaled))) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
                }
            }
            mutex_unlock((((&raw mut (event_lock))) as *mut mutex));
            (0 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (0 as i32);
            mutex_lock((((&raw mut (event_lock))) as *mut mutex));
            event_id = (6 as i32);
            complete_all((((((((&raw mut (spss_events))) as *mut completion)).wrapping_offset((event_id) as isize))) as *mut completion));
            (*((((&raw mut (spss_events_signaled))) as *mut bool)).wrapping_offset((event_id) as isize)) = ((1 as i32)) != 0;
            event_id = (7 as i32);
            reinit_completion((((((((&raw mut (spss_events))) as *mut completion)).wrapping_offset((event_id) as isize))) as *mut completion));
            (*((((&raw mut (spss_events_signaled))) as *mut bool)).wrapping_offset((event_id) as isize)) = ((0 as i32)) != 0;
            mutex_unlock((((&raw mut (event_lock))) as *mut mutex));
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            (0 as i32);
            if is_iar_active {
                if is_ssr_disabled {
                    { {
}
_printk(((b"\x014spss_utils [%s]: SPSS SSR disabled, requesting reboot\n\0".as_ptr()) as *const u8), ((b"spss_utils_rproc_callback\0".as_ptr()) as *const u8)) };
                    kernel_restart(((b"SPSS SSR disabled, requesting reboot\0".as_ptr()) as *mut u8));
                } else {
                    spss_set_saved_fw_cmac((((&raw mut (saved_fw_cmac))) as *mut u32), (16u64));
                    spss_set_saved_uefi_apps_cmac();
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016spss_utils [%s]: QCOM_SSR_AFTER_POWERUP] event.\n\0".as_ptr()) as *const u8), ((b"spss_utils_rproc_callback\0".as_ptr()) as *const u8)) };
            mutex_lock((((&raw mut (event_lock))) as *mut mutex));
            event_id = (7 as i32);
            complete_all((((((((&raw mut (spss_events))) as *mut completion)).wrapping_offset((event_id) as isize))) as *mut completion));
            (*((((&raw mut (spss_events_signaled))) as *mut bool)).wrapping_offset((event_id) as isize)) = ((1 as i32)) != 0;
            event_id = (6 as i32);
            reinit_completion((((((((&raw mut (spss_events))) as *mut completion)).wrapping_offset((event_id) as isize))) as *mut completion));
            (*((((&raw mut (spss_events_signaled))) as *mut bool)).wrapping_offset((event_id) as isize)) = ((0 as i32)) != 0;
            mutex_unlock((((&raw mut (event_lock))) as *mut mutex));
            if ((cmac_mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                cmac_mem = __ioremap_prot(cmac_mem_addr, (((4096 as i32)) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                if (!(!(cmac_mem).is_null())) {
                    { {
}
_printk(((b"\x013spss_utils [%s]: can't map cmac_mem.\n\0".as_ptr()) as *const u8), ((b"spss_utils_rproc_callback\0".as_ptr()) as *const u8)) };
                    return ((14 as i32)).wrapping_neg();
                }
            }
            spss_get_fw_calc_cmac();
            spss_get_apps_calc_cmac();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013spss_utils [%s]: unknown code [0x%x] .\n\0".as_ptr()) as *const u8), ((b"spss_utils_rproc_callback\0".as_ptr()) as *const u8), ((code) as i32)) };
            break '__kf_sw_1;
        },
    }
    return (1 as i32);
}

// source line 1194
unsafe extern "C" fn spss_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut dev: *mut device = (((&raw mut (*(pdev)).dev)) as *mut device);
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut rproc: *mut rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    np = ((*(pdev)).dev).of_node;
    spss_dev = dev;
    platform_set_drvdata(pdev, ((dev) as *mut core::ffi::c_void));
    ret = spss_parse_dt(np);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    match ((firmware_type) as i128) {
        100 => '__kf_sw_1: {
            firmware_name = dev_firmware_name;
            break '__kf_sw_1;
        },
        116 => '__kf_sw_1: {
            firmware_name = test_firmware_name;
            break '__kf_sw_1;
        },
        112 => '__kf_sw_1: {
            firmware_name = prod_firmware_name;
            break '__kf_sw_1;
        },
        122 => '__kf_sw_1: {
            firmware_name = none_firmware_name;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013spss_utils [%s]: invalid firmware type %d, sysfs entry not created\n\0".as_ptr()) as *const u8), ((b"spss_probe\0".as_ptr()) as *const u8), firmware_type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    prop = of_find_property(((np) as *const device_node), ((b"qcom,rproc-handle\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
    if (!(!(prop).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rproc = rproc_get_by_phandle(__be32_to_cpup((((*(prop)).value) as *const u32)));
    if (!(!(rproc).is_null())) {
        return ((517 as i32)).wrapping_neg();
    }
    ret = qcom_spss_set_fw_name(rproc, firmware_name);
    if ((ret) < ((0 as i32))) {
        if ((ret) != (((22 as i32)).wrapping_neg())) {
            { {
}
_printk(((b"\x013spss_utils [%s]: fail to set firmware name for remoteproc (%d)\n\0".as_ptr()) as *const u8), ((b"spss_probe\0".as_ptr()) as *const u8), ret) };
        }
        return ((517 as i32)).wrapping_neg();
    }
    rproc_put(rproc);
    spss_utils_dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut spss_utils_device);
    if ((spss_utils_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut spss_utils_device))) {
        return ((12 as i32)).wrapping_neg();
    }
    ret = spss_utils_create_chardev(dev);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = spss_create_sysfs(dev);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    iar_nb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut notifier_block);
    if (!(!(iar_nb).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(iar_nb)).notifier_call = Some(spss_utils_rproc_callback);
    iar_notif_handle = qcom_register_ssr_notifier(((b"spss\0".as_ptr()) as *const u8), iar_nb);
    if IS_ERR_OR_NULL(((iar_notif_handle) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013spss_utils [%s]: register fail for IAR notifier\n\0".as_ptr()) as *const u8), ((b"spss_probe\0".as_ptr()) as *const u8)) };
        kfree(((iar_nb) as *const core::ffi::c_void));
        iar_notif_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        iar_nb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_2; }
            init_completion((((((((&raw mut (spss_events))) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
            (*((((&raw mut (spss_events_signaled))) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (event_lock))) as *mut mutex), ((b"&event_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    is_iar_active = ((0 as i32)) != 0;
    is_ssr_disabled = ((0 as i32)) != 0;
    { {
}
_printk(((b"\x016spss_utils [%s]: Probe completed successfully, [%s].\n\0".as_ptr()) as *const u8), ((b"spss_probe\0".as_ptr()) as *const u8), firmware_name) };
    return (0 as i32);
}

// source line 1287
unsafe extern "C" fn spss_remove(mut pdev: *mut platform_device) {
    spss_utils_destroy_chardev();
    spss_destroy_sysfs(spss_dev);
    if (((!(!(iar_notif_handle).is_null()))) && ((!(!(iar_nb).is_null())))) {
        qcom_unregister_ssr_notifier(iar_notif_handle, iar_nb);
    }
    kfree(((iar_nb) as *const core::ffi::c_void));
    iar_nb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
    kfree(((spss_utils_dev) as *const core::ffi::c_void));
    spss_utils_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spss_utils_device);
    if ((cmac_mem) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        iounmap(((cmac_mem) as *mut core::ffi::c_void));
        cmac_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 1325
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn spss_init() -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = __platform_driver_register((((&raw mut (spss_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"spss_utils\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013spss_utils [%s]: register platform driver failed, ret [%d]\n\0".as_ptr()) as *const u8), ((b"spss_init\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 1337
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn spss_exit() {
    platform_driver_unregister((((&raw mut (spss_driver))) as *mut platform_driver));
}

