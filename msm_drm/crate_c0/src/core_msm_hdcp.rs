// ===========================================================================
// LAYER 1: Module Core Logic — msm_hdcp
// Source: qcom/opensource/display-drivers/hdcp/msm_hdcp.c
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
    pub static mut dev_attr_tp: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"tp\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(tp_show);
__init.store = Some(tp_store);
__init } };
    pub static mut dev_attr_min_level_change: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"min_level_change\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(min_level_change_store);
__init } };
    pub static mut msm_hdcp_fs_attrs: [*mut attribute; 3] = unsafe { { let mut __init: [*mut attribute; 3] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_tp).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_min_level_change).attr)) as *mut attribute);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut msm_hdcp_fs_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (msm_hdcp_fs_attrs))) as *mut *mut attribute);
__init } };
    pub static msm_hdcp_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(msm_hdcp_open);
__init.release = Some(msm_hdcp_close);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static msm_hdcp_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 104u8;
__init[0].compatible[10] = 100u8;
__init[0].compatible[11] = 99u8;
__init[0].compatible[12] = 112u8;
__init } };
    pub static mut msm_hdcp_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_hdcp_probe);
__init.remove = Some(msm_hdcp_remove);
__init.driver.name = ((b"msm_hdcp\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_hdcp_dt_match))) as *const of_device_id);
__init.driver.pm = (core::ptr::null_mut::<core::ffi::c_void>() as *const dev_pm_ops);
__init } };
}
use __globals::dev_attr_tp;
use __globals::dev_attr_min_level_change;
use __globals::msm_hdcp_fs_attrs;
use __globals::msm_hdcp_fs_attr_group;
use __globals::msm_hdcp_fops;
use __globals::msm_hdcp_dt_match;
use __globals::msm_hdcp_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_msm_drm__of__msm_hdcp_dt_match\n.set __mod_device_table__kmod_msm_drm__of__msm_hdcp_dt_match, msm_hdcp_dt_match\n.type __mod_device_table__kmod_msm_drm__of__msm_hdcp_dt_match, %object\n.size __mod_device_table__kmod_msm_drm__of__msm_hdcp_dt_match, 400");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hdcp_register_cb: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hdcp_register_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hdcp_notify_topology: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hdcp_notify_topology ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_msm_hdcp_cache_repeater_topology: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad msm_hdcp_cache_repeater_topology ; .previous");

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hdcp_register_cb(mut dev: *mut device, mut ctx: *mut core::ffi::c_void, mut cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u8)>) {
    let mut hdcp: *mut msm_hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hdcp);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid device pointer\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_register_cb\0".as_ptr()) as *const u8)) };
        return;
    }
    hdcp = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_hdcp);
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid driver pointer\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_register_cb\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(hdcp)).cb = cb;
    (*(hdcp)).client_ctx = ctx;
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hdcp_notify_topology(mut dev: *mut device) {
    let mut envp: [*mut u8; 4] = core::mem::zeroed::<[*mut u8; 4]>();
    let mut tp: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut ver: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut hdcp: *mut msm_hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hdcp);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid device pointer\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_notify_topology\0".as_ptr()) as *const u8)) };
        return;
    }
    hdcp = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_hdcp);
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid driver pointer\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_notify_topology\0".as_ptr()) as *const u8)) };
        return;
    }
    snprintf((((&raw mut (tp))) as *mut u8), (((16 as i32)) as u64), ((b"%d\0".as_ptr()) as *const u8), (0 as i32));
    snprintf((((&raw mut (ver))) as *mut u8), (((16 as i32)) as u64), ((b"%d\0".as_ptr()) as *const u8), (0 as i32));
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((b"HDCP_MGR_EVENT=MSG_READY\0".as_ptr()) as *mut u8);
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((&raw mut (tp))) as *mut u8);
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((&raw mut (ver))) as *mut u8);
    (*((((&raw mut (envp))) as *mut *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    kobject_uevent_env((((&raw mut (*((*(hdcp)).device)).kobj)) as *mut kobject), (((2 as i32)) as u32), (((&raw mut (envp))) as *mut *mut u8));
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hdcp_cache_repeater_topology(mut dev: *mut device, mut tp: *mut HDCP_V2V1_MSG_TOPOLOGY) {
    let mut hdcp: *mut msm_hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hdcp);
    if (((!(!(dev).is_null()))) || ((!(!(tp).is_null())))) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid input\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_cache_repeater_topology\0".as_ptr()) as *const u8)) };
        return;
    }
    hdcp = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_hdcp);
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid driver pointer\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_cache_repeater_topology\0".as_ptr()) as *const u8)) };
        return;
    }
    memcpy((((((&raw mut (*(hdcp)).cached_tp)) as *mut HDCP_V2V1_MSG_TOPOLOGY)) as *mut core::ffi::c_void), ((tp) as *const core::ffi::c_void), (656u64));
}

// source line 111
unsafe extern "C" fn tp_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i64 = (0 as i64);
    let mut hdcp: *mut msm_hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hdcp);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid device pointer\n\0".as_ptr()) as *const u8), ((b"tp_show\0".as_ptr()) as *const u8)) };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    hdcp = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_hdcp);
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid driver pointer\n\0".as_ptr()) as *const u8), ((b"tp_show\0".as_ptr()) as *const u8)) };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    match (((*(hdcp)).tp_msgid) as i128) {
        0 | 3 => '__kf_sw_1: {
            (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((*(hdcp)).tp_msgid) as u8);
            (*(buf).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u8);
            ret = (((2 as i32)) as i64);
            memcpy((((buf).wrapping_offset(((2 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(hdcp)).cached_tp)) as *mut HDCP_V2V1_MSG_TOPOLOGY)) as *const core::ffi::c_void), (656u64));
            { let __old = ret; let __nv = __old.wrapping_add((((656u64)) as i64)); ret = __nv; __nv };
            (*(hdcp)).tp_msgid = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((((22 as i32)).wrapping_neg()) as i64);
        },
    }
    return ret;
}

// source line 150
unsafe extern "C" fn tp_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut msgid: i32 = (0 as i32);
    let mut ret: i64 = ((count) as i64);
    let mut hdcp: *mut msm_hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hdcp);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid device pointer\n\0".as_ptr()) as *const u8), ((b"tp_store\0".as_ptr()) as *const u8)) };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    hdcp = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_hdcp);
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid driver pointer\n\0".as_ptr()) as *const u8), ((b"tp_store\0".as_ptr()) as *const u8)) };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    msgid = (((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32);
    match ((msgid) as i128) {
        0 | 3 => '__kf_sw_1: {
            (*(hdcp)).tp_msgid = ((msgid) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((((22 as i32)).wrapping_neg()) as i64);
        },
    }
    return ret;
}

// source line 182
unsafe extern "C" fn min_level_change_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut rc: i32 = 0 as i32;
    let mut min_enc_lvl: i32 = 0 as i32;
    let mut ret: i64 = ((count) as i64);
    let mut hdcp: *mut msm_hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hdcp);
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid device pointer\n\0".as_ptr()) as *const u8), ((b"min_level_change_store\0".as_ptr()) as *const u8)) };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    hdcp = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_hdcp);
    if (!(!(hdcp).is_null())) {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: invalid driver pointer\n\0".as_ptr()) as *const u8), ((b"min_level_change_store\0".as_ptr()) as *const u8)) };
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    rc = kstrtoint(buf, (((10 as i32)) as u32), (((&raw mut (min_enc_lvl))) as *mut i32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[msm-hdcp] %s: kstrtoint failed. rc=%d\n\0".as_ptr()) as *const u8), ((b"min_level_change_store\0".as_ptr()) as *const u8), rc) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((*(hdcp)).cb).is_some()) && (!((*(hdcp)).client_ctx).is_null())) {
        (((*(hdcp)).cb).unwrap_unchecked())((*(hdcp)).client_ctx, ((min_enc_lvl) as u8));
    }
    return ret;
}

// source line 227
unsafe extern "C" fn msm_hdcp_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return (0 as i32);
}

// source line 232
unsafe extern "C" fn msm_hdcp_close(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return (0 as i32);
}

// source line 250
unsafe extern "C" fn msm_hdcp_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdcp: *mut msm_hdcp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hdcp);
    '__lbl_error_class_create: {
        '__lbl_error_class_device_create: {
            '__lbl_error_cdev_add: {
                hdcp = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (816u64), (3264 as u32))) as *mut msm_hdcp);
                if (!(!(hdcp).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                (*(hdcp)).pdev = pdev;
                platform_set_drvdata(pdev, ((hdcp) as *mut core::ffi::c_void));
                ret = alloc_chrdev_region((((&raw mut (*(hdcp)).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"msm_hdcp\0".as_ptr()) as *const u8));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[msm-hdcp] %s: alloc_chrdev_region failed ret = %d\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_probe\0".as_ptr()) as *const u8), ret) };
                    return ret;
                }
                (*(hdcp)).class = class_create(((b"hdcp\0".as_ptr()) as *const u8));
                if __kforge_is_err((((*(hdcp)).class) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err((((*(hdcp)).class) as *const core::ffi::c_void))) as i32);
                    { {
}
_printk(((b"\x013[msm-hdcp] %s: couldn't create class rc = %d\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_probe\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_error_class_create;
                }
                (*(hdcp)).device = device_create((((*(hdcp)).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(hdcp)).dev_num, ((hdcp) as *mut core::ffi::c_void), ((b"msm_hdcp\0".as_ptr()) as *const u8));
                if __kforge_is_err((((*(hdcp)).device) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err((((*(hdcp)).device) as *const core::ffi::c_void))) as i32);
                    { {
}
_printk(((b"\x013[msm-hdcp] %s: device_create failed %d\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_probe\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_error_class_device_create;
                }
                cdev_init((((&raw mut (*(hdcp)).cdev)) as *mut cdev), (((&raw const (msm_hdcp_fops))) as *const file_operations));
                ret = cdev_add((((&raw mut (*(hdcp)).cdev)) as *mut cdev), (((((*(hdcp)).dev_num) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32)), (((1 as i32)) as u32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[msm-hdcp] %s: cdev_add failed %d\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_probe\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_error_cdev_add;
                }
                ret = sysfs_create_group((((&raw mut (*((*(hdcp)).device)).kobj)) as *mut kobject), (((((&raw mut (msm_hdcp_fs_attr_group))) as *mut attribute_group)) as *const attribute_group));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[msm-hdcp] %s: unable to register msm_hdcp sysfs nodes\n\0".as_ptr()) as *const u8), ((b"msm_hdcp_probe\0".as_ptr()) as *const u8)) };
                }
                (*(hdcp)).tp_msgid = (((3 as i32)) as u32);
                return (0 as i32);
            } // label: error_cdev_add
            device_destroy((((*(hdcp)).class) as *const class), (*(hdcp)).dev_num);
        } // label: error_class_device_create
        class_destroy((((*(hdcp)).class) as *const class));
    } // label: error_class_create
    unregister_chrdev_region((*(hdcp)).dev_num, (((1 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 312
unsafe extern "C" fn msm_hdcp_remove(mut pdev: *mut platform_device) {
    let mut hdcp: *mut msm_hdcp = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_hdcp);
    if (!(!(hdcp).is_null())) {
        return;
    }
    sysfs_remove_group((((&raw mut (*((*(hdcp)).device)).kobj)) as *mut kobject), (((((&raw mut (msm_hdcp_fs_attr_group))) as *mut attribute_group)) as *const attribute_group));
    cdev_del((((&raw mut (*(hdcp)).cdev)) as *mut cdev));
    device_destroy((((*(hdcp)).class) as *const class), (*(hdcp)).dev_num);
    class_destroy((((*(hdcp)).class) as *const class));
    unregister_chrdev_region((*(hdcp)).dev_num, (((1 as i32)) as u32));
}

// source line 339
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn msm_hdcp_register() {
    __platform_driver_register((((&raw mut (msm_hdcp_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 344
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
pub unsafe extern "C" fn msm_hdcp_unregister() {
    platform_driver_unregister((((&raw mut (msm_hdcp_driver))) as *mut platform_driver));
}

