// ===========================================================================
// LAYER 1: Module Core Logic — cvp
// Source: qcom/opensource/eva-kernel/msm/eva/cvp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_eva_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut cvp_driver: *mut msm_cvp_drv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_drv);
    pub static cvp_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cvp_open);
__init.release = Some(cvp_close);
__init.unlocked_ioctl = Some(cvp_unblocked_ioctl);
__init.compat_ioctl = Some(cvp_compat_ioctl);
__init.poll = Some(cvp_poll);
__init } };
    pub static mut dev_attr_link_name: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"link_name\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(link_name_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_pwr_collapse_delay: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"pwr_collapse_delay\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(pwr_collapse_delay_show);
__init.store = Some(pwr_collapse_delay_store);
__init } };
    pub static mut dev_attr_sku_version: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"sku_version\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(sku_version_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_boot: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"boot\0".as_ptr()) as *const u8);
__init.attr.mode = (((128 as i32)) as u16);
__init.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init.store = Some(boot_store);
__init } };
    pub static mut msm_cvp_core_attrs: [*mut attribute; 5] = unsafe { { let mut __init: [*mut attribute; 5] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_pwr_collapse_delay).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_sku_version).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_link_name).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_boot).attr)) as *mut attribute);
__init[4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut msm_cvp_core_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (msm_cvp_core_attrs))) as *mut *mut attribute);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static msm_cvp_plat_match: [of_device_id; 5] = unsafe { { let mut __init: [of_device_id; 5] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 118u8;
__init[0].compatible[11] = 112u8;
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 109u8;
__init[1].compatible[6] = 115u8;
__init[1].compatible[7] = 109u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 99u8;
__init[1].compatible[10] = 118u8;
__init[1].compatible[11] = 112u8;
__init[1].compatible[12] = 44u8;
__init[1].compatible[13] = 99u8;
__init[1].compatible[14] = 111u8;
__init[1].compatible[15] = 110u8;
__init[1].compatible[16] = 116u8;
__init[1].compatible[17] = 101u8;
__init[1].compatible[18] = 120u8;
__init[1].compatible[19] = 116u8;
__init[1].compatible[20] = 45u8;
__init[1].compatible[21] = 98u8;
__init[1].compatible[22] = 97u8;
__init[1].compatible[23] = 110u8;
__init[1].compatible[24] = 107u8;
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 109u8;
__init[2].compatible[6] = 115u8;
__init[2].compatible[7] = 109u8;
__init[2].compatible[8] = 45u8;
__init[2].compatible[9] = 99u8;
__init[2].compatible[10] = 118u8;
__init[2].compatible[11] = 112u8;
__init[2].compatible[12] = 44u8;
__init[2].compatible[13] = 98u8;
__init[2].compatible[14] = 117u8;
__init[2].compatible[15] = 115u8;
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 109u8;
__init[3].compatible[6] = 115u8;
__init[3].compatible[7] = 109u8;
__init[3].compatible[8] = 45u8;
__init[3].compatible[9] = 99u8;
__init[3].compatible[10] = 118u8;
__init[3].compatible[11] = 112u8;
__init[3].compatible[12] = 44u8;
__init[3].compatible[13] = 109u8;
__init[3].compatible[14] = 101u8;
__init[3].compatible[15] = 109u8;
__init[3].compatible[16] = 45u8;
__init[3].compatible[17] = 99u8;
__init[3].compatible[18] = 100u8;
__init[3].compatible[19] = 115u8;
__init[3].compatible[20] = 112u8;
__init } };
    pub static msm_cvp_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(msm_cvp_pm_suspend);
__init.resume = Some(msm_cvp_pm_resume);
__init.freeze = Some(msm_cvp_pm_suspend);
__init.thaw = Some(msm_cvp_pm_resume);
__init.poweroff = Some(msm_cvp_pm_suspend);
__init.restore = Some(msm_cvp_pm_resume);
__init } };
    pub static mut msm_cvp_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_cvp_probe);
__init.remove = Some(msm_cvp_remove);
__init.driver.name = ((b"msm_cvp\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_cvp_plat_match))) as *const of_device_id);
__init.driver.pm = (((&raw const (msm_cvp_pm_ops))) as *const dev_pm_ops);
__init } };
}
pub use __globals::cvp_driver;
use __globals::cvp_fops;
use __globals::dev_attr_link_name;
use __globals::dev_attr_pwr_collapse_delay;
use __globals::dev_attr_sku_version;
use __globals::dev_attr_boot;
use __globals::msm_cvp_core_attrs;
use __globals::msm_cvp_core_attr_group;
use __globals::msm_cvp_plat_match;
use __globals::msm_cvp_pm_ops;
use __globals::msm_cvp_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_msm_eva__of__msm_cvp_plat_match\n.set __mod_device_table__kmod_msm_eva__of__msm_cvp_plat_match, msm_cvp_plat_match\n.type __mod_device_table__kmod_msm_eva__of__msm_cvp_plat_match, %object\n.size __mod_device_table__kmod_msm_eva__of__msm_cvp_plat_match, 1000");
core::arch::global_asm!(".globl init_module\n.set init_module, msm_cvp_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, msm_cvp_exit");

// source line 38
unsafe extern "C" fn cvp_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"cvp_open\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    inst = msm_cvp_open((1 as i32), get_current());
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create cvp instance\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(filp)).private_data = ((inst) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 53
unsafe extern "C" fn cvp_close(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_cvp_inst = (((*(filp)).private_data) as *mut msm_cvp_inst);
    rc = msm_cvp_close(((inst) as *mut core::ffi::c_void));
    (*(filp)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return rc;
}

// source line 63
unsafe extern "C" fn cvp_poll(mut filp: *mut file, mut p: *mut poll_table_struct) -> u32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_cvp_inst = (((*(filp)).private_data) as *mut msm_cvp_inst);
    let mut flags: u64 = (0 as u64);
    poll_wait(filp, (((&raw mut ((*(inst)).event_handler).wq)) as *mut wait_queue_head), p);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((((*(inst)).event_handler).event) == ((((1 as i32)) as u32))) {
        { let __old = rc; let __nv = (__old | ((2 as i32))); rc = __nv; __nv };
    }
    if ((((*(inst)).event_handler).event) == ((((6 as i32)) as u32))) {
        { let __old = rc; let __nv = (__old | ((1 as i32))); rc = __nv; __nv };
    }
    ((*(inst)).event_handler).event = (0 as u32);
    spin_unlock_irqrestore((((&raw mut ((*(inst)).event_handler).lock)) as *mut spinlock), flags);
    return ((rc) as u32);
}

// source line 91
unsafe extern "C" fn read_platform_resources(mut core: *mut msm_cvp_core, mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(core).is_null()))) || ((!(!(pdev).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Invalid params %pK %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"read_platform_resources\0".as_ptr()) as *const u8), core, pdev) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).hfi_type = (0 as u32);
    ((*(core)).resources).pdev = pdev;
    if !(((*(pdev)).dev).of_node).is_null() {
        rc = cvp_read_platform_resources_from_drv_data(core);
        rc = cvp_read_platform_resources_from_dt(core);
    } else {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: pdev node is NULL\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 115
unsafe extern "C" fn msm_cvp_initialize_core(mut pdev: *mut platform_device, mut core: *mut msm_cvp_core) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (!(!(core).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = read_platform_resources(core, pdev);
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to get platform resources\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return rc;
    }
    INIT_LIST_HEAD((((&raw mut (*(core)).instances)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(core)).lock)) as *mut mutex), ((b"&core->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(core)).clk_lock)) as *mut mutex), ((b"&core->clk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(core)).idr_mtx)) as *mut mutex), ((b"&core->idr_mtx\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    idr_init((((&raw mut (*(core)).sess_idr)) as *mut idr));
    (*(core)).state = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((8 as i32)))) { break '__kf_loop_1; }
            init_completion((((((((&raw mut (*(core)).completions)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(core)).ssr_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(core)).ssr_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(core)).ssr_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(core)).ssr_work)) as *mut work_struct))).func = Some(msm_cvp_ssr_handler);
        }
    }
    (*(core)).ssr_count = (0 as u32);
    return rc;
}

// source line 147
unsafe extern "C" fn link_name_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut core: *mut msm_cvp_core = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_cvp_core);
    if !(core).is_null() {
        if ((dev) == ((*(core)).dev)) {
            return ((snprintf(buf, (4096 as u64), ((b"msm_cvp\n\0".as_ptr()) as *const u8))) as i64);
        } else {
            return (0 as i64);
        }
    } else {
        return (0 as i64);
    }
    0 as i64
}

// source line 164
unsafe extern "C" fn pwr_collapse_delay_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut val: u64 = (0 as u64);
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    rc = kstrtoul(buf, (0 as u32), (((&raw mut (val))) as *mut u64));
    if (rc) != 0 {
        return ((rc) as i64);
    } else {
        if (!((val) != 0)) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ((*(core)).resources).msm_cvp_pwr_collapse_delay = ((val) as u32);
    return ((count) as i64);
}

// source line 185
unsafe extern "C" fn pwr_collapse_delay_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    core = (*(cvp_driver)).cvp_core;
    if (!(!(core).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((snprintf(buf, (4096 as u64), ((b"%u\n\0".as_ptr()) as *const u8), ((*(core)).resources).msm_cvp_pwr_collapse_delay)) as i64);
}

// source line 201
unsafe extern "C" fn sku_version_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\0".as_ptr()) as *const u8), (*(cvp_driver)).sku_version)) as i64);
}

// source line 210
unsafe extern "C" fn boot_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    static mut booted: i32 = 0 as i32;
    rc = kstrtoint(buf, (0 as u32), (((&raw mut (val))) as *mut i32));
    if (((rc) != 0) || (((val) < ((0 as i32))))) {
        {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid boot value: %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), buf) };
                    }
                }
            }
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((val) == ((1 as i32)))) && (((booted) == ((0 as i32))))) {
        let mut inst: *mut msm_cvp_inst = msm_cvp_open((3 as i32), get_current());
        if (!(!(inst).is_null())) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create cvp instance\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        rc = msm_cvp_close(((inst) as *mut core::ffi::c_void));
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to close cvp instance\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            return ((rc) as i64);
        }
    } else {
        if ((val) == ((2 as i32))) {
            let mut inst: *mut msm_cvp_inst = msm_cvp_open((1 as i32), get_current());
            if (!(!(inst).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create eva instance\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            rc = msm_cvp_session_create(inst);
            if (rc) != 0 {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create eva session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = msm_cvp_close(((inst) as *mut core::ffi::c_void));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to close eva instance\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                return ((rc) as i64);
            }
        }
    }
    booted = (1 as i32);
    return ((count) as i64);
}

// source line 285
unsafe extern "C" fn msm_probe_cvp_device(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_core_init: {
        '__lbl_err_alloc_chrdev: {
            '__lbl_err_class_create: {
                '__lbl_err_device_create: {
                    '__lbl_error_cdev_add: {
                        '__lbl_err_cores_exceeded: {
                            '__lbl_err_hfi_initialize: {
                                '__lbl_err_fail_sub_device_probe: {
                                    rc = (0 as i32);
                                    if (!(!(cvp_driver).is_null())) {
                                        {
                                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid cvp driver\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                                    }
                                                }
                                            }
                                        }
                                        return ((22 as i32)).wrapping_neg();
                                    }
                                    core = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48904u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48904u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_cvp_core);
                                    if (!(!(core).is_null())) {
                                        return ((12 as i32)).wrapping_neg();
                                    }
                                    (*(core)).platform_data = ((cvp_get_drv_data((((&raw mut (*(pdev)).dev)) as *mut device))) as *mut msm_cvp_platform_data);
                                    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((core) as *mut core::ffi::c_void));
                                    rc = msm_cvp_initialize_core(pdev, core);
                                    if (rc) != 0 {
                                        {
                                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to init core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_err_core_init;
                                    }
                                    rc = alloc_chrdev_region((((&raw mut (*(core)).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"cvp\0".as_ptr()) as *const u8));
                                    if ((rc) < ((0 as i32))) {
                                        {
                                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: alloc_chrdev_region failed: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_err_alloc_chrdev;
                                    }
                                    (*(core)).class = class_create(((b"cvp\0".as_ptr()) as *const u8));
                                    if __kforge_is_err((((*(core)).class) as *const core::ffi::c_void)) {
                                        rc = ((__kforge_ptr_err((((*(core)).class) as *const core::ffi::c_void))) as i32);
                                        {
                                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: class_create failed: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_err_class_create;
                                    }
                                    (*(core)).dev = device_create((((*(core)).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(core)).dev_num, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"cvp\0".as_ptr()) as *const u8));
                                    if __kforge_is_err((((*(core)).dev) as *const core::ffi::c_void)) {
                                        rc = ((__kforge_ptr_err((((*(core)).dev) as *const core::ffi::c_void))) as i32);
                                        {
                                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: device_create failed: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_err_device_create;
                                    }
                                    dev_set_drvdata((*(core)).dev, ((core) as *mut core::ffi::c_void));
                                    cdev_init((((&raw mut (*(core)).cdev)) as *mut cdev), (((&raw const (cvp_fops))) as *const file_operations));
                                    rc = cdev_add((((&raw mut (*(core)).cdev)) as *mut cdev), (((((*(core)).dev_num) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32)), (((1 as i32)) as u32));
                                    if ((rc) < ((0 as i32))) {
                                        {
                                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: cdev_add failed: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), rc) };
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_error_cdev_add;
                                    }
                                    rc = sysfs_create_group((((&raw mut (*((*(core)).dev)).kobj)) as *mut kobject), (((((&raw mut (msm_cvp_core_attr_group))) as *mut attribute_group)) as *const attribute_group));
                                    if (rc) != 0 {
                                        {
                                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create attributes\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_err_cores_exceeded;
                                    }
                                    (((*((vm_manager).vm_ops)).vm_start).unwrap_unchecked())(core);
                                    (*(core)).dev_ops = cvp_hfi_initialize((*(core)).hfi_type, (((&raw mut (*(core)).resources)) as *mut msm_cvp_platform_resources), Some(cvp_handle_cmd_response));
                                    if IS_ERR_OR_NULL((((*(core)).dev_ops) as *const core::ffi::c_void)) {
                                        mutex_lock((((&raw mut (*(cvp_driver)).lock)) as *mut mutex));
                                        mutex_unlock((((&raw mut (*(cvp_driver)).lock)) as *mut mutex));
                                        rc = (({ let __kf_elvis = __kforge_ptr_err((((*(core)).dev_ops) as *const core::ffi::c_void)); if (__kf_elvis) != 0 { __kf_elvis } else { ((((521 as i32)).wrapping_neg()) as i64) } }) as i32);
                                        if ((rc) != (((517 as i32)).wrapping_neg())) {
                                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create HFI device\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                                    }
                                                }
                                            }
                                        } else {
                                            if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016msm_cvp: %4s: msm_cvp: request probe defer\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_err_hfi_initialize;
                                    }
                                    cvp_synx_ftbl_init(core);
                                    mutex_lock((((&raw mut (*(cvp_driver)).lock)) as *mut mutex));
                                    (*(cvp_driver)).cvp_core = core;
                                    mutex_unlock((((&raw mut (*(cvp_driver)).lock)) as *mut mutex));
                                    (*(cvp_driver)).debugfs_root = msm_cvp_debugfs_init_drv();
                                    if (!(!((*(cvp_driver)).debugfs_root).is_null())) {
                                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                {
                                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to create debugfs for msm_cvp\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                                }
                                            }
                                        }
                                    }
                                    (*(core)).debugfs_root = msm_cvp_debugfs_init_core(core, (*(cvp_driver)).debugfs_root);
                                    (*(cvp_driver)).sku_version = ((*(core)).resources).sku_version;
                                    {
                                        if (((msm_cvp_debug) & ((256 as i32)))) != 0 {
                                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                {
                                                    { {
}
_printk(((b"\x016msm_cvp: %4s: populating sub devices\n\0".as_ptr()) as *const u8), get_debug_level_str((256 as i32))) };
                                                }
                                            }
                                        }
                                    }
                                    rc = of_platform_populate(((*(pdev)).dev).of_node, (((&raw const (msm_cvp_plat_match))) as *const of_device_id), (core::ptr::null_mut::<core::ffi::c_void>() as *const of_dev_auxdata), (((&raw mut (*(pdev)).dev)) as *mut device));
                                    if (rc) != 0 {
                                        {
                                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to trigger probe for sub-devices\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                                    }
                                                }
                                            }
                                        }
                                        break '__lbl_err_fail_sub_device_probe;
                                    }
                                    atomic64_set((((&raw mut (*(core)).kernel_trans_id)) as *mut atomic64_t), (((512 as u64)) as i64));
                                    if ((*(core)).resources).dsp_enabled {
                                        rc = cvp_dsp_device_init();
                                        if (rc) != 0 {
                                            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to initialize DSP driver\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                        {
                                            if (((msm_cvp_debug) & ((2048 as i32)))) != 0 {
                                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                    {
                                                        { {
}
_printk(((b"\x016msm_cvp: %4s: DSP interface not enabled\n\0".as_ptr()) as *const u8), get_debug_level_str((2048 as i32))) };
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    return rc;
                                } // label: err_fail_sub_device_probe
                                cvp_hfi_deinitialize((*(core)).hfi_type, (*(core)).dev_ops);
                                debugfs_remove((*(cvp_driver)).debugfs_root);
                            } // label: err_hfi_initialize
                        } // label: err_cores_exceeded
                        cdev_del((((&raw mut (*(core)).cdev)) as *mut cdev));
                    } // label: error_cdev_add
                    device_destroy((((*(core)).class) as *const class), (*(core)).dev_num);
                } // label: err_device_create
                class_destroy((((*(core)).class) as *const class));
            } // label: err_class_create
            unregister_chrdev_region((*(core)).dev_num, (((1 as i32)) as u32));
        } // label: err_alloc_chrdev
        sysfs_remove_group((((&raw mut ((*(pdev)).dev).kobj)) as *mut kobject), (((((&raw mut (msm_cvp_core_attr_group))) as *mut attribute_group)) as *const attribute_group));
    } // label: err_core_init
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kfree(((core) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 426
unsafe extern "C" fn msm_cvp_probe_mem_cdsp(mut pdev: *mut platform_device) -> i32 {
    return cvp_read_mem_cdsp_resources_from_dt(pdev);
}

// source line 431
unsafe extern "C" fn msm_cvp_probe_context_bank(mut pdev: *mut platform_device) -> i32 {
    return cvp_read_context_bank_resources_from_dt(pdev);
}

// source line 436
unsafe extern "C" fn msm_cvp_probe_bus(mut pdev: *mut platform_device) -> i32 {
    return cvp_read_bus_resources_from_dt(pdev);
}

// source line 441
unsafe extern "C" fn msm_cvp_probe(mut pdev: *mut platform_device) -> i32 {
    if (!(msm_cvp_probe_allowed)) {
        return (0 as i32);
    }
    if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,msm-cvp\0".as_ptr()) as *const u8))) != 0 {
        return msm_probe_cvp_device(pdev);
    } else {
        if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,msm-cvp,bus\0".as_ptr()) as *const u8))) != 0 {
            return msm_cvp_probe_bus(pdev);
        } else {
            if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,msm-cvp,context-bank\0".as_ptr()) as *const u8))) != 0 {
                return msm_cvp_probe_context_bank(pdev);
            } else {
                if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,msm-cvp,mem-cdsp\0".as_ptr()) as *const u8))) != 0 {
                    return msm_cvp_probe_mem_cdsp(pdev);
                }
            }
        }
    }
    {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: BugOn\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_eva_cvp_1();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 468
unsafe extern "C" fn msm_cvp_remove(mut pdev: *mut platform_device) {
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    if (!(!(pdev).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid input %pK\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_remove\0".as_ptr()) as *const u8), pdev) };
                    }
                }
            }
        }
        return;
    }
    if (of_device_is_compatible(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,msm-cvp\0".as_ptr()) as *const u8))) != 0 {
        core = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut msm_cvp_core);
    } else {
        core = ((dev_get_drvdata(((((*(pdev)).dev).parent) as *const device))) as *mut msm_cvp_core);
    }
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid core\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_remove\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return;
    }
    cvp_hfi_deinitialize((*(core)).hfi_type, (*(core)).dev_ops);
    msm_cvp_free_platform_resources((((&raw mut (*(core)).resources)) as *mut msm_cvp_platform_resources));
    sysfs_remove_group((((&raw mut ((*(pdev)).dev).kobj)) as *mut kobject), (((((&raw mut (msm_cvp_core_attr_group))) as *mut attribute_group)) as *const attribute_group));
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    idr_destroy((((&raw mut (*(core)).sess_idr)) as *mut idr));
    mutex_destroy((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
    mutex_destroy((((&raw mut (*(core)).lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(core)).clk_lock)) as *mut mutex));
    kfree(((core) as *const core::ffi::c_void));
}

// source line 498
unsafe extern "C" fn msm_cvp_pm_suspend(mut dev: *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    if (((((!(!(dev).is_null()))) || ((!(!((*(dev)).driver).is_null()))))) || ((!((of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,msm-cvp\0".as_ptr()) as *const u8))) != 0)))) {
        return (0 as i32);
    }
    core = ((dev_get_drvdata(((dev) as *const device))) as *mut msm_cvp_core);
    if (!(!(core).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid core\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_pm_suspend\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = msm_cvp_suspend();
    if ((rc) == (((524 as i32)).wrapping_neg())) {
        rc = (0 as i32);
    } else {
        if (rc) != 0 {
            if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to suspend: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 529
unsafe extern "C" fn msm_cvp_pm_resume(mut dev: *mut device) -> i32 {
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), ((b"msm_cvp_pm_resume\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 551
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn msm_cvp_init() -> i32 {
    let mut rc: i32 = (0 as i32);
    cvp_driver = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((240u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((240u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_cvp_drv);
    if (!(!(cvp_driver).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to allocate memroy for msm_cvp_drv\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(cvp_driver)).lock)) as *mut mutex), ((b"&cvp_driver->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    rc = __platform_driver_register((((&raw mut (msm_cvp_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_eva\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to register platform driver\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        kfree(((cvp_driver) as *const core::ffi::c_void));
        cvp_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_drv);
        return rc;
    }
    let mut __kforge_lcl_0: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    ((*(cvp_driver)).msg_cache).cache = __kmem_cache_create_args(((b"cvp_session_msg\0".as_ptr()) as *const u8), (((312u64)) as u32), { __kforge_lcl_0 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut kmem_cache_args) }, (0 as u32));
    let mut __kforge_lcl_1: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    ((*(cvp_driver)).frame_cache).cache = __kmem_cache_create_args(((b"msm_cvp_frame\0".as_ptr()) as *const u8), (((2600u64)) as u32), { __kforge_lcl_1 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_1))) as *mut kmem_cache_args) }, (0 as u32));
    let mut __kforge_lcl_2: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    ((*(cvp_driver)).buf_cache).cache = __kmem_cache_create_args(((b"cvp_internal_buf\0".as_ptr()) as *const u8), (((64u64)) as u32), { __kforge_lcl_2 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_2))) as *mut kmem_cache_args) }, (0 as u32));
    let mut __kforge_lcl_3: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    ((*(cvp_driver)).smem_cache).cache = __kmem_cache_create_args(((b"msm_cvp_smem\0".as_ptr()) as *const u8), (((128u64)) as u32), { __kforge_lcl_3 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_3))) as *mut kmem_cache_args) }, (0 as u32));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (wncc_buf_pool).lock)) as *mut mutex), ((b"&wncc_buf_pool.lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return rc;
}

// source line 582
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn msm_cvp_exit() {
    cvp_dsp_device_exit();
    kmem_cache_destroy(((*(cvp_driver)).msg_cache).cache);
    kmem_cache_destroy(((*(cvp_driver)).frame_cache).cache);
    kmem_cache_destroy(((*(cvp_driver)).buf_cache).cache);
    kmem_cache_destroy(((*(cvp_driver)).smem_cache).cache);
    platform_driver_unregister((((&raw mut (msm_cvp_driver))) as *mut platform_driver));
    debugfs_remove((*(cvp_driver)).debugfs_root);
    mutex_destroy((((&raw mut (*(cvp_driver)).lock)) as *mut mutex));
    mutex_destroy((((&raw mut (wncc_buf_pool).lock)) as *mut mutex));
    kfree(((cvp_driver) as *const core::ffi::c_void));
    cvp_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_drv);
}

