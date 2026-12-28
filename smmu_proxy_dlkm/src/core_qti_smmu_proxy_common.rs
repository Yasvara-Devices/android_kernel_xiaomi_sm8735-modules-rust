// ===========================================================================
// LAYER 1: Module Core Logic — qti_smmu_proxy_common
// Source: qcom/opensource/securemsm-kernel/smmu-proxy/qti-smmu-proxy-common.c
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
    pub static mut smmu_proxy_dev_no: u32 = 0 as u32;
    pub static mut smmu_proxy_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut smmu_proxy_char_dev: cdev = unsafe { core::mem::zeroed() };
    pub static mut cached_csf_version: csf_version = unsafe { core::mem::zeroed() };
}
use __globals::smmu_proxy_dev_no;
use __globals::smmu_proxy_class;
use __globals::smmu_proxy_char_dev;
use __globals::cached_csf_version;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_smmu_proxy_get_csf_version: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad smmu_proxy_get_csf_version ; .previous");

// source line 21
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smmu_proxy_get_csf_version(mut csf_version: *mut csf_version) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut client_env: Object = { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init };
    let mut sc_object: Object = core::mem::zeroed::<Object>();
    if (((cached_csf_version).arch_ver) != ((0 as u32))) {
        (*(csf_version)).arch_ver = (cached_csf_version).arch_ver;
        (*(csf_version)).max_ver = (cached_csf_version).max_ver;
        (*(csf_version)).min_ver = (cached_csf_version).min_ver;
        return (0 as i32);
    }
    ret = get_client_env_object((((&raw mut (client_env))) as *mut Object));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: Failed to get env object rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_get_csf_version\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    ret = IClientEnv_open(client_env, (((283 as i32)) as u32), (((&raw mut (sc_object))) as *mut Object));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: Failed to get seccam object rc: %d\n\0".as_ptr()) as *const u8), ((b"smmu_proxy_get_csf_version\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    ret = ITrustedCameraDriver_getVersion(sc_object, (((&raw mut (*(csf_version)).arch_ver)) as *mut u32), (((&raw mut (*(csf_version)).max_ver)) as *mut u32), (((&raw mut (*(csf_version)).min_ver)) as *mut u32));
    Object_release(sc_object);
    Object_release(client_env);
    (cached_csf_version).min_ver = (*(csf_version)).min_ver;
    (cached_csf_version).max_ver = (*(csf_version)).max_ver;
    (cached_csf_version).arch_ver = (*(csf_version)).arch_ver;
    return ret;
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn smmu_proxy_create_dev(mut fops: *const file_operations) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut class_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    '__lbl_err_class_create: {
        '__lbl_err_cdev_add: {
            '__lbl_err_dev_create: {
                ret = alloc_chrdev_region((((&raw mut (smmu_proxy_dev_no))) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"qti-smmu-proxy\0".as_ptr()) as *const u8));
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
                smmu_proxy_class = class_create(((b"qti-smmu-proxy\0".as_ptr()) as *const u8));
                if __kforge_is_err(((smmu_proxy_class) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err(((smmu_proxy_class) as *const core::ffi::c_void))) as i32);
                    break '__lbl_err_class_create;
                }
                cdev_init((((&raw mut (smmu_proxy_char_dev))) as *mut cdev), fops);
                ret = cdev_add((((&raw mut (smmu_proxy_char_dev))) as *mut cdev), smmu_proxy_dev_no, (((1 as i32)) as u32));
                if ((ret) < ((0 as i32))) {
                    break '__lbl_err_cdev_add;
                }
                class_dev = device_create(((smmu_proxy_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), smmu_proxy_dev_no, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"qti-smmu-proxy\0".as_ptr()) as *const u8));
                if __kforge_is_err(((class_dev) as *const core::ffi::c_void)) {
                    ret = ((__kforge_ptr_err(((class_dev) as *const core::ffi::c_void))) as i32);
                    break '__lbl_err_dev_create;
                }
                return (0 as i32);
            } // label: err_dev_create
            cdev_del((((&raw mut (smmu_proxy_char_dev))) as *mut cdev));
        } // label: err_cdev_add
        class_destroy(((smmu_proxy_class) as *const class));
    } // label: err_class_create
    unregister_chrdev_region(smmu_proxy_dev_no, (((1 as i32)) as u32));
    return ret;
    0 as i32
}

