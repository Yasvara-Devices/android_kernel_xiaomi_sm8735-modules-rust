// ===========================================================================
// LAYER 1: Module Core Logic — msm_rng
// Source: qcom/opensource/securemsm-kernel/qrng/msm_rng.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut msm_rng_device_info: msm_rng_device = unsafe { core::mem::zeroed() };
    pub static mut msm_rng_dev_cached: *mut msm_rng_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_rng_device);
    pub static mut cached_rng_lock: mutex = unsafe { core::mem::zeroed() };
    pub static mut msm_rng: hwrng = unsafe { { let mut __init: hwrng = core::mem::zeroed();
__init.name = ((b"msm_rng\0".as_ptr()) as *const u8);
__init.read = Some(msm_rng_read);
__init.quality = (((1024 as i32)) as u16);
__init } };
    pub static msm_rng_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.unlocked_ioctl = Some(msm_rng_ioctl);
__init } };
    pub static mut msm_rng_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut msm_rng_cdev: cdev = unsafe { core::mem::zeroed() };
    pub static mut rng_algs: [rng_alg; 1] = unsafe { { let mut __init: [rng_alg; 1] = core::mem::zeroed();
__init[0].generate = Some(qrng_get_random);
__init[0].seed = Some(qrng_reset);
__init[0].seedsize = (0 as u32);
__init[0].base.cra_name[0] = 113u8;
__init[0].base.cra_name[1] = 114u8;
__init[0].base.cra_name[2] = 110u8;
__init[0].base.cra_name[3] = 103u8;
__init[0].base.cra_driver_name[0] = 102u8;
__init[0].base.cra_driver_name[1] = 105u8;
__init[0].base.cra_driver_name[2] = 112u8;
__init[0].base.cra_driver_name[3] = 115u8;
__init[0].base.cra_driver_name[4] = 95u8;
__init[0].base.cra_driver_name[5] = 104u8;
__init[0].base.cra_driver_name[6] = 119u8;
__init[0].base.cra_driver_name[7] = 95u8;
__init[0].base.cra_driver_name[8] = 113u8;
__init[0].base.cra_driver_name[9] = 114u8;
__init[0].base.cra_driver_name[10] = 110u8;
__init[0].base.cra_driver_name[11] = 103u8;
__init[0].base.cra_priority = (300 as i32);
__init[0].base.cra_ctxsize = (0 as u32);
__init[0].base.cra_module = (((&raw mut (__this_module))) as *mut module);
__init } };
    pub static qrng_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 114u8;
__init[0].compatible[10] = 110u8;
__init[0].compatible[11] = 103u8;
__init } };
    pub static msm_rng_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(msm_rng_suspend);
__init.resume = Some(msm_rng_resume);
__init.freeze = Some(msm_rng_suspend);
__init.thaw = Some(msm_rng_resume);
__init.poweroff = Some(msm_rng_suspend);
__init.restore = Some(msm_rng_resume);
__init } };
    pub static mut rng_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_rng_probe);
__init.remove = Some(msm_rng_remove);
__init.driver.name = ((b"msm_rng\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (qrng_match))) as *const of_device_id);
__init.driver.pm = (((&raw const (msm_rng_pm_ops))) as *const dev_pm_ops);
__init } };
}
use __globals::msm_rng_device_info;
use __globals::msm_rng_dev_cached;
use __globals::cached_rng_lock;
use __globals::msm_rng;
use __globals::msm_rng_fops;
use __globals::msm_rng_class;
use __globals::msm_rng_cdev;
use __globals::rng_algs;
use __globals::qrng_match;
use __globals::msm_rng_pm_ops;
use __globals::rng_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, msm_rng_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_rng_exit");

// source line 61
unsafe extern "C" fn msm_rng_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i64 = (0 as i64);
    match ((cmd) as i128) {
        65537 => '__kf_sw_1: {
            (0 as i32);
            ret = ((icc_set_bw((msm_rng_device_info).icc_path, (0 as u32), (0 as u32))) as i64);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013failed qrng_reset_bus_bw, ret = %ld\n\0".as_ptr()) as *const u8), ret) };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013Unsupported IOCTL call\n\0".as_ptr()) as *const u8)) };
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 86
unsafe extern "C" fn msm_rng_direct_read(mut msm_rng_dev: *mut msm_rng_device, mut data: *mut core::ffi::c_void, mut max: u64) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut currsize: u64 = 0 as u64;
    let mut val: u32 = 0 as u32;
    let mut retdata: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    let mut failed: i32 = 0 as i32;
    '__lbl_bus_err: {
        '__lbl_err: {
            currsize = (0 as u64);
            val = (0 as u32);
            retdata = ((data) as *mut u32);
            failed = (0 as i32);
            pdev = (*(msm_rng_dev)).pdev;
            base = (*(msm_rng_dev)).base;
            if ((max) < ((((4 as i32)) as u64))) {
                return (0 as i32);
            }
            mutex_lock((((&raw mut (*(msm_rng_dev)).rng_lock)) as *mut mutex));
            if !((*(msm_rng_dev)).icc_path).is_null() {
                ret = icc_set_bw((*(msm_rng_dev)).icc_path, (0 as u32), (((300000 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013bus_scale_client_update_req failed\n\0".as_ptr()) as *const u8)) };
                    break '__lbl_bus_err;
                }
            }
            if ((!((*(msm_rng_dev)).prng_clk).is_null()) && ((!((*(msm_rng_dev)).suspended)))) {
                ret = clk_prepare_enable((*(msm_rng_dev)).prng_clk);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013failed to enable prng clock\n\0".as_ptr()) as *const u8)) };
                    break '__lbl_err;
                }
            }
            '__kf_loop_1: loop {
                '__kf_dw_1: {
                    if (!((((readl_relaxed((((((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((((1 as i32)) as u32)))) != 0)) {
                        if (({ let __old = failed; let __nv = (__old).wrapping_add(1); failed = __nv; __old }) == ((5 as i32))) {
                            if ((currsize) == ((0 as u64))) {
                                { {
}
_printk(((b"\x013Data not available\n\0".as_ptr()) as *const u8)) };
                            }
                            break '__kf_loop_1;
                        }
                        udelay((((440 as i32)) as u64));
                    } else {
                        val = readl_relaxed((((((base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                        (*({ let __old = retdata; let __nv = (__old).wrapping_offset(1); retdata = __nv; __old })) = val;
                        { let __old = currsize; let __nv = __old.wrapping_add((((4 as i32)) as u64)); currsize = __nv; __nv };
                        if ((((max).wrapping_sub(currsize))) < ((((4 as i32)) as u64))) {
                            break '__kf_loop_1;
                        }
                    }
                }
                if !(((((currsize) < (max))) && ((!((*(msm_rng_dev)).suspended))))) { break '__kf_loop_1; }
            }
            if !((*(msm_rng_dev)).prng_clk).is_null() {
                clk_disable_unprepare((*(msm_rng_dev)).prng_clk);
            }
        } // label: err
        if !((*(msm_rng_dev)).icc_path).is_null() {
            ret = icc_set_bw((*(msm_rng_dev)).icc_path, (0 as u32), (0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013bus_scale_client_update_req failed\n\0".as_ptr()) as *const u8)) };
            }
        }
    } // label: bus_err
    mutex_unlock((((&raw mut (*(msm_rng_dev)).rng_lock)) as *mut mutex));
    val = (0 as u32);
    return ((currsize) as i32);
    0 as i32
}

// source line 162
unsafe extern "C" fn msm_rng_read(mut rng: *mut hwrng, mut data: *mut core::ffi::c_void, mut max: u64, mut wait: bool) -> i32 {
    let mut msm_rng_dev: *mut msm_rng_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_rng_device);
    let mut rv: i32 = (0 as i32);
    msm_rng_dev = (((*(rng)).r#priv) as *mut msm_rng_device);
    if (!((*(msm_rng_dev)).suspended)) {
        rv = msm_rng_direct_read(msm_rng_dev, data, max);
    }
    return rv;
}

// source line 181
unsafe extern "C" fn msm_rng_enable_hw(mut msm_rng_dev: *mut msm_rng_device) -> i32 {
    let mut val: u64 = (0 as u64);
    let mut reg_val: u64 = (0 as u64);
    let mut ret: i32 = (0 as i32);
    if !((*(msm_rng_dev)).icc_path).is_null() {
        ret = icc_set_bw((*(msm_rng_dev)).icc_path, (0 as u32), (((30000 as i32)) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013bus_scale_client_update_req failed\n\0".as_ptr()) as *const u8)) };
        }
    }
    if !((*(msm_rng_dev)).prng_clk).is_null() {
        ret = clk_prepare_enable((*(msm_rng_dev)).prng_clk);
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*((*(msm_rng_dev)).pdev)).dev)) as *mut device)) as *const device), ((b"failed to enable clock in probe\n\0".as_ptr()) as *const u8));
 };
            return ((1 as i32)).wrapping_neg();
        }
    }
    val = ((((readl_relaxed(((((((*(msm_rng_dev)).base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((((2 as i32)) as u32)))) as u64);
    if ((val) != ((((2 as i32)) as u64))) {
        val = ((readl_relaxed(((((((*(msm_rng_dev)).base) as *mut u8).wrapping_offset(((256 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) as u64);
        { let __old = val; let __nv = (__old & ((((4294901760 as u32)) as u64))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | ((((56797 as i32)) as u64))); val = __nv; __nv };
        writel_relaxed(((val) as u32), ((((((*(msm_rng_dev)).base) as *mut u8).wrapping_offset(((256 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        reg_val = ((((readl_relaxed(((((((*(msm_rng_dev)).base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((4294967293 as u32)))) as u64);
        { let __old = reg_val; let __nv = (__old | ((((2 as i32)) as u64))); reg_val = __nv; __nv };
        writel_relaxed(((reg_val) as u32), ((((((*(msm_rng_dev)).base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
    }
    if !((*(msm_rng_dev)).prng_clk).is_null() {
        clk_disable_unprepare((*(msm_rng_dev)).prng_clk);
    }
    if !((*(msm_rng_dev)).icc_path).is_null() {
        ret = icc_set_bw((*(msm_rng_dev)).icc_path, (0 as u32), (0 as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013bus_scale_client_update_req failed\n\0".as_ptr()) as *const u8)) };
        }
    }
    return (0 as i32);
}

// source line 243
unsafe extern "C" fn msm_rng_probe(mut pdev: *mut platform_device) -> i32 {
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut msm_rng_dev: *mut msm_rng_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_rng_device);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut configure_qrng: bool = false;
    let mut error: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err_exit: {
        '__lbl_err_iomap: {
            '__lbl_err_clk_get: {
                '__lbl_err_icc_get: {
                    '__lbl_err_reg_hwrng: {
                        '__lbl_err_reg_chrdev: {
                            '__lbl_err_create_cls: {
                                '__lbl_err_create_dev: {
                                    msm_rng_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_rng_device);
                                    base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                    configure_qrng = ((1 as i32)) != 0;
                                    error = (0 as i32);
                                    res = platform_get_resource(pdev, (((512 as i32)) as u32), (0 as u32));
                                    if ((res) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut resource))) {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"invalid address\n\0".as_ptr()) as *const u8));
 };
                                        error = ((14 as i32)).wrapping_neg();
                                        break '__lbl_err_exit;
                                    }
                                    msm_rng_dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_rng_device);
                                    if (!(!(msm_rng_dev).is_null())) {
                                        error = ((12 as i32)).wrapping_neg();
                                        break '__lbl_err_exit;
                                    }
                                    base = __ioremap_prot((*(res)).start, resource_size(((res) as *const resource)), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                                    if (!(!(base).is_null())) {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"ioremap failed\n\0".as_ptr()) as *const u8));
 };
                                        error = ((12 as i32)).wrapping_neg();
                                        break '__lbl_err_iomap;
                                    }
                                    (*(msm_rng_dev)).base = base;
                                    if !(((*(pdev)).dev).of_node).is_null() {
                                        if of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,no-clock-support\0".as_ptr()) as *const u8)) {
                                            (*(msm_rng_dev)).prng_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                        } else {
                                            (*(msm_rng_dev)).prng_clk = clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"km_clk_src\0".as_ptr()) as *const u8));
                                        }
                                    }
                                    if __kforge_is_err((((*(msm_rng_dev)).prng_clk) as *const core::ffi::c_void)) {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"failed to register clock source\n\0".as_ptr()) as *const u8));
 };
                                        error = ((19 as i32)).wrapping_neg();
                                        break '__lbl_err_clk_get;
                                    }
                                    (*(msm_rng_dev)).pdev = pdev;
                                    platform_set_drvdata(pdev, ((msm_rng_dev) as *mut core::ffi::c_void));
                                    if !(((*(pdev)).dev).of_node).is_null() {
                                        (*(msm_rng_dev)).icc_path = of_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"data_path\0".as_ptr()) as *const u8));
                                        (msm_rng_device_info).icc_path = (*(msm_rng_dev)).icc_path;
                                        if __kforge_is_err((((*(msm_rng_dev)).icc_path) as *const core::ffi::c_void)) {
                                            error = ((__kforge_ptr_err((((*(msm_rng_dev)).icc_path) as *const core::ffi::c_void))) as i32);
                                            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"get icc path err %d\n\0".as_ptr()) as *const u8), error);
 };
                                            break '__lbl_err_icc_get;
                                        }
                                    }
                                    if ((!(((*(pdev)).dev).of_node).is_null()) && ((((of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,no-qrng-config\0".as_ptr()) as *const u8))) as i32)) != 0)) {
                                        configure_qrng = ((0 as i32)) != 0;
                                    }
                                    if configure_qrng {
                                        error = msm_rng_enable_hw(msm_rng_dev);
                                        if (error) != 0 {
                                            break '__lbl_err_icc_get;
                                        }
                                    }
                                    {
                                        __mutex_init((((&raw mut (*(msm_rng_dev)).rng_lock)) as *mut mutex), ((b"&msm_rng_dev->rng_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                    }
                                    {
                                        __mutex_init((((&raw mut (cached_rng_lock))) as *mut mutex), ((b"&cached_rng_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                                    }
                                    (msm_rng).r#priv = ((msm_rng_dev) as u64);
                                    error = hwrng_register((((&raw mut (msm_rng))) as *mut hwrng));
                                    if (error) != 0 {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"failed to register hwrng\n\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_err_reg_hwrng;
                                    }
                                    error = register_chrdev((((256 as i32)) as u32), ((b"msm_rng\0".as_ptr()) as *const u8), (((&raw const (msm_rng_fops))) as *const file_operations));
                                    if (error) != 0 {
                                        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"failed to register chrdev\n\0".as_ptr()) as *const u8));
 };
                                        break '__lbl_err_reg_chrdev;
                                    }
                                    msm_rng_class = class_create(((b"msm-rng\0".as_ptr()) as *const u8));
                                    if __kforge_is_err(((msm_rng_class) as *const core::ffi::c_void)) {
                                        { {
}
_printk(((b"\x013class_create failed\n\0".as_ptr()) as *const u8)) };
                                        error = ((__kforge_ptr_err(((msm_rng_class) as *const core::ffi::c_void))) as i32);
                                        break '__lbl_err_create_cls;
                                    }
                                    dev = device_create(((msm_rng_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (268435456 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"msm-rng\0".as_ptr()) as *const u8));
                                    if __kforge_is_err(((dev) as *const core::ffi::c_void)) {
                                        { {
}
_printk(((b"\x013Device create failed\n\0".as_ptr()) as *const u8)) };
                                        error = ((__kforge_ptr_err(((dev) as *const core::ffi::c_void))) as i32);
                                        break '__lbl_err_create_dev;
                                    }
                                    cdev_init((((&raw mut (msm_rng_cdev))) as *mut cdev), (((&raw const (msm_rng_fops))) as *const file_operations));
                                    msm_rng_dev_cached = msm_rng_dev;
                                    return error;
                                } // label: err_create_dev
                                class_destroy(((msm_rng_class) as *const class));
                            } // label: err_create_cls
                            unregister_chrdev((((256 as i32)) as u32), ((b"msm_rng\0".as_ptr()) as *const u8));
                        } // label: err_reg_chrdev
                        hwrng_unregister((((&raw mut (msm_rng))) as *mut hwrng));
                    } // label: err_reg_hwrng
                    if !((*(msm_rng_dev)).icc_path).is_null() {
                        icc_put((*(msm_rng_dev)).icc_path);
                    }
                } // label: err_icc_get
                if !((*(msm_rng_dev)).prng_clk).is_null() {
                    clk_put((*(msm_rng_dev)).prng_clk);
                }
            } // label: err_clk_get
            iounmap((((*(msm_rng_dev)).base) as *mut core::ffi::c_void));
        } // label: err_iomap
        kfree_sensitive(((msm_rng_dev) as *const core::ffi::c_void));
    } // label: err_exit
    return error;
    0 as i32
}

// source line 373
unsafe extern "C" fn msm_rng_remove(mut pdev: *mut platform_device) {
    let mut msm_rng_dev: *mut msm_rng_device = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_rng_device);
    cdev_del((((&raw mut (msm_rng_cdev))) as *mut cdev));
    device_destroy(((msm_rng_class) as *const class), (268435456 as u32));
    class_destroy(((msm_rng_class) as *const class));
    unregister_chrdev((((256 as i32)) as u32), ((b"msm_rng\0".as_ptr()) as *const u8));
    hwrng_unregister((((&raw mut (msm_rng))) as *mut hwrng));
    if !((*(msm_rng_dev)).prng_clk).is_null() {
        clk_put((*(msm_rng_dev)).prng_clk);
    }
    iounmap((((*(msm_rng_dev)).base) as *mut core::ffi::c_void));
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if !((*(msm_rng_dev)).icc_path).is_null() {
        icc_put((*(msm_rng_dev)).icc_path);
    }
    kfree_sensitive(((msm_rng_dev) as *const core::ffi::c_void));
    msm_rng_dev_cached = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_rng_device);
}

// source line 393
unsafe extern "C" fn qrng_get_random(mut tfm: *mut crypto_rng, mut src: *const u8, mut slen: u32, mut rdata: *mut u8, mut dlen: u32) -> i32 {
    let mut sizeread: i32 = 0 as i32;
    let mut rv: i32 = 0 as i32;
    '__lbl_err_exit: {
        sizeread = (0 as i32);
        rv = ((14 as i32)).wrapping_neg();
        if (!(!(msm_rng_dev_cached).is_null())) {
            { {
}
_printk(((b"\x013%s: msm_rng_dev is not initialized\n\0".as_ptr()) as *const u8), ((b"qrng_get_random\0".as_ptr()) as *const u8)) };
            rv = ((19 as i32)).wrapping_neg();
            break '__lbl_err_exit;
        }
        if (!(!(rdata).is_null())) {
            { {
}
_printk(((b"\x013%s: data buffer is null\n\0".as_ptr()) as *const u8), ((b"qrng_get_random\0".as_ptr()) as *const u8)) };
            rv = ((22 as i32)).wrapping_neg();
            break '__lbl_err_exit;
        }
        if (((signal_pending(get_current())) != 0) || ((mutex_lock_interruptible((((&raw mut (cached_rng_lock))) as *mut mutex))) != 0)) {
            { {
}
_printk(((b"\x013%s: mutex lock interrupted\n\0".as_ptr()) as *const u8), ((b"qrng_get_random\0".as_ptr()) as *const u8)) };
            rv = ((512 as i32)).wrapping_neg();
            break '__lbl_err_exit;
        }
        if (!((*(msm_rng_dev_cached)).suspended)) {
            sizeread = msm_rng_direct_read(msm_rng_dev_cached, ((rdata) as *mut core::ffi::c_void), ((dlen) as u64));
        } else {
            mutex_unlock((((&raw mut (cached_rng_lock))) as *mut mutex));
            { {
}
_printk(((b"\x016%s: device is in suspend. returning -EFAULT\n\0".as_ptr()) as *const u8), ((b"qrng_get_random\0".as_ptr()) as *const u8)) };
            break '__lbl_err_exit;
        }
        if ((((sizeread) as u32)) == (dlen)) {
            rv = (0 as i32);
        }
        mutex_unlock((((&raw mut (cached_rng_lock))) as *mut mutex));
    } // label: err_exit
    return rv;
    0 as i32
}

// source line 436
unsafe extern "C" fn qrng_reset(mut tfm: *mut crypto_rng, mut seed: *const u8, mut slen: u32) -> i32 {
    return (0 as i32);
}

// source line 441
unsafe extern "C" fn msm_rng_suspend(mut dev: *mut device) -> i32 {
    let mut msm_rng_dev: *mut msm_rng_device = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_rng_device);
    (*(msm_rng_dev)).suspended = ((1 as i32)) != 0;
    { {
}
_printk(((b"\x016%s: Suspended MSM RNG driver\n\0".as_ptr()) as *const u8), ((b"msm_rng_suspend\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 451
unsafe extern "C" fn msm_rng_resume(mut dev: *mut device) -> i32 {
    let mut msm_rng_dev: *mut msm_rng_device = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_rng_device);
    (*(msm_rng_dev)).suspended = ((0 as i32)) != 0;
    { {
}
_printk(((b"\x016%s: Resumed MSM RNG driver\n\0".as_ptr()) as *const u8), ((b"msm_rng_resume\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 493
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_rng_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err_exit: {
        msm_rng_dev_cached = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_rng_device);
        ret = __platform_driver_register((((&raw mut (rng_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"qrng_dlkm\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: platform_driver_register error:%d\n\0".as_ptr()) as *const u8), ((b"msm_rng_init\0".as_ptr()) as *const u8), ret) };
            break '__lbl_err_exit;
        }
        ret = crypto_register_rngs((((&raw mut (rng_algs))) as *mut rng_alg), (((1 as u64)) as i32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: crypto_register_algs error:%d\n\0".as_ptr()) as *const u8), ((b"msm_rng_init\0".as_ptr()) as *const u8), ret) };
            break '__lbl_err_exit;
        }
    } // label: err_exit
    return ret;
    0 as i32
}

// source line 517
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn msm_rng_exit() {
    crypto_unregister_rngs((((&raw mut (rng_algs))) as *mut rng_alg), (((1 as u64)) as i32));
    platform_driver_unregister((((&raw mut (rng_driver))) as *mut platform_driver));
}

