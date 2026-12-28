// ===========================================================================
// LAYER 1: Module Core Logic — adsp_loader
// Source: qcom/opensource/audio-kernel/dsp/adsp-loader.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut adsp_boot_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"boot\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(adsp_boot_store);
__init } };
    pub static mut adsp_ssr_attribute: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"ssr\0".as_ptr()) as *const u8);
__init.attr.mode = (((144 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>::None);
__init.store = Some(adsp_ssr_store);
__init } };
    pub static mut attrs: [*mut attribute; 3] = unsafe { { let mut __init: [*mut attribute; 3] = core::mem::zeroed();
__init[0] = (((&raw mut (adsp_boot_attribute).attr)) as *mut attribute);
__init[1] = (((&raw mut (adsp_ssr_attribute).attr)) as *mut attribute);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut adsp_ldr_work: work_struct = unsafe { core::mem::zeroed() };
    pub static mut adsp_private: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static adsp_loader_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 97u8;
__init[0].compatible[6] = 100u8;
__init[0].compatible[7] = 115u8;
__init[0].compatible[8] = 112u8;
__init[0].compatible[9] = 45u8;
__init[0].compatible[10] = 108u8;
__init[0].compatible[11] = 111u8;
__init[0].compatible[12] = 97u8;
__init[0].compatible[13] = 100u8;
__init[0].compatible[14] = 101u8;
__init[0].compatible[15] = 114u8;
__init } };
    pub static mut adsp_loader_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"adsp-loader\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (adsp_loader_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(adsp_loader_probe);
__init.remove = Some(adsp_loader_remove);
__init } };
}
use __globals::adsp_boot_attribute;
use __globals::adsp_ssr_attribute;
use __globals::attrs;
use __globals::adsp_ldr_work;
use __globals::adsp_private;
use __globals::adsp_loader_dt_match;
use __globals::adsp_loader_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_adsp_loader_dlkm__of__adsp_loader_dt_match\n.set __mod_device_table__kmod_adsp_loader_dlkm__of__adsp_loader_dt_match, adsp_loader_dt_match\n.type __mod_device_table__kmod_adsp_loader_dlkm__of__adsp_loader_dt_match, %object\n.size __mod_device_table__kmod_adsp_loader_dlkm__of__adsp_loader_dt_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, adsp_loader_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, adsp_loader_exit");

// source line 71
unsafe extern "C" fn adsp_load_fw(mut __loc_adsp_ldr_work: *mut work_struct) {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut r#priv: *mut adsp_loader_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_loader_private);
    let mut adsp_dt: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = 0 as i32;
    let mut adsp_state: u32 = 0 as u32;
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut size: i32 = 0 as i32;
    let mut rproc_phandle: u32 = 0 as u32;
    let mut rproc: *mut rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    '__lbl_fail: {
        '__lbl_load_adsp: {
            pdev = adsp_private;
            r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_loader_private);
            adsp_dt = ((b"qcom,adsp-state\0".as_ptr()) as *const u8);
            rc = (0 as i32);
            if (!(!(pdev).is_null())) {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Platform device null\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8));
 };
                break '__lbl_fail;
            }
            if (!(!(((*(pdev)).dev).of_node).is_null())) {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Device tree information missing\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8));
 };
                break '__lbl_fail;
            }
            r#priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut adsp_loader_private);
            if (!(!(r#priv).is_null())) {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b" %s: Private data get failed\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8));
 };
                break '__lbl_fail;
            }
            rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), adsp_dt, (((&raw mut (adsp_state))) as *mut u32));
            if (rc) != 0 {
                { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: ADSP state = %x\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8), adsp_state);
 };
            }
            if (*(r#priv)).ssr_triggered {
                (*(r#priv)).ssr_triggered = ((0 as i32)) != 0;
                if (rc) != 0 {
                    adsp_state = (0 as u32);
                }
            } else {
                if (rc) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: failed to read adsp state\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8));
 };
                    break '__lbl_fail;
                }
            }
            prop = of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,proc-img-to-load\0".as_ptr()) as *const u8), (((&raw mut (size))) as *mut i32));
            if (!(!(prop).is_null())) {
                {  };
                break '__lbl_load_adsp;
            }
            rproc_phandle = __be32_to_cpup((((*(prop)).value) as *const u32));
            (*(r#priv)).pil_h = ((rproc_get_by_phandle(rproc_phandle)) as *mut core::ffi::c_void);
            if (!(!((*(r#priv)).pil_h).is_null())) {
                break '__lbl_fail;
            }
            rproc = (((*(r#priv)).pil_h) as *mut rproc);
            if (!((strcmp((*(rproc)).name, ((b"modem\0".as_ptr()) as *const u8))) != 0)) {
                if ((adsp_state) == ((0 as u32))) {
                    rc = rproc_boot((((*(r#priv)).pil_h) as *mut rproc));
                    if (((((__kforge_is_err((((*(r#priv)).pil_h) as *const core::ffi::c_void))) as i32)) != 0) || ((rc) != 0)) {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: pil get failed,\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8));
 };
                        break '__lbl_fail;
                    }
                } else {
                    if ((adsp_state) == ((((2 as i32)) as u32))) {
                        {  };
                    }
                }
                {  };
            }
        } // label: load_adsp
        {
            adsp_state = ((spf_core_is_apm_ready((10000 as i32))) as u32);
            if ((adsp_state) == ((0 as u32))) {
                if (!(!((*(r#priv)).adsp_fw_name).is_null())) {
                    { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Load default ADSP\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8));
 };
                } else {
                    { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Load ADSP with fw name %s\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8), (*(r#priv)).adsp_fw_name);
 };
                    rc = rproc_set_firmware((((*(r#priv)).pil_h) as *mut rproc), (((*(r#priv)).adsp_fw_name) as *const u8));
                    if (rc) != 0 {
                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: rproc set firmware failed,\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8));
 };
                        break '__lbl_fail;
                    }
                }
                rc = rproc_boot((((*(r#priv)).pil_h) as *mut rproc));
                if (rc) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: pil get failed,\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8));
 };
                    break '__lbl_fail;
                }
            } else {
                if ((adsp_state) == ((((2 as i32)) as u32))) {
                    {  };
                }
            }
            {  };
            return;
        }
    } // label: fail
    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Q6 image loading failed\n\0".as_ptr()) as *const u8), ((b"adsp_load_fw\0".as_ptr()) as *const u8));
 };
}

// source line 185
unsafe extern "C" fn adsp_loader_do(mut pdev: *mut platform_device) {
    schedule_work((((&raw mut (adsp_ldr_work))) as *mut work_struct));
}

// source line 190
unsafe extern "C" fn adsp_ssr_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ssr_command: i32 = (0 as i32);
    let mut adsp_dev: *mut rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    let mut pdev: *mut platform_device = adsp_private;
    let mut r#priv: *mut adsp_loader_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_loader_private);
    {  };
    r#priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut adsp_loader_private);
    if (!(!(r#priv).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((kstrtoint(buf, (((10 as i32)) as u32), (((&raw mut (ssr_command))) as *mut i32))) < ((0 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((ssr_command) != ((1 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    adsp_dev = (((*(r#priv)).pil_h) as *mut rproc);
    if (!(!(adsp_dev).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"requesting for ADSP restart\n\0".as_ptr()) as *const u8));
 };
    (*(r#priv)).ssr_triggered = ((1 as i32)) != 0;
    rproc_shutdown(adsp_dev);
    adsp_loader_do(adsp_private);
    {  };
    return ((count) as i64);
}

// source line 226
unsafe extern "C" fn adsp_boot_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut boot: i32 = (0 as i32);
    if ((sscanf(buf, ((b"%du\0".as_ptr()) as *const u8), (((&raw mut (boot))) as *mut i32))) != ((1 as i32))) {
        { {
}
_printk(((b"\x013%s: failed to read boot info from string\n\0".as_ptr()) as *const u8), ((b"adsp_boot_store\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((boot) == ((1 as i32))) {
        (0 as i32);
        adsp_loader_do(adsp_private);
    } else {
        if ((boot) == ((0 as i32))) {
            (0 as i32);
            adsp_loader_unload(adsp_private);
        }
    }
    return ((count) as i64);
}

// source line 248
unsafe extern "C" fn adsp_loader_unload(mut pdev: *mut platform_device) {
    let mut r#priv: *mut adsp_loader_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_loader_private);
    r#priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut adsp_loader_private);
    if (!(!(r#priv).is_null())) {
        return;
    }
    if !((*(r#priv)).pil_h).is_null() {
        rproc_shutdown((((*(r#priv)).pil_h) as *mut rproc));
    }
}

// source line 262
unsafe extern "C" fn adsp_loader_init_sysfs(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut r#priv: *mut adsp_loader_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_loader_private);
    '__lbl_error_return: {
        ret = ((22 as i32)).wrapping_neg();
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_loader_private);
        adsp_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
        r#priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (40u64), (3264 as u32))) as *mut adsp_loader_private);
        if (!(!(r#priv).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            return ret;
        }
        platform_set_drvdata(pdev, ((r#priv) as *mut core::ffi::c_void));
        (*(r#priv)).pil_h = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(r#priv)).boot_adsp_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
        (*(r#priv)).ssr_triggered = ((0 as i32)) != 0;
        (*(r#priv)).attr_group = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (48u64), (3264 as u32))) as *mut attribute_group);
        if (!(!((*(r#priv)).attr_group).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_error_return;
        }
        (*((*(r#priv)).attr_group)).attrs = (((&raw mut (attrs))) as *mut *mut attribute);
        (*(r#priv)).boot_adsp_obj = kobject_create_and_add(((b"boot_adsp\0".as_ptr()) as *const u8), kernel_kobj);
        if (!(!((*(r#priv)).boot_adsp_obj).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: sysfs create and add failed\n\0".as_ptr()) as *const u8), ((b"adsp_loader_init_sysfs\0".as_ptr()) as *const u8));
 };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_error_return;
        }
        ret = sysfs_create_group((*(r#priv)).boot_adsp_obj, (((*(r#priv)).attr_group) as *const attribute_group));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: sysfs create group failed %d\n\0".as_ptr()) as *const u8), ((b"adsp_loader_init_sysfs\0".as_ptr()) as *const u8), ret);
 };
            break '__lbl_error_return;
        }
        adsp_private = pdev;
        return (0 as i32);
    } // label: error_return
    if !((*(r#priv)).boot_adsp_obj).is_null() {
        kobject_del((*(r#priv)).boot_adsp_obj);
        (*(r#priv)).boot_adsp_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    }
    return ret;
    0 as i32
}

// source line 318
unsafe extern "C" fn adsp_loader_remove(mut pdev: *mut platform_device) {
    let mut r#priv: *mut adsp_loader_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_loader_private);
    r#priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut adsp_loader_private);
    if (!(!(r#priv).is_null())) {
        return;
    }
    if !((*(r#priv)).pil_h).is_null() {
        rproc_shutdown((((*(r#priv)).pil_h) as *mut rproc));
        (*(r#priv)).pil_h = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    if !((*(r#priv)).boot_adsp_obj).is_null() {
        sysfs_remove_group((*(r#priv)).boot_adsp_obj, (((*(r#priv)).attr_group) as *const attribute_group));
        kobject_del((*(r#priv)).boot_adsp_obj);
        (*(r#priv)).boot_adsp_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    }
}

// source line 340
unsafe extern "C" fn adsp_loader_probe(mut pdev: *mut platform_device) -> i32 {
    let mut r#priv: *mut adsp_loader_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_loader_private);
    let mut cell: *mut nvmem_cell = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nvmem_cell);
    let mut len: u64 = 0 as u64;
    let mut buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut adsp_fw_name_array: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut adsp_fw_cnt: i32 = 0 as i32;
    let mut adsp_fw_bit_values: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut fw_name_size: i32 = 0 as i32;
    let mut adsp_var_idx: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut adsp_fuse_not_supported: u32 = 0 as u32;
    let mut adsp_fw_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut size: i32 = 0 as i32;
    let mut rproc_phandle: u32 = 0 as u32;
    let mut adsp: *mut rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_wqueue: {
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adsp_loader_private);
        adsp_fw_name_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
        adsp_fw_bit_values = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        adsp_var_idx = (0 as u32);
        ret = (0 as i32);
        adsp_fuse_not_supported = (0 as u32);
        prop = of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,rproc-handle\0".as_ptr()) as *const u8), (((&raw mut (size))) as *mut i32));
        if (!(!(prop).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Missing remotproc handle\n\0".as_ptr()) as *const u8));
 };
            return ((519 as i32)).wrapping_neg();
        }
        rproc_phandle = __be32_to_cpup((((*(prop)).value) as *const u32));
        adsp = rproc_get_by_phandle(rproc_phandle);
        if (!(!(adsp).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"fail to get rproc\n\0".as_ptr()) as *const u8));
 };
            return ((517 as i32)).wrapping_neg();
        }
        ret = adsp_loader_init_sysfs(pdev);
        if ((ret) != ((0 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Error in initing sysfs\n\0".as_ptr()) as *const u8), ((b"adsp_loader_probe\0".as_ptr()) as *const u8));
 };
            rproc_put(adsp);
            return ret;
        }
        r#priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut adsp_loader_private);
        (*(r#priv)).pil_h = ((adsp) as *mut core::ffi::c_void);
        cell = nvmem_cell_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"adsp_variant\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((cell) as *const core::ffi::c_void)) {
            {  };
            ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"adsp-fuse-not-supported\0".as_ptr()) as *const u8), (((&raw mut (adsp_fuse_not_supported))) as *mut u32));
            if (ret) != 0 {
                {  };
                break '__lbl_wqueue;
            }
            if (adsp_fuse_not_supported) != 0 {
                ret = of_property_read_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"adsp-fw-name\0".as_ptr()) as *const u8), (((&raw mut (adsp_fw_name))) as *mut *const u8));
                if ((ret) < ((0 as i32))) {
                    {  };
                    break '__lbl_wqueue;
                }
                fw_name_size = ((((strlen(adsp_fw_name)).wrapping_add((((1 as i32)) as u64)))) as i32);
                (*(r#priv)).adsp_fw_name = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((fw_name_size) as u64), (3264 as u32))) as *mut u8);
                if (!(!((*(r#priv)).adsp_fw_name).is_null())) {
                    break '__lbl_wqueue;
                }
                sized_strscpy((*(r#priv)).adsp_fw_name, adsp_fw_name, ((fw_name_size) as u64));
            }
            break '__lbl_wqueue;
        }
        buf = ((nvmem_cell_read(cell, (((&raw mut (len))) as *mut u64))) as *mut u32);
        nvmem_cell_put(cell);
        if IS_ERR_OR_NULL(((buf) as *const core::ffi::c_void)) {
            {  };
            break '__lbl_wqueue;
        }
        if ((((len) <= ((0 as u64)))) || (((len) > ((4u64))))) {
            {  };
            kfree(((buf) as *const core::ffi::c_void));
            break '__lbl_wqueue;
        }
        memcpy((((((&raw mut (adsp_var_idx))) as *mut u32)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), len);
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: adsp variant fuse reg value: 0x%x\n\0".as_ptr()) as *const u8), ((b"adsp_loader_probe\0".as_ptr()) as *const u8), adsp_var_idx);
 };
        kfree(((buf) as *const core::ffi::c_void));
        adsp_fw_cnt = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"adsp-fw-names\0".as_ptr()) as *const u8));
        if ((((adsp_fw_cnt) <= ((0 as i32)))) || (((adsp_fw_cnt) > ((4 as i32))))) {
            {  };
            break '__lbl_wqueue;
        }
        adsp_fw_bit_values = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((((adsp_fw_cnt) as u64)).wrapping_mul((4u64))), (3264 as u32))) as *mut u32);
        if (!(!(adsp_fw_bit_values).is_null())) {
            break '__lbl_wqueue;
        }
        ret = of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"adsp-fw-bit-values\0".as_ptr()) as *const u8), adsp_fw_bit_values, ((adsp_fw_cnt) as u64));
        if (ret) != 0 {
            {  };
            break '__lbl_wqueue;
        }
        adsp_fw_name_array = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((((adsp_fw_cnt) as u64)).wrapping_mul((8u64))), (3264 as u32))) as *mut *const u8);
        if (!(!(adsp_fw_name_array).is_null())) {
            break '__lbl_wqueue;
        }
        ret = of_property_read_string_array(((((*(pdev)).dev).of_node) as *const device_node), ((b"adsp-fw-names\0".as_ptr()) as *const u8), adsp_fw_name_array, ((adsp_fw_cnt) as u64));
        if ((ret) < ((0 as i32))) {
            {  };
            break '__lbl_wqueue;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (adsp_fw_cnt))) { break '__kf_loop_1; }
                if (((*(adsp_fw_bit_values).wrapping_offset((i) as isize))) == (adsp_var_idx)) {
                    fw_name_size = ((((strlen((*(adsp_fw_name_array).wrapping_offset((i) as isize)))).wrapping_add((((1 as i32)) as u64)))) as i32);
                    (*(r#priv)).adsp_fw_name = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), ((fw_name_size) as u64), (3264 as u32))) as *mut u8);
                    if (!(!((*(r#priv)).adsp_fw_name).is_null())) {
                        break '__lbl_wqueue;
                    }
                    sized_strscpy((*(r#priv)).adsp_fw_name, (*(adsp_fw_name_array).wrapping_offset((i) as isize)), ((fw_name_size) as u64));
                    break '__kf_loop_1;
                }
            }
        }
    } // label: wqueue
    {
        {
            __init_work((((&raw mut (adsp_ldr_work))) as *mut work_struct), (0 as i32));
            (*((((&raw mut (adsp_ldr_work))) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (adsp_ldr_work))) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (adsp_ldr_work))) as *mut work_struct))).func = Some(adsp_load_fw);
        }
    }
    if !(adsp_fw_bit_values).is_null() {
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((adsp_fw_bit_values) as *const core::ffi::c_void));
    }
    if !(adsp_fw_name_array).is_null() {
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((adsp_fw_name_array) as *const core::ffi::c_void));
    }
    return (0 as i32);
    0 as i32
}

// source line 525
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn adsp_loader_init() -> i32 {
    return __platform_driver_register((((&raw mut (adsp_loader_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"adsp_loader_dlkm\0".as_ptr()) as *const u8));
}

// source line 531
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn adsp_loader_exit() {
    platform_driver_unregister((((&raw mut (adsp_loader_driver))) as *mut platform_driver));
}

