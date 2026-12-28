// ===========================================================================
// LAYER 1: Module Core Logic — mi_disp_core
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_disp_core.c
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
    pub static mut g_disp_core: *mut disp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_core);
}
use __globals::g_disp_core;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_cdev_register(mut name: *const u8, mut fops: *const file_operations, mut cdevp: *mut *mut cdev) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev_id: u32 = 0 as u32;
    let mut cdev: *mut cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev);
    '__lbl_err_exit: {
        '__lbl_err_chrdev_unreg: {
            '__lbl_err_cdev_del: {
                ret = (0 as i32);
                cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev);
                ret = alloc_chrdev_region((((&raw mut (dev_id))) as *mut u32), (0 as u32), (((1 as i32)) as u32), name);
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013mi_disp_core:[%s:%d] allocate chrdev region failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_cdev_register\0".as_ptr()) as *const u8), (34 as i32), name) };
                    break '__lbl_err_exit;
                }
                cdev = cdev_alloc();
                if (!(!(cdev).is_null())) {
                    { {
}
_printk(((b"\x013mi_disp_core:[%s:%d] cdev alloc failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_cdev_register\0".as_ptr()) as *const u8), (40 as i32), name) };
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_chrdev_unreg;
                }
                (*(cdev)).owner = (*(fops)).owner;
                (*(cdev)).ops = fops;
                kobject_set_name((((&raw mut (*(cdev)).kobj)) as *mut kobject), ((b"%s\0".as_ptr()) as *const u8), name);
                ret = cdev_add(cdev, dev_id, (((1 as i32)) as u32));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013mi_disp_core:[%s:%d] cdev add failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_cdev_register\0".as_ptr()) as *const u8), (51 as i32), name) };
                    break '__lbl_err_cdev_del;
                }
                (0 as i32);
                (*(cdevp)) = cdev;
                return (0 as i32);
            } // label: err_cdev_del
            cdev_del(cdev);
            cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev);
        } // label: err_chrdev_unreg
        unregister_chrdev_region(dev_id, (((1 as i32)) as u32));
    } // label: err_exit
    return ret;
    0 as i32
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_cdev_unregister(mut cdev: *mut cdev) {
    unregister_chrdev_region((*(cdev)).dev, (((1 as i32)) as u32));
    cdev_del(cdev);
    cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev);
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_class_device_register(mut dev: *mut device) -> i32 {
    if (((!(!(g_disp_core).is_null()))) || ((((__kforge_is_err((((*(g_disp_core)).class) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((2 as i32)).wrapping_neg();
    }
    (*(dev)).class = (((*(g_disp_core)).class) as *const class);
    return device_register(dev);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_class_device_unregister(mut dev: *mut device) {
    device_unregister(dev);
    return;
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_get_disp_core() -> *mut disp_core {
    let mut ret: i32 = (0 as i32);
    if (!(!(g_disp_core).is_null())) {
        ret = mi_disp_core_init();
        if ((ret) < ((0 as i32))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_core);
        }
    }
    return g_disp_core;
}

// source line 103
unsafe extern "C" fn mi_disp_devnode(mut dev: *const device, mut mode: *mut u16) -> *mut u8 {
    return kasprintf((3264 as u32), ((b"%s/%s\0".as_ptr()) as *const u8), ((b"mi_display\0".as_ptr()) as *mut u8), dev_name(dev));
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_core_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut disp_core: *mut disp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_core);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_exit: {
        '__lbl_err_free_mem: {
            '__lbl_err_class_destroy: {
                '__lbl_err_procfs_remove: {
                    ret = (0 as i32);
                    disp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_core);
                    if !(g_disp_core).is_null() {
                        (0 as i32);
                        return (0 as i32);
                    }
                    disp_core = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_core);
                    if (!(!(disp_core).is_null())) {
                        { {
}
_printk(((b"\x013mi_disp_core:[%s:%d] can not allocate memory\n\0".as_ptr()) as *const u8), ((b"mi_disp_core_init\0".as_ptr()) as *const u8), (120 as i32)) };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err_exit;
                    }
                    (*(disp_core)).class = class_create(((b"mi_display\0".as_ptr()) as *const u8));
                    if __kforge_is_err((((*(disp_core)).class) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013mi_disp_core:[%s:%d] class_create failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_core_init\0".as_ptr()) as *const u8), (127 as i32), ((b"mi_display\0".as_ptr()) as *mut u8)) };
                        ret = ((__kforge_ptr_err((((*(disp_core)).class) as *const core::ffi::c_void))) as i32);
                        break '__lbl_err_free_mem;
                    }
                    (*((*(disp_core)).class)).devnode = Some(mi_disp_devnode);
                    (*(disp_core)).procfs_dir = proc_mkdir(((b"mi_display\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
                    if (!(!((*(disp_core)).procfs_dir).is_null())) {
                        { {
}
_printk(((b"\x013mi_disp_core:[%s:%d] proc_mkdir failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_core_init\0".as_ptr()) as *const u8), (135 as i32), ((b"mi_display\0".as_ptr()) as *mut u8)) };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err_class_destroy;
                    }
                    (*(disp_core)).debugfs_dir = debugfs_create_dir(((b"mi_display\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
                    if (!(!((*(disp_core)).debugfs_dir).is_null())) {
                        { {
}
_printk(((b"\x013mi_disp_core:[%s:%d] debugfs_create_dir failed for %s\n\0".as_ptr()) as *const u8), ((b"mi_disp_core_init\0".as_ptr()) as *const u8), (144 as i32), ((b"mi_display\0".as_ptr()) as *mut u8)) };
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_err_procfs_remove;
                    }
                    g_disp_core = disp_core;
                    (0 as i32);
                    return (0 as i32);
                } // label: err_procfs_remove
                remove_proc_entry(((b"mi_display\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
            } // label: err_class_destroy
            class_destroy((((*(disp_core)).class) as *const class));
        } // label: err_free_mem
        kfree(((disp_core) as *const core::ffi::c_void));
    } // label: err_exit
    return ret;
    0 as i32
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_disp_core_deinit() {
    if (!(!(g_disp_core).is_null())) {
        return;
    }
    debugfs_remove((*(g_disp_core)).debugfs_dir);
    remove_proc_entry(((b"mi_display\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
    class_destroy((((*(g_disp_core)).class) as *const class));
    kfree(((g_disp_core) as *const core::ffi::c_void));
    g_disp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_core);
}

