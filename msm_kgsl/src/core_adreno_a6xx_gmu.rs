// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a6xx_gmu
// Source: qcom/opensource/graphics-kernel/adreno_a6xx_gmu.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t27_trace_gmu_ao_sync"]
    fn trace_gmu_ao_sync(ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t27_trace_kgsl_active_count"]
    fn trace_kgsl_active_count(device: *mut kgsl_device, ip: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t27_trace_kgsl_buslevel"]
    fn trace_kgsl_buslevel(device: *mut kgsl_device, pwrlevel: u32, bus: u32, avg_bw: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t27_trace_kgsl_gmu_oob_clear"]
    fn trace_kgsl_gmu_oob_clear(mask: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t27_trace_kgsl_gmu_oob_set"]
    fn trace_kgsl_gmu_oob_set(mask: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t27_trace_kgsl_gmu_pwrlevel"]
    fn trace_kgsl_gmu_pwrlevel(freq: u64, prev_freq: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut a6xx_gmu_vma_legacy: [gmu_vma_entry; 5] = unsafe { { let mut __init: [gmu_vma_entry; 5] = core::mem::zeroed();
__init[0].start = (0 as u32);
__init[0].size = (((16384 as i32)) as u32);
__init[1].start = (((16384 as i32)) as u32);
__init[1].size = (((245760 as i32)) as u32);
__init[1].next_va = (((16384 as i32)) as u32);
__init[2].start = (((262144 as i32)) as u32);
__init[2].size = (((16384 as i32)) as u32);
__init[3].start = (((278528 as i32)) as u32);
__init[3].size = (((245760 as i32)) as u32);
__init[3].next_va = (((278528 as i32)) as u32);
__init[4].start = (((1610612736 as i32)) as u32);
__init[4].size = (((536870912 as i32)) as u32);
__init[4].next_va = (((1610612736 as i32)) as u32);
__init } };
    pub static mut a6xx_gmu_vma: [gmu_vma_entry; 5] = unsafe { { let mut __init: [gmu_vma_entry; 5] = core::mem::zeroed();
__init[0].start = (0 as u32);
__init[0].size = (((16384 as i32)) as u32);
__init[1].start = (((16384 as i32)) as u32);
__init[1].size = (((16760832 as i32)) as u32);
__init[1].next_va = (((16384 as i32)) as u32);
__init[2].start = (((268451840 as i32)) as u32);
__init[2].size = (((16384 as i32)) as u32);
__init[3].start = (0 as u32);
__init[3].size = (0 as u32);
__init[4].start = (((1610612736 as i32)) as u32);
__init[4].size = (((536870912 as i32)) as u32);
__init[4].next_va = (((1610612736 as i32)) as u32);
__init } };
    pub static mut log_stream_enable_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"log_stream_enable\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(log_stream_enable_show);
__init.store = Some(log_stream_enable_store);
__init } };
    pub static mut log_group_mask_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"log_group_mask\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(log_group_mask_show);
__init.store = Some(log_group_mask_store);
__init } };
    pub static mut log_attrs: [*mut attribute; 3] = unsafe { { let mut __init: [*mut attribute; 3] = core::mem::zeroed();
__init[0] = (((&raw mut (log_stream_enable_attr).attr)) as *mut attribute);
__init[1] = (((&raw mut (log_group_mask_attr).attr)) as *mut attribute);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static log_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (log_attrs))) as *mut *mut attribute);
__init } };
    pub static mut log_groups: [*const attribute_group; 2] = unsafe { { let mut __init: [*const attribute_group; 2] = core::mem::zeroed();
__init[0] = (((&raw const (log_group))) as *const attribute_group);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute_group);
__init } };
    pub static mut log_kobj_type: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (kobj_sysfs_ops))) as *const sysfs_ops);
__init.default_groups = (((&raw mut (log_groups))) as *mut *const attribute_group);
__init } };
    pub static mut stats_enable_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"stats_enable\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(stats_enable_show);
__init.store = Some(stats_enable_store);
__init } };
    pub static mut stats_mask_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"stats_mask\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(stats_mask_show);
__init.store = Some(stats_mask_store);
__init } };
    pub static mut stats_interval_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"stats_interval\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(stats_interval_show);
__init.store = Some(stats_interval_store);
__init } };
    pub static mut stats_attrs: [*mut attribute; 4] = unsafe { { let mut __init: [*mut attribute; 4] = core::mem::zeroed();
__init[0] = (((&raw mut (stats_enable_attr).attr)) as *mut attribute);
__init[1] = (((&raw mut (stats_mask_attr).attr)) as *mut attribute);
__init[2] = (((&raw mut (stats_interval_attr).attr)) as *mut attribute);
__init[3] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static stats_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (stats_attrs))) as *mut *mut attribute);
__init } };
    pub static mut stats_groups: [*const attribute_group; 2] = unsafe { { let mut __init: [*const attribute_group; 2] = core::mem::zeroed();
__init[0] = (((&raw const (stats_group))) as *const attribute_group);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute_group);
__init } };
    pub static mut stats_kobj_type: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (kobj_sysfs_ops))) as *const sysfs_ops);
__init.default_groups = (((&raw mut (stats_groups))) as *mut *const attribute_group);
__init } };
    pub static mut a6xx_rscc_tcsm_drv0_status_reglist: [u32; 10] = unsafe { { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (((838 as i32)) as u32);
__init[1] = (((1006 as i32)) as u32);
__init[2] = (((1174 as i32)) as u32);
__init[3] = (((1342 as i32)) as u32);
__init[4] = (((1510 as i32)) as u32);
__init[5] = (((1678 as i32)) as u32);
__init[6] = (((1846 as i32)) as u32);
__init[7] = (((2014 as i32)) as u32);
__init[8] = (((2182 as i32)) as u32);
__init[9] = (((2350 as i32)) as u32);
__init } };
    pub static a6xx_gmudev: gmu_dev_ops = unsafe { { let mut __init: gmu_dev_ops = core::mem::zeroed();
__init.oob_set = Some(a6xx_gmu_oob_set);
__init.oob_clear = Some(a6xx_gmu_oob_clear);
__init.ifpc_store = Some(a6xx_gmu_ifpc_store);
__init.ifpc_isenabled = Some(a6xx_gmu_ifpc_isenabled);
__init.cooperative_reset = Some(a6xx_gmu_cooperative_reset);
__init.wait_for_active_transition = Some(a6xx_gmu_wait_for_active_transition);
__init.scales_bandwidth = Some(a6xx_gmu_scales_bandwidth);
__init.acd_set = Some(a6xx_gmu_acd_set);
__init.force_first_boot = Some(a6xx_gmu_force_first_boot);
__init.send_nmi = Some(a6xx_gmu_send_nmi);
__init } };
    #[unsafe(no_mangle)]
    pub static a6xx_gmu_power_ops: adreno_power_ops = unsafe { { let mut __init: adreno_power_ops = core::mem::zeroed();
__init.first_open = Some(a6xx_gmu_first_open);
__init.last_close = Some(a6xx_gmu_last_close);
__init.active_count_get = Some(a6xx_gmu_active_count_get);
__init.pm_suspend = Some(a6xx_gmu_pm_suspend);
__init.pm_resume = Some(a6xx_gmu_pm_resume);
__init.touch_wakeup = Some(a6xx_gmu_touch_wakeup);
__init.gpu_clock_set = Some(a6xx_gmu_clock_set);
__init.gpu_bus_set = Some(a6xx_gmu_bus_set);
__init } };
    #[unsafe(no_mangle)]
    pub static a630_gmu_power_ops: adreno_power_ops = unsafe { { let mut __init: adreno_power_ops = core::mem::zeroed();
__init.first_open = Some(a6xx_gmu_first_open);
__init.last_close = Some(a6xx_gmu_last_close);
__init.active_count_get = Some(a6xx_gmu_active_count_get);
__init.pm_suspend = Some(a6xx_gmu_pm_suspend);
__init.pm_resume = Some(a6xx_gmu_pm_resume);
__init.touch_wakeup = Some(a6xx_gmu_touch_wakeup);
__init.gpu_clock_set = Some(a6xx_gmu_clock_set);
__init } };
    pub static a6xx_gmu_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(a6xx_gmu_bind);
__init.unbind = Some(a6xx_gmu_unbind);
__init } };
    pub static a6xx_gmu_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 103u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 117u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 103u8;
__init[0].compatible[10] = 109u8;
__init[0].compatible[11] = 117u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut a6xx_gmu_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(a6xx_gmu_probe_dev);
__init.remove = Some(a6xx_gmu_remove_dev);
__init.driver.name = ((b"adreno-a6xx-gmu\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (a6xx_gmu_match_table))) as *const of_device_id);
__init } };
}
use __globals::a6xx_gmu_vma_legacy;
use __globals::a6xx_gmu_vma;
use __globals::log_stream_enable_attr;
use __globals::log_group_mask_attr;
use __globals::log_attrs;
use __globals::log_group;
use __globals::log_groups;
use __globals::log_kobj_type;
use __globals::stats_enable_attr;
use __globals::stats_mask_attr;
use __globals::stats_interval_attr;
use __globals::stats_attrs;
use __globals::stats_group;
use __globals::stats_groups;
use __globals::stats_kobj_type;
use __globals::a6xx_rscc_tcsm_drv0_status_reglist;
use __globals::a6xx_gmudev;
pub use __globals::a6xx_gmu_power_ops;
pub use __globals::a630_gmu_power_ops;
use __globals::a6xx_gmu_component_ops;
use __globals::a6xx_gmu_match_table;
pub use __globals::a6xx_gmu_driver;

// source line 89
unsafe extern "C" fn _regwrite(mut regbase: *mut core::ffi::c_void, mut offsetwords: u32, mut value: u32) {
    let mut reg: *mut core::ffi::c_void = (((regbase) as *mut u8).wrapping_offset((((offsetwords) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void);
    __raw_writel(value, ((reg) as *mut core::ffi::c_void));
}

// source line 97
unsafe extern "C" fn _regrmw(mut regbase: *mut core::ffi::c_void, mut offsetwords: u32, mut mask: u32, mut or: u32) {
    let mut reg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    reg = (((regbase) as *mut u8).wrapping_offset((((offsetwords) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void);
    val = __raw_readl(((reg) as *const core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    __raw_writel(((((val) & ((!(mask))))) | (or)), ((reg) as *mut core::ffi::c_void));
}

// source line 109
unsafe extern "C" fn log_stream_enable_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4752 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    let mut val: bool = false;
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (val))) as *mut bool));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).log_stream_enable = val;
    return ((count) as i64);
}

// source line 124
unsafe extern "C" fn log_stream_enable_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4752 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(gmu)).log_stream_enable) as i32))) as i64);
}

// source line 131
unsafe extern "C" fn log_group_mask_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4752 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).log_group_mask = val;
    return ((count) as i64);
}

// source line 146
unsafe extern "C" fn log_group_mask_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4752 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%x\n\0".as_ptr()) as *const u8), (*(gmu)).log_group_mask)) as i64);
}

// source line 171
unsafe extern "C" fn stats_enable_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    let mut val: bool = false;
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (val))) as *mut bool));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).stats_enable = val;
    return ((count) as i64);
}

// source line 186
unsafe extern "C" fn stats_enable_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(gmu)).stats_enable) as i32))) as i64);
}

// source line 193
unsafe extern "C" fn stats_mask_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).stats_mask = val;
    return ((count) as i64);
}

// source line 208
unsafe extern "C" fn stats_mask_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%x\n\0".as_ptr()) as *const u8), (*(gmu)).stats_mask)) as i64);
}

// source line 215
unsafe extern "C" fn stats_interval_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).stats_interval = val;
    return ((count) as i64);
}

// source line 230
unsafe extern "C" fn stats_interval_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut a6xx_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4856 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%x\n\0".as_ptr()) as *const u8), (*(gmu)).stats_interval)) as i64);
}

// source line 259
unsafe extern "C" fn timed_poll_check_rscc(mut device: *mut kgsl_device, mut offset: u32, mut expected_ret: u32, mut timeout: u32, mut mask: u32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut value: u32 = 0 as u32;
    if (!((adreno_is_a650_family(adreno_dev)) != 0)) {
        return gmu_core_timed_poll_check(device, ((offset).wrapping_add((((144384 as i32)) as u32))), expected_ret, timeout, mask);
    }
    return { let mut __timeout_us: u64 = ((((timeout).wrapping_mul((((1000 as i32)) as u32)))) as u64);
let mut __sleep_us: u64 = (((100 as i32)) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_101: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        value = readl(((((((*(gmu)).rscc_virt) as *mut u8).wrapping_offset((((offset) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        if ((((value) & (mask))) == (expected_ret)) {
            ___ret = (0 as i32);
            break '__kf_loop_101;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_101;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn to_a6xx_gmu(mut adreno_dev: *mut adreno_device) -> *mut a6xx_gmu_device {
    let mut a6xx_dev: *mut a6xx_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5024 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_device) };
    return (((&raw mut (*(a6xx_dev)).gmu)) as *mut a6xx_gmu_device);
}

// source line 284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_to_adreno(mut gmu: *mut a6xx_gmu_device) -> *mut adreno_device {
    let mut a6xx_dev: *mut a6xx_device = { {
}
(((((((gmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_device) };
    return (((&raw mut (*(a6xx_dev)).adreno_dev)) as *mut adreno_device);
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_load_rsc_ucode(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut rscc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (adreno_is_a650_family(adreno_dev)) != 0 {
        rscc = (*(gmu)).rscc_virt;
    } else {
        rscc = kgsl_regmap_virt((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((144384 as i32)) as u32));
    }
    _regwrite(rscc, (((4 as i32)) as u32), (((16777216 as u64)) as u32));
    _regwrite(rscc, (((11 as i32)) as u32), (((1 as i32)) as u32));
    _regwrite(rscc, (((14 as i32)) as u32), (0 as u32));
    _regwrite(rscc, (((13 as i32)) as u32), (0 as u32));
    _regwrite(rscc, (((16 as i32)) as u32), (0 as u32));
    _regwrite(rscc, (((15 as i32)) as u32), (0 as u32));
    _regwrite(rscc, (((18 as i32)) as u32), (2147483648 as u32));
    _regwrite(rscc, (((17 as i32)) as u32), (0 as u32));
    _regwrite(rscc, (((256 as i32)) as u32), (0 as u32));
    _regwrite(rscc, (((8 as i32)) as u32), (((17696 as i32)) as u32));
    _regwrite(rscc, (((9 as i32)) as u32), (((17680 as i32)) as u32));
    _regwrite(rscc, (((10 as i32)) as u32), (((17684 as i32)) as u32));
    if (adreno_is_a650_family(adreno_dev)) != 0 {
        _regwrite(rscc, (((384 as i32)) as u32), (3937068448 as u32));
        _regwrite(rscc, (((385 as i32)) as u32), (3785485227 as u32));
        _regwrite(rscc, (((386 as i32)) as u32), (2732631425 as u32));
        _regwrite(rscc, (((387 as i32)) as u32), (3970728674 as u32));
        _regwrite(rscc, (((388 as i32)) as u32), (((2157997 as i32)) as u32));
    } else {
        _regwrite(rscc, (((384 as i32)) as u32), (2812610208 as u32));
        _regwrite(rscc, (((385 as i32)) as u32), (2716247783 as u32));
        _regwrite(rscc, (((386 as i32)) as u32), (2732622305 as u32));
        _regwrite(rscc, (((387 as i32)) as u32), (3920200418 as u32));
        _regwrite(rscc, (((388 as i32)) as u32), (((2156712 as i32)) as u32));
    }
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_load_pdc_ucode(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut gmu_pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut gmu_pdev_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut res_pdc: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut res_cfg: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut res_seq: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut cfg_offset: u32 = 0 as u32;
    let mut seq_offset: u32 = 0 as u32;
    let mut cfg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut seq: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut a6xx_core: *const adreno_a6xx_core = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_a6xx_core);
    let mut vrm_resource_addr: u32 = 0 as u32;
    let mut xo_resource_addr: u32 = 0 as u32;
    let mut cx_res_addr: u32 = 0 as u32;
    let mut mx_res_addr: u32 = 0 as u32;
    '__lbl_done: {
        gmu = to_a6xx_gmu(adreno_dev);
        gmu_pdev = ((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev;
        gmu_pdev_dev = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
        cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        seq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        a6xx_core = to_a6xx_core(adreno_dev);
        vrm_resource_addr = cmd_db_read_addr(((b"vrm.soc\0".as_ptr()) as *const u8));
        xo_resource_addr = cmd_db_read_addr(((b"xo.lvl\0".as_ptr()) as *const u8));
        cx_res_addr = cmd_db_read_addr(((b"cx.lvl\0".as_ptr()) as *const u8));
        mx_res_addr = cmd_db_read_addr(((b"mx.lvl\0".as_ptr()) as *const u8));
        if (!((xo_resource_addr) != 0)) {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Failed to get 'xo.lvl' addr from cmd_db\n\0".as_ptr()) as *const u8));
 };
            return ((2 as i32)).wrapping_neg();
        }
        if (!((cx_res_addr) != 0)) {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Failed to get 'cx.lvl' addr from cmd_db\n\0".as_ptr()) as *const u8));
 };
            return ((2 as i32)).wrapping_neg();
        }
        if (!((mx_res_addr) != 0)) {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Failed to get 'mx.lvl' addr from cmd_db\n\0".as_ptr()) as *const u8));
 };
            return ((2 as i32)).wrapping_neg();
        }
        if (adreno_is_a640v2(adreno_dev)) != 0 {
            cfg_offset = (((589824 as i32)) as u32);
            seq_offset = (((2686976 as i32)) as u32);
        } else {
            cfg_offset = (((524288 as i32)) as u32);
            seq_offset = (((2621440 as i32)) as u32);
        }
        res_pdc = platform_get_resource_byname(gmu_pdev, (((512 as i32)) as u32), ((b"kgsl_gmu_pdc_reg\0".as_ptr()) as *const u8));
        res_cfg = platform_get_resource_byname(gmu_pdev, (((512 as i32)) as u32), ((b"kgsl_gmu_pdc_cfg\0".as_ptr()) as *const u8));
        if (((*(gmu)).pdc_cfg_base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            if !(res_cfg).is_null() {
                (*(gmu)).pdc_cfg_base = devm_ioremap(gmu_pdev_dev, (*(res_cfg)).start, resource_size(((res_cfg) as *const resource)));
            } else {
                if !(res_pdc).is_null() {
                    (*(gmu)).pdc_cfg_base = devm_ioremap(gmu_pdev_dev, (((*(res_pdc)).start).wrapping_add(((cfg_offset) as u64))), (((65536 as i32)) as u64));
                }
            }
            if (!(!((*(gmu)).pdc_cfg_base).is_null())) {
                { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Failed to map PDC CFG\n\0".as_ptr()) as *const u8));
 };
                return ((19 as i32)).wrapping_neg();
            }
        }
        cfg = (*(gmu)).pdc_cfg_base;
        if (*(a6xx_core)).pdc_in_aop {
            break '__lbl_done;
        }
        if (((*(gmu)).pdc_seq_base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            res_seq = platform_get_resource_byname(gmu_pdev, (((512 as i32)) as u32), ((b"kgsl_gmu_pdc_seq\0".as_ptr()) as *const u8));
            if !(res_seq).is_null() {
                (*(gmu)).pdc_seq_base = devm_ioremap(gmu_pdev_dev, (*(res_seq)).start, resource_size(((res_seq) as *const resource)));
            } else {
                if !(res_pdc).is_null() {
                    (*(gmu)).pdc_seq_base = devm_ioremap(gmu_pdev_dev, (((*(res_pdc)).start).wrapping_add(((seq_offset) as u64))), (((65536 as i32)) as u64));
                }
            }
            if (!(!((*(gmu)).pdc_seq_base).is_null())) {
                { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Failed to map PDC SEQ\n\0".as_ptr()) as *const u8));
 };
                return ((19 as i32)).wrapping_neg();
            }
        }
        seq = (*(gmu)).pdc_seq_base;
        _regwrite(seq, (0 as u32), (4273906145 as u32));
        _regwrite(seq, (((1 as i32)) as u32), (2779030434 as u32));
        _regwrite(seq, (((2 as i32)) as u32), (2206377696 as u32));
        _regwrite(seq, (((3 as i32)) as u32), (3169051268 as u32));
        _regwrite(seq, (((4 as i32)) as u32), (((2130428 as i32)) as u32));
        _regwrite(cfg, (((5491 as i32)) as u32), (((7 as i32)) as u32));
        _regwrite(cfg, (((5492 as i32)) as u32), (0 as u32));
        _regwrite(cfg, (((5490 as i32)) as u32), (0 as u32));
        _regwrite(cfg, (((5493 as i32)) as u32), (((65800 as i32)) as u32));
        _regwrite(cfg, (((5494 as i32)) as u32), mx_res_addr);
        _regwrite(cfg, (((5495 as i32)) as u32), (((1 as i32)) as u32));
        _regwrite(cfg, (((5497 as i32)) as u32), (((65800 as i32)) as u32));
        _regwrite(cfg, (((5498 as i32)) as u32), cx_res_addr);
        _regwrite(cfg, (((5499 as i32)) as u32), (0 as u32));
        _regwrite(cfg, (((5501 as i32)) as u32), (((65800 as i32)) as u32));
        _regwrite(cfg, (((5502 as i32)) as u32), xo_resource_addr);
        _regwrite(cfg, (((5503 as i32)) as u32), (0 as u32));
        if (((vrm_resource_addr) != 0) && ((adreno_is_a620(adreno_dev)) != 0)) {
            _regwrite(cfg, (((5505 as i32)) as u32), (((65800 as i32)) as u32));
            _regwrite(cfg, (((5506 as i32)) as u32), ((vrm_resource_addr).wrapping_add((((4 as i32)) as u32))));
            _regwrite(cfg, (((5507 as i32)) as u32), (0 as u32));
        }
        _regwrite(cfg, (((5591 as i32)) as u32), (((7 as i32)) as u32));
        _regwrite(cfg, (((5592 as i32)) as u32), (0 as u32));
        _regwrite(cfg, (((5590 as i32)) as u32), (0 as u32));
        _regwrite(cfg, (((5593 as i32)) as u32), (((65800 as i32)) as u32));
        _regwrite(cfg, (((5594 as i32)) as u32), mx_res_addr);
        _regwrite(cfg, (((5595 as i32)) as u32), (((2 as i32)) as u32));
        _regwrite(cfg, (((5597 as i32)) as u32), (((65800 as i32)) as u32));
        _regwrite(cfg, (((5598 as i32)) as u32), cx_res_addr);
        if (((((adreno_is_a618(adreno_dev)) != 0) || ((adreno_is_a619(adreno_dev)) != 0))) || ((adreno_is_a650_family(adreno_dev)) != 0)) {
            _regwrite(cfg, (((5599 as i32)) as u32), (((2 as i32)) as u32));
        } else {
            _regwrite(cfg, (((5599 as i32)) as u32), (((3 as i32)) as u32));
        }
        _regwrite(cfg, (((5601 as i32)) as u32), (((65800 as i32)) as u32));
        _regwrite(cfg, (((5602 as i32)) as u32), xo_resource_addr);
        _regwrite(cfg, (((5603 as i32)) as u32), (((3 as i32)) as u32));
        if (((vrm_resource_addr) != 0) && ((adreno_is_a620(adreno_dev)) != 0)) {
            _regwrite(cfg, (((5605 as i32)) as u32), (((65800 as i32)) as u32));
            _regwrite(cfg, (((5606 as i32)) as u32), ((vrm_resource_addr).wrapping_add((((4 as i32)) as u32))));
            _regwrite(cfg, (((5607 as i32)) as u32), (((1 as i32)) as u32));
        }
    } // label: done
    _regwrite(cfg, (((4424 as i32)) as u32), (0 as u32));
    _regwrite(cfg, (((4416 as i32)) as u32), (2147483649 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
    0 as i32
}

// source line 548
unsafe extern "C" fn a6xx_gmu_power_config(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    gmu_core_regwrite(device, (((128015 as i32)) as u32), (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((128000 as i32)) as u32), (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((128001 as i32)) as u32), (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((129216 as i32)) as u32), (((163841024 as i32)) as u32));
    if (((*(gmu)).idle_level) == ((((3 as i32)) as u32))) {
        gmu_core_regwrite(device, (((129217 as i32)) as u32), (((((655360 as u64)) | ((((*(adreno_dev)).ifpc_hyst) as u64)))) as u32));
        gmu_core_regrmw(device, (((129216 as i32)) as u32), (((3 as u64)) as u32), (((3 as u64)) as u32));
        gmu_core_regwrite(device, (((129218 as i32)) as u32), (((((655360 as u64)) | ((((*(adreno_dev)).ifpc_hyst) as u64)))) as u32));
        gmu_core_regrmw(device, (((129216 as i32)) as u32), (((5 as u64)) as u32), (((5 as u64)) as u32));
    }
    gmu_core_regrmw(device, (((129256 as i32)) as u32), (((3857 as u64)) as u32), (((3857 as u64)) as u32));
}

// source line 580
unsafe extern "C" fn gmu_ao_sync_event(mut adreno_dev: *mut adreno_device) {
    let mut flags: u64 = 0 as u64;
    let mut ticks: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = arch_local_irq_save();
        }
    }
    ticks = a6xx_read_alwayson(adreno_dev);
    trace_gmu_ao_sync(ticks);
    {
        {
            (1 as i32);
            {
            }
            arch_local_irq_restore(flags);
        }
    }
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_disable_gdsc(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    { let mut __ret_warn_on: i32 = (((!((!(((!((*(pwr)).gmu_cx_pd).is_null()) && (((((((*(adreno_dev)).quirks) as u64)) & ((512 as u64)))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_a6xx_gmu_87();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if ((!((*(pwr)).cx_regulator).is_null()) && (((((((*(adreno_dev)).quirks) as u64)) & ((512 as u64)))) != 0)) {
        regulator_set_mode((*(pwr)).cx_regulator, (((4 as i32)) as u32));
    }
    kgsl_pwrctrl_disable_cx_gdsc(device);
    if ((!((*(pwr)).cx_regulator).is_null()) && (((((((*(adreno_dev)).quirks) as u64)) & ((512 as u64)))) != 0)) {
        regulator_set_mode((*(pwr)).cx_regulator, (((2 as i32)) as u32));
    }
}

// source line 613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_device_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut val: u32 = (((256 as i32)) as u32);
    let mut mask: u32 = (((511 as i32)) as u32);
    gmu_core_reset_trace_header((((&raw mut (*(gmu)).trace)) as *mut kgsl_gmu_trace));
    gmu_ao_sync_event(adreno_dev);
    if ((((*(gmu)).ver).core) <= ((((536936452 as i32)) as u32))) {
        val = (3133078222 as u32);
        mask = (4294967295 as u32);
    }
    gmu_core_regwrite(device, (((129024 as i32)) as u32), (0 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (gmu_core_timed_poll_check(device, (((129052 as i32)) as u32), val, (((100 as i32)) as u32), mask)) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU doesn't boot\n\0".as_ptr()) as *const u8));
 };
        gmu_core_fault_snapshot(device, (((1 as i32)) as u32));
        return ((110 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_hfi_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    gmu_core_regwrite(device, (((129414 as i32)) as u32), (((1 as i32)) as u32));
    if (gmu_core_timed_poll_check(device, (((129408 as i32)) as u32), (((1 as u64)) as u32), (((100 as i32)) as u32), (((1 as u64)) as u32))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU HFI init failed\n\0".as_ptr()) as *const u8));
 };
        gmu_core_fault_snapshot(device, (((2 as i32)) as u32));
        return ((110 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 670
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rscc_wakeup_sequence(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut val: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_error_rsc: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_a6xx_gmu(adreno_dev);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return (0 as i32);
        }
        if (((adreno_is_a662(adreno_dev)) != 0) || ((adreno_is_a621(adreno_dev)) != 0)) {
            gmu_core_regread(device, (((156993 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
        } else {
            if (((adreno_is_a660({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })) != 0) || ((adreno_is_a663(adreno_dev)) != 0)) {
                gmu_core_regread(device, (((148835 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
            } else {
                gmu_core_regread(device, (((148802 as i32)) as u32), (((((&raw mut (val))) as *mut i32)) as *mut u32));
            }
        }
        if (!((((val) & ((1 as i32)))) != 0)) {
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_rscc_wakeup_sequence\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_info((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMEM CLAMP IO not set while GFX rail off\n\0".as_ptr()) as *const u8));
 };
            }
        }
        gmu_core_regwrite(device, (((146183 as i32)) as u32), (((2 as u64)) as u32));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if (gmu_core_timed_poll_check(device, (((146184 as i32)) as u32), (((2 as u64)) as u32), (((100 as i32)) as u32), (((2 as u64)) as u32))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Failed to do GPU RSC power on\n\0".as_ptr()) as *const u8));
 };
            return ((110 as i32)).wrapping_neg();
        }
        if (timed_poll_check_rscc(device, (((257 as i32)) as u32), (0 as u32), (((100 as i32)) as u32), (4294967295 as u32))) != 0 {
            break '__lbl_error_rsc;
        }
        gmu_core_regwrite(device, (((146183 as i32)) as u32), (0 as u32));
        clear_bit((((3 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        return (0 as i32);
    } // label: error_rsc
    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GPU RSC sequence stuck in waking up GPU\n\0".as_ptr()) as *const u8));
 };
    return ((110 as i32)).wrapping_neg();
    0 as i32
}

// source line 726
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rscc_sleep_sequence(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut ret: i32 = 0 as i32;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    gmu_core_regwrite(device, (((129024 as i32)) as u32), (((1 as i32)) as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    gmu_core_regread(device, (((129281 as i32)) as u32), (((&raw mut (*(gmu)).log_wptr_retention)) as *mut u32));
    gmu_core_regwrite(device, (((146183 as i32)) as u32), (((1 as i32)) as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    ret = timed_poll_check_rscc(device, (((4 as i32)) as u32), (((65536 as u64)) as u32), (((100 as i32)) as u32), (((65536 as u64)) as u32));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GPU RSC power off fail\n\0".as_ptr()) as *const u8));
 };
        return ((110 as i32)).wrapping_neg();
    }
    gmu_core_regwrite(device, (((146183 as i32)) as u32), (0 as u32));
    if (*(adreno_dev)).lm_enabled {
        gmu_core_regwrite(device, (((146198 as i32)) as u32), (0 as u32));
    }
    set_bit((((3 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 770
unsafe extern "C" fn find_gmu_memdesc(mut gmu: *mut a6xx_gmu_device, mut addr: u32, mut size: u32) -> *mut kgsl_memdesc {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(gmu)).global_entries))) { break '__kf_loop_1; }
            let mut md: *mut kgsl_memdesc = (((((((&raw mut (*(gmu)).gmu_globals)) as *mut kgsl_memdesc)).wrapping_offset((i) as isize))) as *mut kgsl_memdesc);
            if ((((addr) >= ((*(md)).gmuaddr))) && (((((((addr).wrapping_add(size))) as u64)) <= ((((((*(md)).gmuaddr) as u64)).wrapping_add((*(md)).size)))))) {
                return md;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
}

// source line 786
unsafe extern "C" fn find_vma_block(mut gmu: *mut a6xx_gmu_device, mut addr: u32, mut size: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(gmu)).num_vmas))) { break '__kf_loop_1; }
            let mut vma: *mut gmu_vma_entry = (((((*(gmu)).vma).wrapping_offset((i) as isize))) as *mut gmu_vma_entry);
            if ((((addr) >= ((*(vma)).start))) && (((((addr).wrapping_add(size))) <= ((((*(vma)).start).wrapping_add((*(vma)).size)))))) {
                return i;
            }
        }
    }
    return ((2 as i32)).wrapping_neg();
}

// source line 803
unsafe extern "C" fn _load_legacy_gmu_fw(mut device: *mut kgsl_device, mut gmu: *mut a6xx_gmu_device) -> i32 {
    let mut fw: *const firmware = (*(gmu)).fw_image;
    if (((*(fw)).size) > ((((32768 as i32)) as u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    gmu_core_blkwrite(device, (((111616 as i32)) as u32), (((*(fw)).data) as *const core::ffi::c_void), (*(fw)).size);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 819
unsafe extern "C" fn load_tcm(mut adreno_dev: *mut adreno_device, mut src: *const u8, mut tcm_start: u32, mut base: u32, mut blk: *const gmu_block_header) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut tcm_offset: u32 = ((((((tcm_start) as u64)).wrapping_add({ let __a: u64 = (((((*(blk)).addr).wrapping_sub(base))) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
    let mut addr: *mut core::ffi::c_void = kgsl_regmap_virt((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), tcm_offset);
    memcpy_toio(((addr) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), (((*(blk)).size) as u64));
}

// source line 829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_load_fw(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut fw: *const u8 = (*((*(gmu)).fw_image)).data;
    if (((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0)) {
        return _load_legacy_gmu_fw((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), gmu);
    }
    '__kf_loop_1: while ((fw) < (((*((*(gmu)).fw_image)).data).wrapping_offset(((*((*(gmu)).fw_image)).size) as isize))) {
        let mut blk: *const gmu_block_header = ((fw) as *const gmu_block_header);
        let mut id: i32 = 0 as i32;
        { let __old = fw; let __nv = __old.wrapping_offset(((16u64)) as isize); fw = __nv; __nv };
        if (((*(blk)).size) == ((0 as u32))) {
            continue '__kf_loop_1;
        }
        id = find_vma_block(gmu, (*(blk)).addr, (*(blk)).size);
        if ((id) < ((0 as i32))) {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unknown block in GMU FW addr:0x%x size:0x%x\n\0".as_ptr()) as *const u8), (*(blk)).addr, (*(blk)).size);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((id) == ((0 as i32))) {
            load_tcm(adreno_dev, fw, (((111616 as i32)) as u32), ((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).start, blk);
        } else {
            if ((id) == ((2 as i32))) {
                load_tcm(adreno_dev, fw, (((115712 as i32)) as u32), ((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).start, blk);
            } else {
                let mut md: *mut kgsl_memdesc = find_gmu_memdesc(gmu, (*(blk)).addr, (*(blk)).size);
                if (!(!(md).is_null())) {
                    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"No backing memory for GMU FW block addr:0x%x size:0x%x\n\0".as_ptr()) as *const u8), (*(blk)).addr, (*(blk)).size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                memcpy(((((*(md)).hostptr) as *mut u8).wrapping_offset(((((*(blk)).addr).wrapping_sub((*(md)).gmuaddr))) as isize) as *mut core::ffi::c_void), ((fw) as *const core::ffi::c_void), (((*(blk)).size) as u64));
            }
        }
        { let __old = fw; let __nv = __old.wrapping_offset(((*(blk)).size) as isize); fw = __nv; __nv };
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 889
unsafe extern "C" fn oob_to_str(mut req: u32) -> *const u8 {
    if ((req) == ((0 as u32))) {
        return ((b"oob_gpu\0".as_ptr()) as *const u8);
    } else {
        if ((req) == ((((1 as i32)) as u32))) {
            return ((b"oob_perfcntr\0".as_ptr()) as *const u8);
        } else {
            if ((req) == ((((6 as i32)) as u32))) {
                return ((b"oob_boot_slumber\0".as_ptr()) as *const u8);
            } else {
                if ((req) == ((((7 as i32)) as u32))) {
                    return ((b"oob_dcvs\0".as_ptr()) as *const u8);
                }
            }
        }
    }
    return ((b"unknown\0".as_ptr()) as *const u8);
}

// source line 902
unsafe extern "C" fn trigger_reset_recovery(mut adreno_dev: *mut adreno_device, mut req: u32) {
    if ((req) != ((((1 as i32)) as u32))) {
        return;
    }
    adreno_scheduler_fault(adreno_dev, (((128 as u64)) as u32));
}

// source line 915
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_oob_set(mut device: *mut kgsl_device, mut req: u32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    let mut set: i32 = 0 as i32;
    let mut check: i32 = 0 as i32;
    if ((((req) == ((((1 as i32)) as u32)))) && (({ let __lp = ((&raw mut (*(gmu)).num_oob_perfcntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0)) {
        return (0 as i32);
    }
    if (((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0)) {
        set = (((((1 as u64)) << ((((req).wrapping_add((((16 as i32)) as u32)))) as u32))) as i32);
        check = (((((1 as u64)) << ((((req).wrapping_add((((24 as i32)) as u32)))) as u32))) as i32);
    } else {
        if ((req) >= ((((6 as i32)) as u32))) {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unsupported OOB request %s\n\0".as_ptr()) as *const u8), oob_to_str(req));
 };
            return ((22 as i32)).wrapping_neg();
        }
        set = (((((1 as u64)) << (((((((30 as i32)) as u32)).wrapping_sub(((req).wrapping_mul((((2 as i32)) as u32)))))) as u32))) as i32);
        check = (((((1 as u64)) << (((((((31 as i32)) as u32)).wrapping_sub(req))) as u32))) as i32);
    }
    gmu_core_regwrite(device, (((129428 as i32)) as u32), ((set) as u32));
    if (gmu_core_timed_poll_check(device, (((129426 as i32)) as u32), ((check) as u32), (((100 as i32)) as u32), ((check) as u32))) != 0 {
        if ((req) == ((((1 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(gmu)).num_oob_perfcntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        ret = ((110 as i32)).wrapping_neg();
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"OOB request %s timed out\n\0".as_ptr()) as *const u8), oob_to_str(req));
    __kabi_asm_msm_kgsl_adreno_a6xx_gmu_88();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        gmu_core_fault_snapshot(device, (((3 as i32)) as u32));
        trigger_reset_recovery(adreno_dev, req);
    }
    gmu_core_regwrite(device, (((129425 as i32)) as u32), ((check) as u32));
    trace_kgsl_gmu_oob_set(((set) as u32));
    return ret;
}

// source line 962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_oob_clear(mut device: *mut kgsl_device, mut req: u32) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut clear: i32 = 0 as i32;
    if ((((req) == ((((1 as i32)) as u32)))) && (({ let __lp = ((&raw mut (*(gmu)).num_oob_perfcntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0)) {
        return;
    }
    if (((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0)) {
        clear = (((((1 as u64)) << ((((req).wrapping_add((((24 as i32)) as u32)))) as u32))) as i32);
    } else {
        clear = (((((1 as u64)) << (((((((31 as i32)) as u32)).wrapping_sub(((req).wrapping_mul((((2 as i32)) as u32)))))) as u32))) as i32);
        if ((req) >= ((((6 as i32)) as u32))) {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unsupported OOB clear %s\n\0".as_ptr()) as *const u8), oob_to_str(req));
 };
            return;
        }
    }
    gmu_core_regwrite(device, (((129428 as i32)) as u32), ((clear) as u32));
    trace_kgsl_gmu_oob_clear(((clear) as u32));
}

// source line 987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_irq_enable(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hfi: *mut a6xx_hfi = (((&raw mut (*(gmu)).hfi)) as *mut a6xx_hfi);
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((146180 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (((!((32774 as u64)))) as u32));
    gmu_core_regwrite(device, (((146182 as i32)) as u32), (((!((41 as u64)))) as u32));
    enable_irq((((*(hfi)).irq) as u32));
    enable_irq((((*(gmu)).irq) as u32));
}

// source line 1008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_irq_disable(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hfi: *mut a6xx_hfi = (((&raw mut (*(gmu)).hfi)) as *mut a6xx_hfi);
    disable_irq((((*(gmu)).irq) as u32));
    disable_irq((((*(hfi)).irq) as u32));
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((146182 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((146180 as i32)) as u32), (4294967295 as u32));
}

// source line 1027
unsafe extern "C" fn a6xx_gmu_hfi_start_msg(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut req: hfi_start_cmd = core::mem::zeroed::<hfi_start_cmd>();
    if (!(((((((*(adreno_dev)).quirks) as u64)) & ((32 as u64)))) != 0)) {
        let mut ret: i32 = _CMD_MSG_HDR((((&raw mut (req).hdr)) as *mut u32), (10 as i32), (4u64));
        if (ret) != 0 {
            return ret;
        }
        return a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (req))) as *mut hfi_start_cmd)) as *mut core::ffi::c_void), (((4u64)) as u32));
    }
    return (0 as i32);
}

// source line 1063
unsafe extern "C" fn a6xx_gmu_dcvs_nohfi(mut device: *mut kgsl_device, mut perf_idx: u32, mut bw_idx: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    gmu_core_regwrite(device, (((117756 as i32)) as u32), (0 as u32));
    gmu_core_regwrite(device, (((117757 as i32)) as u32), ((((perf_idx) & ((((255 as i32)) as u32)))) | ((((805306368 as i32)) as u32))));
    gmu_core_regwrite(device, (((117758 as i32)) as u32), ((((((bw_idx) & ((((4095 as i32)) as u32)))) << (((12 as i32)) as u32))) | (((bw_idx) & ((((4095 as i32)) as u32))))));
    ret = a6xx_gmu_oob_set(device, (((7 as i32)) as u32));
    if ((ret) == ((0 as i32))) {
        gmu_core_regread(device, (((117759 as i32)) as u32), (((((&raw mut (ret))) as *mut i32)) as *mut u32));
    }
    a6xx_gmu_oob_clear(device, (((7 as i32)) as u32));
    return ret;
}

// source line 1097
unsafe extern "C" fn a6xx_complete_rpmh_votes(mut adreno_dev: *mut adreno_device, mut timeout: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut count: i32 = (((if (adreno_is_a650_family(adreno_dev)) != 0 { (10 as u64) } else { (((4 as i32)) as u64) })) as i32);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            { let __old = ret; let __nv = (__old | (timed_poll_check_rscc(device, (*((((&raw mut (a6xx_rscc_tcsm_drv0_status_reglist))) as *mut u32)).wrapping_offset((i) as isize)), (((1 as u64)) as u32), timeout, (((1 as u64)) as u32)))); ret = __nv; __nv };
        }
    }
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"RPMH votes timedout: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 1122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_sptprac_enable(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (((!((adreno_is_a630(adreno_dev)) != 0))) && ((!((adreno_is_a615_family(adreno_dev)) != 0)))) {
        return (0 as i32);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    gmu_core_regwrite(device, (((108673 as i32)) as u32), (((7831552 as i32)) as u32));
    if (gmu_core_timed_poll_check(device, (((129232 as i32)) as u32), (((8 as u64)) as u32), (((10 as i32)) as u32), (((8 as u64)) as u32))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"power on SPTPRAC fail\n\0".as_ptr()) as *const u8));
 };
        gmu_core_fault_snapshot(device, (0 as u32));
        return ((110 as i32)).wrapping_neg();
    }
    set_bit((((8 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 1155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_sptprac_disable(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (((!((adreno_is_a630(adreno_dev)) != 0))) && ((!((adreno_is_a615_family(adreno_dev)) != 0)))) {
        return;
    }
    if (!(test_and_clear_bit((((8 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64)))) {
        return;
    }
    gmu_core_regrmw(device, (((148483 as i32)) as u32), (0 as u32), (((2048 as u64)) as u32));
    gmu_core_regwrite(device, (((108673 as i32)) as u32), (((7831553 as i32)) as u32));
    if (gmu_core_timed_poll_check(device, (((129232 as i32)) as u32), (((4 as u64)) as u32), (((10 as i32)) as u32), (((4 as u64)) as u32))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"power off SPTPRAC fail\n\0".as_ptr()) as *const u8));
 };
    }
}

// source line 1190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_gx_is_on(mut adreno_dev: *mut adreno_device) -> bool {
    let mut val: u32 = 0 as u32;
    gmu_core_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129232 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    return (!((((((val) as u64)) & ((192 as u64)))) != 0));
}

// source line 1199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a619_holi_gx_is_on(mut adreno_dev: *mut adreno_device) -> bool {
    let mut val: u32 = 0 as u32;
    gmu_core_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129232 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    return (!((((((val) as u64)) & ((192 as u64)))) != 0));
}

// source line 1208
unsafe extern "C" fn a6xx_gmu_rpmh_pwr_state_is_active(mut device: *mut kgsl_device) -> bool {
    let mut val: u32 = 0 as u32;
    gmu_core_regread(device, (((129260 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    return ((if ((val) == ((0 as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 1222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_sptprac_is_on(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut val: u32 = 0 as u32;
    if (((!((adreno_is_a630(adreno_dev)) != 0))) && ((!((adreno_is_a615_family(adreno_dev)) != 0)))) {
        return ((1 as i32)) != 0;
    }
    if (adreno_is_a619_holi(adreno_dev)) != 0 {
        kgsl_regread(device, (((129232 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    } else {
        gmu_core_regread(device, (((129232 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    }
    return (!((((((val) as u64)) & ((20 as u64)))) != 0));
}

// source line 1245
unsafe extern "C" fn a6xx_gmu_gfx_rail_on(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut perf_idx: u32 = ((((core::ptr::read_unaligned(((&raw mut (((*(gmu)).hfi).dcvs_table).gpu_level_num)) as *const u32)).wrapping_sub((*(pwr)).default_pwrlevel))).wrapping_sub((((1 as i32)) as u32)));
    let mut default_opp: u32 = core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(gmu)).hfi).dcvs_table).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((perf_idx) as isize))).vote)) as *const u32);
    gmu_core_regwrite(device, (((117752 as i32)) as u32), (0 as u32));
    gmu_core_regwrite(device, (((117753 as i32)) as u32), ((default_opp) & ((((255 as i32)) as u32))));
    gmu_core_regwrite(device, (((117754 as i32)) as u32), ((((default_opp) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))));
    a6xx_rdpm_mx_freq_update(gmu, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(gmu)).hfi).dcvs_table).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((perf_idx) as isize))).freq)) as *const u32));
    return a6xx_gmu_oob_set(device, (((6 as i32)) as u32));
}

// source line 1267
unsafe extern "C" fn idle_trandition_complete(mut idle_level: u32, mut gmu_power_reg: u32, mut sptprac_clk_reg: u32) -> bool {
    if ((idle_level) != (gmu_power_reg)) {
        return ((0 as i32)) != 0;
    }
    if ((((idle_level) == ((((3 as i32)) as u32)))) && ((!((((((sptprac_clk_reg) as u64)) & ((192 as u64)))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1280
unsafe extern "C" fn idle_level_name(mut level: i32) -> *const u8 {
    if ((level) == ((0 as i32))) {
        return ((b"GPU_HW_ACTIVE\0".as_ptr()) as *const u8);
    } else {
        if ((level) == ((3 as i32))) {
            return ((b"GPU_HW_IFPC\0".as_ptr()) as *const u8);
        }
    }
    return ((b"\0".as_ptr()) as *const u8);
}

// source line 1290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_wait_for_lowest_idle(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut reg: u32 = 0 as u32;
    let mut reg1: u32 = 0 as u32;
    let mut reg2: u32 = 0 as u32;
    let mut reg3: u32 = 0 as u32;
    let mut reg4: u32 = 0 as u32;
    let mut reg5: u32 = 0 as u32;
    let mut reg6: u32 = 0 as u32;
    let mut reg7: u32 = 0 as u32;
    let mut reg8: u32 = 0 as u32;
    let mut t: u64 = 0 as u64;
    let mut ts1: u64 = 0 as u64;
    let mut ts2: u64 = 0 as u64;
    let mut ts3: u64 = 0 as u64;
    ts1 = a6xx_read_alwayson(adreno_dev);
    t = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((100 as i32)) as u32))));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            gmu_core_regread(device, (((129260 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
            gmu_core_regread(device, (((129232 as i32)) as u32), (((&raw mut (reg1))) as *mut u32));
            if idle_trandition_complete((*(gmu)).idle_level, reg, reg1) {
                return (0 as i32);
            }
            usleep_range((((10 as i32)) as u64), (((100 as i32)) as u64));
        }
        if !((!(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((t).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64)))))))) { break '__kf_loop_1; }
    }
    ts2 = a6xx_read_alwayson(adreno_dev);
    gmu_core_regread(device, (((129260 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    gmu_core_regread(device, (((129232 as i32)) as u32), (((&raw mut (reg1))) as *mut u32));
    if idle_trandition_complete((*(gmu)).idle_level, reg, reg1) {
        return (0 as i32);
    }
    ts3 = a6xx_read_alwayson(adreno_dev);
    gmu_core_regread(device, (((146188 as i32)) as u32), (((&raw mut (reg2))) as *mut u32));
    gmu_core_regread(device, (((146197 as i32)) as u32), (((&raw mut (reg3))) as *mut u32));
    gmu_core_regread(device, (((129219 as i32)) as u32), (((&raw mut (reg4))) as *mut u32));
    gmu_core_regread(device, (((146198 as i32)) as u32), (((&raw mut (reg5))) as *mut u32));
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"----------------------[ GMU error ]----------------------\n\0".as_ptr()) as *const u8));
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Timeout waiting for lowest idle level %s\n\0".as_ptr()) as *const u8), idle_level_name((((*(gmu)).idle_level) as i32)));
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Start: %llx (absolute ticks)\n\0".as_ptr()) as *const u8), ts1);
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Poll: %llx (ticks relative to start)\n\0".as_ptr()) as *const u8), ((ts2).wrapping_sub(ts1)));
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Retry: %llx (ticks relative to poll)\n\0".as_ptr()) as *const u8), ((ts3).wrapping_sub(ts2)));
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"RPMH_POWER_STATE=%x SPTPRAC_PWR_CLK_STATUS=%x\n\0".as_ptr()) as *const u8), reg, reg1);
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"CX_BUSY_STATUS=%x\n\0".as_ptr()) as *const u8), reg2);
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"RBBM_INT_UNMASKED_STATUS=%x PWR_COL_KEEPALIVE=%x\n\0".as_ptr()) as *const u8), reg3, reg4);
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"A6XX_GMU_AO_SPARE_CNTL=%x\n\0".as_ptr()) as *const u8), reg5);
 };
    if (adreno_is_a660(adreno_dev)) != 0 {
        let mut val: u32 = 0 as u32;
        gmu_core_regread(device, (((129220 as i32)) as u32), (((&raw mut (val))) as *mut u32));
        { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"PWR_COL_PREEMPT_KEEPALIVE=%x\n\0".as_ptr()) as *const u8), val);
 };
    }
    if (!((((((reg1) as u64)) & ((192 as u64)))) != 0)) {
        kgsl_regread(device, (((2085 as i32)) as u32), (((&raw mut (reg6))) as *mut u32));
        kgsl_regread(device, (((2066 as i32)) as u32), (((&raw mut (reg7))) as *mut u32));
        kgsl_regread(device, (((2208 as i32)) as u32), (((&raw mut (reg8))) as *mut u32));
        { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"A6XX_CP_STATUS_1=%x\n\0".as_ptr()) as *const u8), reg6);
 };
        { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"CP2GMU_STATUS=%x CONTEXT_SWITCH_CNTL=%x\n\0".as_ptr()) as *const u8), reg7, reg8);
 };
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_a6xx_gmu_89();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    gmu_core_fault_snapshot(device, (((12 as i32)) as u32));
    return ((110 as i32)).wrapping_neg();
}

// source line 1379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_wait_for_idle(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status2: u32 = 0 as u32;
    let mut ts1: u64 = a6xx_read_alwayson(adreno_dev);
    if (gmu_core_timed_poll_check(device, (((146188 as i32)) as u32), (0 as u32), (((100 as i32)) as u32), (((1073741824 as u64)) as u32))) != 0 {
        gmu_core_regread(device, (((146189 as i32)) as u32), (((&raw mut (status2))) as *mut u32));
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU not idling: status2=0x%x %llx %llx\n\0".as_ptr()) as *const u8), status2, ts1, a6xx_read_alwayson({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }));
 };
        gmu_core_fault_snapshot(device, (((13 as i32)) as u32));
        return ((110 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_version_info(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    gmu_core_regread(device, (((119800 as i32)) as u32), (((&raw mut ((*(gmu)).ver).core)) as *mut u32));
    gmu_core_regread(device, (((119801 as i32)) as u32), (((&raw mut ((*(gmu)).ver).core_dev)) as *mut u32));
    gmu_core_regread(device, (((119802 as i32)) as u32), (((&raw mut ((*(gmu)).ver).pwr)) as *mut u32));
    gmu_core_regread(device, (((119803 as i32)) as u32), (((&raw mut ((*(gmu)).ver).pwr_dev)) as *mut u32));
    gmu_core_regread(device, (((119804 as i32)) as u32), (((&raw mut ((*(gmu)).ver).hfi)) as *mut u32));
}

// source line 1422
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_itcm_shadow(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut i: u32 = 0 as u32;
    let mut dest: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if !((*(gmu)).itcm_shadow).is_null() {
        return (0 as i32);
    }
    (*(gmu)).itcm_shadow = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).size) as u64));
    {
    }
} else {
    _res = vzalloc_noprof(((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).size) as u64));
}
_res } };
    if (!(!((*(gmu)).itcm_shadow).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    dest = (((*(gmu)).itcm_shadow) as *mut u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).size) >> (((2 as i32)) as u32))))) { break '__kf_loop_1; }
            gmu_core_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((((111616 as i32)) as u32)).wrapping_add(i)), { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old });
        }
    }
    return (0 as i32);
}

// source line 1444
unsafe extern "C" fn a6xx_gmu_enable_throttle_counters(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut val: u32 = 0 as u32;
    if (!(((((((*(adreno_dev)).lm_enabled) as i32)) != 0) || (((((*(adreno_dev)).bcl_enabled) as i32)) != 0)))) {
        return;
    }
    if (*(adreno_dev)).lm_enabled {
        if (((adreno_is_a620(adreno_dev)) != 0) || ((adreno_is_a650(adreno_dev)) != 0)) {
            val = (((253104128 as i32)) as u32);
        } else {
            val = (((420810752 as i32)) as u32);
        }
    } else {
        val = (((420942592 as i32)) as u32);
    }
    gmu_core_regrmw(device, (((129089 as i32)) as u32), (4294967040 as u32), val);
    gmu_core_regwrite(device, (((146198 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 1487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_register_config(mut adreno_dev: *mut adreno_device) {
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu_log_info: u32 = 0 as u32;
    let mut chipid: u32 = (0 as u32);
    atomic_set((((&raw mut (*(gmu)).cm3_fault)) as *mut atomic_t), (0 as i32));
    if (*(a6xx_core)).veto_fal10 {
        gmu_core_regwrite(device, (((129265 as i32)) as u32), (((1 as i32)) as u32));
        gmu_core_regwrite(device, (((129264 as i32)) as u32), (((1 as i32)) as u32));
    }
    gmu_core_regwrite(device, (((129484 as i32)) as u32), (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((129052 as i32)) as u32), (0 as u32));
    gmu_core_regwrite(device, (((129025 as i32)) as u32), (((2 as i32)) as u32));
    gmu_core_regwrite(device, (((129413 as i32)) as u32), (*(((*(gmu)).hfi).hfi_mem)).gmuaddr);
    gmu_core_regwrite(device, (((129412 as i32)) as u32), (((1 as i32)) as u32));
    if ((((*((*(adreno_dev)).gpucore)).features) & ((32768 as u64)))) != 0 {
        gmu_core_regwrite(device, (((146179 as i32)) as u32), (((2 as u64)) as u32));
    }
    gmu_core_regwrite(device, (((146193 as i32)) as u32), ((((-2136995680i128) as i32)) as u32));
    gmu_core_regwrite(device, (((129069 as i32)) as u32), (((16466 as i32)) as u32));
    if (!((adreno_is_a630(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((15429 as i32)) as u32), (0 as u32));
    }
    if (!(IS_ERR_OR_NULL((((*(gmu)).vrb) as *const core::ffi::c_void)))) {
        gmu_core_regwrite(device, (((129488 as i32)) as u32), (*((*(gmu)).vrb)).gmuaddr);
    }
    gmu_core_regwrite(device, (((129281 as i32)) as u32), (*(gmu)).log_wptr_retention);
    chipid = (((((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((((*(adreno_dev)).chipid) as u64)) & ((4278190080 as u64)))) >> (((24 as i32)) as u32)) } }) << (((24 as i32)) as u32))) & ((4278190080 as u64))) } }) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((((*(adreno_dev)).chipid) as u64)) & ((16711680 as u64)))) >> (((16 as i32)) as u32)) } }) << (((16 as i32)) as u32))) & ((16711680 as u64))) } }))) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((((*(adreno_dev)).chipid) as u64)) & ((65280 as u64)))) >> (((8 as i32)) as u32)) } }) << (((12 as i32)) as u32))) & ((61440 as u64))) } }))) | ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((*(adreno_dev)).chipid) as u64)) & ((255 as u64))) } }) << (((8 as i32)) as u32))) & ((3840 as u64))) } }))) as u32);
    if (adreno_is_a660_shima(adreno_dev)) != 0 {
        { let __old = chipid; let __nv = (__old | ((((((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
(((((*(adreno_dev)).chipid) as u64)) & ((255 as u64))) } }) >> (((4 as i32)) as u32))) << (((28 as i32)) as u32))) as u32))); chipid = __nv; __nv };
    }
    gmu_core_regwrite(device, (((129410 as i32)) as u32), chipid);
    gmu_log_info = (((((*((*(gmu)).gmu_log)).gmuaddr) & ((4294963200 as u32)))) | ((((15 as i32)) as u32)));
    gmu_core_regwrite(device, (((129280 as i32)) as u32), gmu_log_info);
    a6xx_gmu_power_config(adreno_dev);
    a6xx_gmu_enable_throttle_counters(adreno_dev);
}

// source line 1582
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reserve_gmu_kernel_block(mut gmu: *mut a6xx_gmu_device, mut addr: u32, mut size: u32, mut vma_id: u32, mut align: u32) -> *mut kgsl_memdesc {
    let mut ret: i32 = 0 as i32;
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut vma: *mut gmu_vma_entry = (((((*(gmu)).vma).wrapping_offset((vma_id) as isize))) as *mut gmu_vma_entry);
    let mut device: *mut kgsl_device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut aligned_size: u32 = ((((size).wrapping_add(((hfi_get_gmu_sz_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((hfi_get_gmu_sz_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))));
    if (((((*(gmu)).global_entries) as u64)) == ((16 as u64))) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    md = (((((((&raw mut (*(gmu)).gmu_globals)) as *mut kgsl_memdesc)).wrapping_offset(((*(gmu)).global_entries) as isize))) as *mut kgsl_memdesc);
    ret = kgsl_allocate_kernel(device, md, ((size) as u64), (0 as u64), (((512 as u64)) as u32));
    if (ret) != 0 {
        memset(((md) as *mut core::ffi::c_void), (0 as i32), (208u64));
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    if (!((addr) != 0)) {
        addr = (((((*(vma)).next_va).wrapping_add(((hfi_get_gmu_va_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((hfi_get_gmu_va_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))));
    }
    ret = gmu_core_map_memdesc(((*(device)).gmu_core).domain, md, ((addr) as u64), (35 as i32));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to map GMU kernel block: addr:0x%08x size:0x%llx :%d\n\0".as_ptr()) as *const u8), addr, (*(md)).size, ret);
 };
        kgsl_sharedmem_free(md);
        memset(((md) as *mut core::ffi::c_void), (0 as i32), (208u64));
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    (*(md)).gmuaddr = addr;
    (*(vma)).next_va = (((*(md)).gmuaddr).wrapping_add(aligned_size));
    { let __lp = ((&raw mut (*(gmu)).global_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return md;
}

// source line 1626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn reserve_gmu_kernel_block_fixed(mut gmu: *mut a6xx_gmu_device, mut addr: u32, mut size: u32, mut vma_id: u32, mut resource: *const u8, mut attrs: i32, mut align: u32) -> *mut kgsl_memdesc {
    let mut ret: i32 = 0 as i32;
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut vma: *mut gmu_vma_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_vma_entry);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut aligned_size: u32 = 0 as u32;
    '__lbl_done: {
        vma = (((((*(gmu)).vma).wrapping_offset((vma_id) as isize))) as *mut gmu_vma_entry);
        device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
        aligned_size = ((((size).wrapping_add(((hfi_get_gmu_sz_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((hfi_get_gmu_sz_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))));
        if (((((*(gmu)).global_entries) as u64)) == ((16 as u64))) {
            return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
        }
        md = (((((((&raw mut (*(gmu)).gmu_globals)) as *mut kgsl_memdesc)).wrapping_offset(((*(gmu)).global_entries) as isize))) as *mut kgsl_memdesc);
        ret = kgsl_memdesc_init_fixed(device, ((*(device)).gmu_core).pdev, resource, md);
        if (ret) != 0 {
            return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_memdesc);
        }
        if (!((addr) != 0)) {
            addr = (((((*(vma)).next_va).wrapping_add(((hfi_get_gmu_va_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((hfi_get_gmu_va_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))));
        }
        if (((((*(vma)).next_va).wrapping_add(aligned_size))) > ((((*(vma)).start).wrapping_add((*(vma)).size)))) {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU mapping too big. available: %d required: %d\n\0".as_ptr()) as *const u8), (((*(vma)).next_va).wrapping_sub((*(vma)).start)), aligned_size);
 };
            md = ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
            break '__lbl_done;
        }
        ret = gmu_core_map_memdesc(((*(device)).gmu_core).domain, md, ((addr) as u64), attrs);
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to map GMU kernel block: addr:0x%08x size:0x%llx :%d\n\0".as_ptr()) as *const u8), addr, (*(md)).size, ret);
 };
            md = ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
            break '__lbl_done;
        }
        (*(md)).gmuaddr = addr;
        (*(vma)).next_va = (((*(md)).gmuaddr).wrapping_add(aligned_size));
        { let __lp = ((&raw mut (*(gmu)).global_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: done
    sg_free_table((*(md)).sgt);
    kfree((((*(md)).sgt) as *const core::ffi::c_void));
    (*(md)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    return md;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc)
}

// source line 1676
unsafe extern "C" fn reserve_entire_vma(mut gmu: *mut a6xx_gmu_device, mut vma_id: u32) -> i32 {
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut start: u32 = ((*((*(gmu)).vma).wrapping_offset((vma_id) as isize))).start;
    let mut size: u32 = ((*((*(gmu)).vma).wrapping_offset((vma_id) as isize))).size;
    md = find_gmu_memdesc(gmu, start, size);
    if !(md).is_null() {
        return (0 as i32);
    }
    md = reserve_gmu_kernel_block(gmu, start, size, vma_id, (0 as u32));
    return PTR_ERR_OR_ZERO(((md) as *const core::ffi::c_void));
}

// source line 1690
unsafe extern "C" fn a6xx_gmu_cache_finalize(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut ret: i32 = 0 as i32;
    if (*(gmu)).preallocations {
        return (0 as i32);
    }
    ret = reserve_entire_vma(gmu, (((1 as i32)) as u32));
    if (ret) != 0 {
        return ret;
    }
    if (!((adreno_is_a650_family(adreno_dev)) != 0)) {
        ret = reserve_entire_vma(gmu, (((3 as i32)) as u32));
        if (ret) != 0 {
            return ret;
        }
    }
    md = reserve_gmu_kernel_block(gmu, (0 as u32), (((4096 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
    if __kforge_is_err(((md) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((md) as *const core::ffi::c_void))) as i32);
    }
    (*(gmu)).preallocations = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 1719
unsafe extern "C" fn a6xx_gmu_process_prealloc(mut gmu: *mut a6xx_gmu_device, mut blk: *mut gmu_block_header) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut id: i32 = find_vma_block(gmu, (*(blk)).addr, (*(blk)).value);
    if ((id) < ((0 as i32))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Invalid prealloc block addr: 0x%x value:%d\n\0".as_ptr()) as *const u8), (*(blk)).addr, (*(blk)).value);
 };
        return id;
    }
    if ((((((id) == ((0 as i32)))) || (((id) == ((2 as i32)))))) || (((id) == ((6 as i32))))) {
        return (0 as i32);
    }
    md = find_gmu_memdesc(gmu, (*(blk)).addr, (*(blk)).value);
    if ((md) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc))) {
        return (0 as i32);
    }
    md = reserve_gmu_kernel_block(gmu, (*(blk)).addr, (*(blk)).value, ((id) as u32), (0 as u32));
    if __kforge_is_err(((md) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((md) as *const core::ffi::c_void))) as i32);
    }
    (*(gmu)).preallocations = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 1752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_parse_fw(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut blk: *mut gmu_block_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_block_header);
    let mut ret: i32 = 0 as i32;
    let mut offset: i32 = (0 as i32);
    if (!(!((*(gmu)).fw_image).is_null())) {
        if (((*(a6xx_core)).gmufw_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
            return ((22 as i32)).wrapping_neg();
        }
        ret = request_firmware((((&raw mut (*(gmu)).fw_image)) as *mut *const firmware), (*(a6xx_core)).gmufw_name, gmu_pdev_dev);
        if (ret) != 0 {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"request_firmware (%s) failed: %d\n\0".as_ptr()) as *const u8), (*(a6xx_core)).gmufw_name, ret);
 };
            return ret;
        }
    }
    '__kf_loop_1: while ((((offset) as u64)) < ((*((*(gmu)).fw_image)).size)) {
        blk = (((((((*((*(gmu)).fw_image)).data).wrapping_offset((offset) as isize))) as *const u8)) as *mut gmu_block_header);
        if ((((((offset) as u64)).wrapping_add((16u64)))) > ((*((*(gmu)).fw_image)).size)) {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Invalid FW Block\n\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((*(blk)).size) != 0 {
            break '__kf_loop_1;
        }
        { let __old = offset; let __nv = __old.wrapping_add((((16u64)) as i32)); offset = __nv; __nv };
        if (((((*(blk)).r#type) == ((((1 as i32)) as u32)))) || ((((*(blk)).r#type) == ((((7 as i32)) as u32))))) {
            ret = a6xx_gmu_process_prealloc(gmu, blk);
            if (ret) != 0 {
                return ret;
            }
        }
    }
    return (0 as i32);
}

// source line 1806
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_memory_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    if (((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0)) {
        if IS_ERR_OR_NULL((((*(gmu)).dump_mem) as *const core::ffi::c_void)) {
            (*(gmu)).dump_mem = reserve_gmu_kernel_block(gmu, (0 as u32), (((16384 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
        }
        if __kforge_is_err((((*(gmu)).dump_mem) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err((((*(gmu)).dump_mem) as *const core::ffi::c_void))) as i32);
        }
    }
    if IS_ERR_OR_NULL((((*(gmu)).gmu_log) as *const core::ffi::c_void)) {
        (*(gmu)).gmu_log = reserve_gmu_kernel_block(gmu, (0 as u32), (((65536 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
    }
    return PTR_ERR_OR_ZERO((((*(gmu)).gmu_log) as *const core::ffi::c_void));
}

// source line 1827
unsafe extern "C" fn a6xx_gmu_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = a6xx_gmu_parse_fw(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_gmu_cache_finalize(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_gmu_memory_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    return a6xx_hfi_init(adreno_dev);
}

// source line 1849
unsafe extern "C" fn a6xx_gmu_pwrctrl_suspend(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    a6xx_gmu_sptprac_disable(adreno_dev);
    if (((((adreno_is_a662(adreno_dev)) != 0) || ((adreno_is_a621(adreno_dev)) != 0))) || ((adreno_is_a635(adreno_dev)) != 0)) {
        gmu_core_regwrite(device, (((129265 as i32)) as u32), (((1 as i32)) as u32));
    }
    a6xx_complete_rpmh_votes(adreno_dev, (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((146196 as i32)) as u32), (((7 as i32)) as u32));
    gmu_core_regwrite(device, (((146192 as i32)) as u32), (0 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    gmu_core_regwrite(device, (((129024 as i32)) as u32), (((1 as i32)) as u32));
    if (!((adreno_is_a630(adreno_dev)) != 0)) {
        if a6xx_gmu_gx_is_on(adreno_dev) {
            kgsl_regwrite(device, (((22 as i32)) as u32), (((1 as u64)) as u32));
            adreno_wait_for_halt_ack(device, (23 as i32), (((1 as u64)) as u32));
        }
        a6xx_halt_gbif(adreno_dev);
        kgsl_regwrite(device, (((15429 as i32)) as u32), (0 as u32));
    }
    if (((((a6xx_gmu_gx_is_on(adreno_dev)) as i32)) != 0) && ((((a6xx_gmu_rpmh_pwr_state_is_active(device)) as i32)) != 0)) {
        kgsl_regwrite(device, (((67 as i32)) as u32), (((1 as i32)) as u32));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    udelay((((100 as i32)) as u64));
    if (!(a6xx_gmu_gx_is_on(adreno_dev))) {
        return;
    }
    kgsl_pwrctrl_enable_gx_gdsc(device);
    if (adreno_is_a660(adreno_dev)) != 0 {
        gmu_core_regrmw(device, (((157697 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        ndelay((((520 as i32)) as u64));
    }
    kgsl_pwrctrl_disable_gx_gdsc(device);
    if (adreno_is_a660(adreno_dev)) != 0 {
        gmu_core_regrmw(device, (((157697 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32));
    }
    if a6xx_gmu_gx_is_on(adreno_dev) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"gx is stuck on\n\0".as_ptr()) as *const u8));
 };
    }
}

// source line 1946
unsafe extern "C" fn a6xx_gmu_notify_slumber(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut bus_level: i32 = 0 as i32;
    let mut perf_idx: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut state: i32 = 0 as i32;
    let mut req: hfi_prep_slumber_cmd = core::mem::zeroed::<hfi_prep_slumber_cmd>();
    '__lbl_out: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
        gmu = to_a6xx_gmu(adreno_dev);
        bus_level = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).default_pwrlevel) as isize))).bus_freq) as i32);
        perf_idx = ((((((core::ptr::read_unaligned(((&raw mut (((*(gmu)).hfi).dcvs_table).gpu_level_num)) as *const u32)).wrapping_sub((*(pwr)).default_pwrlevel))).wrapping_sub((((1 as i32)) as u32)))) as i32);
        gmu_core_regwrite(device, (((129088 as i32)) as u32), (0 as u32));
        if (((*(gmu)).idle_level) == ((0 as u32))) {
            a6xx_gmu_sptprac_disable(adreno_dev);
        }
        if (!(((((((*(adreno_dev)).quirks) as u64)) & ((32 as u64)))) != 0)) {
            req = { let mut __init: hfi_prep_slumber_cmd = core::mem::zeroed();
__init.freq = ((perf_idx) as u32);
__init.bw = ((bus_level) as u32);
__init };
            ret = _CMD_MSG_HDR((((&raw mut (req).hdr)) as *mut u32), (33 as i32), (12u64));
            if (!((ret) != 0)) {
                ret = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (req))) as *mut hfi_prep_slumber_cmd)) as *mut core::ffi::c_void), (((12u64)) as u32));
            }
            break '__lbl_out;
        }
        gmu_core_regwrite(device, (((117752 as i32)) as u32), (((1 as i32)) as u32));
        gmu_core_regwrite(device, (((117753 as i32)) as u32), ((perf_idx) as u32));
        gmu_core_regwrite(device, (((117754 as i32)) as u32), ((bus_level) as u32));
        ret = a6xx_gmu_oob_set(device, (((6 as i32)) as u32));
        a6xx_gmu_oob_clear(device, (((6 as i32)) as u32));
        if (!((ret) != 0)) {
            gmu_core_regread(device, (((129260 as i32)) as u32), (((((&raw mut (state))) as *mut i32)) as *mut u32));
            if ((state) != ((15 as i32))) {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Failed to prepare for slumber: 0x%x\n\0".as_ptr()) as *const u8), state);
 };
                ret = ((110 as i32)).wrapping_neg();
            }
        }
    } // label: out
    gmu_core_regwrite(device, (((146192 as i32)) as u32), (0 as u32));
    if (((((adreno_is_a662(adreno_dev)) != 0) || ((adreno_is_a621(adreno_dev)) != 0))) || ((adreno_is_a635(adreno_dev)) != 0)) {
        gmu_core_regwrite(device, (((129265 as i32)) as u32), (((1 as i32)) as u32));
    }
    return ret;
    0 as i32
}

// source line 2010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_suspend(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    a6xx_gmu_pwrctrl_suspend(adreno_dev);
    clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
    a6xx_gmu_disable_gdsc(adreno_dev);
    a6xx_rdpm_cx_freq_update(gmu, (0 as u32));
    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Suspended GMU\n\0".as_ptr()) as *const u8));
 };
    kgsl_pwrctrl_set_state(device, (0 as u32));
}

// source line 2028
unsafe extern "C" fn a6xx_gmu_dcvs_set(mut adreno_dev: *mut adreno_device, mut gpu_pwrlevel: i32, mut bus_level: i32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut table: *mut hfi_dcvstable_cmd = (((&raw mut ((*(gmu)).hfi).dcvs_table)) as *mut hfi_dcvstable_cmd);
    let mut req: hfi_gx_bw_perf_vote_cmd = { let mut __init: hfi_gx_bw_perf_vote_cmd = core::mem::zeroed();
__init.ack_type = (((1 as i32)) as u32);
__init.freq = (((255 as i32)) as u32);
__init.bw = (((255 as i32)) as u32);
__init };
    let mut ret: i32 = (0 as i32);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    if ((((gpu_pwrlevel) != ((255 as i32)))) && (((((gpu_pwrlevel) as u32)) >= (((core::ptr::read_unaligned(((&raw mut (*(table)).gpu_level_num)) as *const u32)).wrapping_sub((((1 as i32)) as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((gpu_pwrlevel) as u32)) < (((core::ptr::read_unaligned(((&raw mut (*(table)).gpu_level_num)) as *const u32)).wrapping_sub((((1 as i32)) as u32))))) {
        core::ptr::write_unaligned(((&raw mut (req).freq)) as *mut u32, ((((core::ptr::read_unaligned(((&raw mut (*(table)).gpu_level_num)) as *const u32)).wrapping_sub(((gpu_pwrlevel) as u32)))).wrapping_sub((((1 as i32)) as u32))));
    }
    if ((((bus_level) < ((*(pwr)).ddr_table_count))) && (((bus_level) > ((0 as i32))))) {
        core::ptr::write_unaligned(((&raw mut (req).bw)) as *mut u32, ((bus_level) as u32));
    }
    if ((((core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32)) == ((((255 as i32)) as u32)))) && (((core::ptr::read_unaligned(((&raw mut (req).bw)) as *const u32)) == ((((255 as i32)) as u32))))) {
        return (0 as i32);
    }
    ret = _CMD_MSG_HDR((((&raw mut (req).hdr)) as *mut u32), (30 as i32), (16u64));
    if (ret) != 0 {
        return ret;
    }
    if ((((((*(adreno_dev)).quirks) as u64)) & ((32 as u64)))) != 0 {
        ret = a6xx_gmu_dcvs_nohfi(device, core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32), core::ptr::read_unaligned(((&raw mut (req).bw)) as *const u32));
    } else {
        ret = a6xx_hfi_send_generic_req(adreno_dev, (((((&raw mut (req))) as *mut hfi_gx_bw_perf_vote_cmd)) as *mut core::ffi::c_void), (((16u64)) as u32));
    }
    if (ret) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_gmu_dcvs_set\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Failed to set GPU perf idx %u, bw idx %u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32), core::ptr::read_unaligned(((&raw mut (req).bw)) as *const u32));
 };
            }
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            adreno_scheduler_fault(adreno_dev, (((160 as u64)) as u32));
        }
    }
    if ((core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32)) != ((((255 as i32)) as u32))) {
        a6xx_rdpm_mx_freq_update(gmu, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(gmu)).hfi).dcvs_table).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32)) as isize))).freq)) as *const u32));
    }
    return ret;
}

// source line 2092
unsafe extern "C" fn a6xx_gmu_clock_set(mut adreno_dev: *mut adreno_device, mut pwrlevel: u32) -> i32 {
    return a6xx_gmu_dcvs_set(adreno_dev, ((pwrlevel) as i32), (255 as i32));
}

// source line 2097
unsafe extern "C" fn a6xx_gmu_ifpc_store(mut device: *mut kgsl_device, mut val: u32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut requested_idle_level: u32 = 0 as u32;
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((64 as u64)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (val) != 0 {
        requested_idle_level = (((3 as i32)) as u32);
    } else {
        requested_idle_level = (0 as u32);
    }
    if (((*(gmu)).idle_level) == (requested_idle_level)) {
        return (0 as i32);
    }
    return adreno_power_cycle_u32(adreno_dev, (((&raw mut (*(gmu)).idle_level)) as *mut u32), requested_idle_level);
}

// source line 2120
unsafe extern "C" fn a6xx_gmu_ifpc_isenabled(mut device: *mut kgsl_device) -> u32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    return (((((*(gmu)).idle_level) == ((((3 as i32)) as u32)))) as u32);
}

// source line 2128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_send_nmi(mut device: *mut kgsl_device, mut force: bool, mut gf_policy: u32) {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    let mut ticks: u64 = 0 as u64;
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut val: u32 = 0 as u32;
    '__lbl_done: {
        '__lbl_nmi: {
            adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
            gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
            ticks = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
            gmu = to_a6xx_gmu(adreno_dev);
            if (((((a6xx_gmu_gx_is_on(adreno_dev)) as i32)) != 0) && ((((adreno_smmu_is_stalled(adreno_dev)) as i32)) != 0)) {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Skipping NMI because SMMU is stalled\n\0".as_ptr()) as *const u8));
 };
                break '__lbl_done;
            }
            if force {
                break '__lbl_nmi;
            }
            {
                {
                }
                core::arch::asm!("dmb ishld", options(nostack));
            }
            if (atomic_read((((((&raw mut (*(gmu)).cm3_fault)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                return;
            }
            gmu_core_regread(device, (((129052 as i32)) as u32), (((&raw mut (val))) as *mut u32));
            if (((val) & ((((3584 as i32)) as u32)))) != 0 {
                return;
            }
        } // label: nmi
        gmu_core_regwrite(device, (((129427 as i32)) as u32), (4294967295 as u32));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if ((((((*(adreno_dev)).quirks) as u64)) & ((32 as u64)))) != 0 {
            gmu_core_regwrite(device, (((117744 as i32)) as u32), (0 as u32));
        }
        gmu_core_regread(device, (((129069 as i32)) as u32), (((&raw mut (val))) as *mut u32));
        { let __old = val; let __nv = (__old | ((((512 as u64)) as u32))); val = __nv; __nv };
        gmu_core_regwrite(device, (((129069 as i32)) as u32), val);
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        udelay((((200 as i32)) as u64));
    } // label: done
    {
        if (((((((*(device)).gmu_core).gf_panic) as u64)) & ((((1 as u64)) << ((gf_policy) as u32))))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU always on ticks: %llx\n\0".as_ptr()) as *const u8), ticks);
 };
            {
                __kabi_asm_msm_kgsl_adreno_a6xx_gmu_90();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
}

// source line 2194
unsafe extern "C" fn a6xx_gmu_cooperative_reset(mut device: *mut kgsl_device) {
    let mut result: u32 = 0 as u32;
    gmu_core_regwrite(device, (((129043 as i32)) as u32), (0 as u32));
    gmu_core_regwrite(device, (((129428 as i32)) as u32), (((131072 as u64)) as u32));
    if (!((gmu_core_timed_poll_check(device, (((129052 as i32)) as u32), (((2048 as i32)) as u32), (((2 as i32)) as u32), (((2048 as i32)) as u32))) != 0)) {
        return;
    }
    gmu_core_regread(device, (((129052 as i32)) as u32), (((&raw mut (result))) as *mut u32));
    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU cooperative reset timed out 0x%x\n\0".as_ptr()) as *const u8), result);
 };
    a6xx_gmu_send_nmi(device, ((1 as i32)) != 0, (0 as u32));
    gmu_core_regread(device, (((129052 as i32)) as u32), (((&raw mut (result))) as *mut u32));
    if ((((result) & ((((2048 as i32)) as u32)))) != ((((2048 as i32)) as u32))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU cooperative reset NMI timed out 0x%x\n\0".as_ptr()) as *const u8), result);
 };
    }
}

// source line 2224
unsafe extern "C" fn a6xx_gmu_wait_for_active_transition(mut device: *mut kgsl_device) -> i32 {
    let mut reg: u32 = 0 as u32;
    if (!(gmu_core_isenabled(device))) {
        return (0 as i32);
    }
    if (gmu_core_timed_poll_check(device, (((129260 as i32)) as u32), (0 as u32), (((100 as i32)) as u32), (((15 as u64)) as u32))) != 0 {
        gmu_core_regread(device, (((129260 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU failed to move to ACTIVE state, Current state: 0x%x\n\0".as_ptr()) as *const u8), reg);
 };
        return ((110 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2245
unsafe extern "C" fn a6xx_gmu_scales_bandwidth(mut device: *mut kgsl_device) -> bool {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    return (((*((*(adreno_dev)).gpucore)).gpurev) >= ((((640 as i32)) as u32)));
}

// source line 2252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_handle_watchdog(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut mask: u32 = 0 as u32;
    gmu_core_regread(device, (((146182 as i32)) as u32), (((&raw mut (mask))) as *mut u32));
    gmu_core_regwrite(device, (((146182 as i32)) as u32), ((((((mask) as u64)) | ((1 as u64)))) as u32));
    a6xx_gmu_send_nmi(device, ((0 as i32)) != 0, (0 as u32));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_gmu_handle_watchdog\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU watchdog expired interrupt received\n\0".as_ptr()) as *const u8));
 };
        }
    }
}

// source line 2269
unsafe extern "C" fn a6xx_gmu_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut a6xx_gpudev: *const a6xx_gpudev = to_a6xx_gpudev((*((*(adreno_dev)).gpucore)).gpudev);
    let mut status: u32 = (0 as u32);
    gmu_core_regread(device, (((146181 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    gmu_core_regwrite(device, (((146180 as i32)) as u32), status);
    if (((((status) as u64)) & ((1 as u64)))) != 0 {
        (((*(a6xx_gpudev)).handle_watchdog).unwrap_unchecked())(adreno_dev);
    }
    if (((((status) as u64)) & ((32 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_gmu_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"AHB bus error interrupt received\n\0".as_ptr()) as *const u8));
 };
        }
    }
    if (((((status) as u64)) & ((8 as u64)))) != 0 {
        let mut fence_status: u32 = 0 as u32;
        gmu_core_regread(device, (((146195 as i32)) as u32), (((&raw mut (fence_status))) as *mut u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_gmu_irq_handler\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"FENCE error interrupt received %x\n\0".as_ptr()) as *const u8), fence_status);
 };
            }
        }
    }
    if (((((status) as u64)) & ((!((41 as u64)))))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_gmu_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unhandled GMU interrupts 0x%lx\n\0".as_ptr()) as *const u8), ((((status) as u64)) & ((!((41 as u64))))));
 };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 2303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_snapshot(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    a6xx_gmu_device_snapshot(device, snapshot);
    a6xx_snapshot(adreno_dev, snapshot);
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (((32774 as u64)) as u32));
}

// source line 2319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_aop_send_acd_state(mut gmu: *mut a6xx_gmu_device, mut flag: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut msg: qmp_pkt = core::mem::zeroed::<qmp_pkt>();
    let mut msg_buf: [u8; 36] = core::mem::zeroed::<[u8; 36]>();
    let mut size: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if IS_ERR_OR_NULL(((((*(gmu)).mailbox).channel) as *const core::ffi::c_void)) {
        return;
    }
    size = ((scnprintf((((&raw mut (msg_buf))) as *mut u8), (36u64), ((b"{class: gpu, res: acd, val: %d}\0".as_ptr()) as *const u8), ((flag) as i32))) as u32);
    (msg).size = ((((((size).wrapping_add((((1 as i32)) as u32)))).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
    (msg).data = (((((&raw mut (msg_buf))) as *mut u8)) as *mut core::ffi::c_void);
    ret = mbox_send_message(((*(gmu)).mailbox).channel, (((((&raw mut (msg))) as *mut qmp_pkt)) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"AOP mbox send message failed: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
}

// source line 2344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_clock_set_rate(mut adreno_dev: *mut adreno_device, mut req_freq: u32) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    a6xx_rdpm_cx_freq_update(gmu, { let __a: u32 = req_freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    ret = kgsl_clk_set_rate((*(gmu)).clks, (*(gmu)).num_clks, ((b"gmu_clk\0".as_ptr()) as *const u8), ((req_freq) as u64));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU clock:%d set failed:%d\n\0".as_ptr()) as *const u8), req_freq, ret);
 };
        return ret;
    }
    trace_kgsl_gmu_pwrlevel(((req_freq) as u64), (((*(gmu)).cur_freq) as u64));
    (*(gmu)).cur_freq = req_freq;
    return ret;
}

// source line 2366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_enable_clks(mut adreno_dev: *mut adreno_device, mut level: u32) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = a6xx_gmu_clock_set_rate(adreno_dev, (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset((level) as isize)));
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_clk_set_rate((*(gmu)).clks, (*(gmu)).num_clks, ((b"hub_clk\0".as_ptr()) as *const u8), (*(adreno_dev)).gmu_hub_clk_freq);
    if (((ret) != 0) && (((ret) != (((19 as i32)).wrapping_neg())))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to set the HUB clock\n\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = clk_bulk_prepare_enable((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Cannot enable GMU clocks\n\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    (*(device)).state = (((32 as i32)) as u32);
    return (0 as i32);
}

// source line 2394
unsafe extern "C" fn a6xx_gmu_force_first_boot(mut device: *mut kgsl_device) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut val: u32 = (0 as u32);
    if !((*(gmu)).pdc_cfg_base).is_null() {
        kgsl_pwrctrl_enable_cx_gdsc(device);
        a6xx_gmu_enable_clks(adreno_dev, (0 as u32));
        val = __raw_readl(((((((*(gmu)).pdc_cfg_base) as *mut u8).wrapping_offset(((17664 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb ld", options(nostack));
        }
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
        a6xx_gmu_disable_gdsc(adreno_dev);
        a6xx_rdpm_cx_freq_update(gmu, (0 as u32));
    }
    if ((val) != ((2147483649 as u32))) {
        clear_bit((((3 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        clear_bit((((5 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    }
}

// source line 2420
unsafe extern "C" fn a6xx_gmu_first_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut level: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_gdsc_off: {
        '__lbl_clks_gdsc_off: {
            '__lbl_err: {
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
                gmu = to_a6xx_gmu(adreno_dev);
                kgsl_pwrctrl_request_state(device, (((32 as i32)) as u32));
                a6xx_gmu_aop_send_acd_state(gmu, (*(adreno_dev)).acd_enabled);
                ret = kgsl_pwrctrl_enable_cx_gdsc(device);
                if (ret) != 0 {
                    return ret;
                }
                ret = a6xx_gmu_enable_clks(adreno_dev, (0 as u32));
                if (ret) != 0 {
                    break '__lbl_gdsc_off;
                }
                ret = a6xx_gmu_load_fw(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                ret = a6xx_gmu_itcm_shadow(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                a6xx_gmu_register_config(adreno_dev);
                a6xx_gmu_version_info(adreno_dev);
                a6xx_gmu_irq_enable(adreno_dev);
                level = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).default_pwrlevel) as isize))).bus_min) as i32);
                icc_set_bw((*(pwr)).icc_path, (0 as u32), (*((*(pwr)).ddr_table).wrapping_offset((level) as isize)));
                adreno_clear_gpu_fault(adreno_dev);
                ret = a6xx_gmu_device_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    ret = a6xx_load_pdc_ucode(adreno_dev);
                    if (ret) != 0 {
                        break '__lbl_err;
                    }
                    a6xx_load_rsc_ucode(adreno_dev);
                    set_bit((((5 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
                }
                if ((((((*(adreno_dev)).quirks) as u64)) & ((32 as u64)))) != 0 {
                    ret = a6xx_gmu_gfx_rail_on(adreno_dev);
                    if (ret) != 0 {
                        a6xx_gmu_oob_clear(device, (((6 as i32)) as u32));
                        break '__lbl_err;
                    }
                }
                if (((*(gmu)).idle_level) == ((0 as u32))) {
                    ret = a6xx_gmu_sptprac_enable(adreno_dev);
                    if (ret) != 0 {
                        break '__lbl_err;
                    }
                }
                ret = a6xx_gmu_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                ret = a6xx_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                icc_set_bw((*(pwr)).icc_path, (0 as u32), (0 as u32));
                (*(device)).gmu_fault = ((0 as i32)) != 0;
                kgsl_pwrctrl_set_state(device, (((32 as i32)) as u32));
                return (0 as i32);
            } // label: err
            a6xx_gmu_irq_disable(adreno_dev);
            if (*(device)).gmu_fault {
                a6xx_gmu_suspend(adreno_dev);
                return ret;
            }
        } // label: clks_gdsc_off
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
    } // label: gdsc_off
    a6xx_gmu_disable_gdsc(adreno_dev);
    a6xx_rdpm_cx_freq_update(gmu, (0 as u32));
    return ret;
    0 as i32
}

// source line 2528
unsafe extern "C" fn a6xx_gmu_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_gdsc_off: {
        '__lbl_clks_gdsc_off: {
            '__lbl_err: {
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                gmu = to_a6xx_gmu(adreno_dev);
                ret = (0 as i32);
                kgsl_pwrctrl_request_state(device, (((32 as i32)) as u32));
                ret = kgsl_pwrctrl_enable_cx_gdsc(device);
                if (ret) != 0 {
                    return ret;
                }
                ret = a6xx_gmu_enable_clks(adreno_dev, (0 as u32));
                if (ret) != 0 {
                    break '__lbl_gdsc_off;
                }
                ret = a6xx_rscc_wakeup_sequence(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                ret = a6xx_gmu_load_fw(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                a6xx_gmu_register_config(adreno_dev);
                a6xx_gmu_irq_enable(adreno_dev);
                adreno_clear_gpu_fault(adreno_dev);
                ret = a6xx_gmu_device_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                if ((((((*(adreno_dev)).quirks) as u64)) & ((32 as u64)))) != 0 {
                    ret = a6xx_gmu_gfx_rail_on(adreno_dev);
                    if (ret) != 0 {
                        a6xx_gmu_oob_clear(device, (((6 as i32)) as u32));
                        break '__lbl_err;
                    }
                }
                if (((*(gmu)).idle_level) == ((0 as u32))) {
                    ret = a6xx_gmu_sptprac_enable(adreno_dev);
                    if (ret) != 0 {
                        break '__lbl_err;
                    }
                }
                ret = a6xx_gmu_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                ret = a6xx_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                (*(device)).gmu_fault = ((0 as i32)) != 0;
                kgsl_pwrctrl_set_state(device, (((32 as i32)) as u32));
                return (0 as i32);
            } // label: err
            a6xx_gmu_irq_disable(adreno_dev);
            if (*(device)).gmu_fault {
                a6xx_gmu_suspend(adreno_dev);
                return ret;
            }
        } // label: clks_gdsc_off
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
    } // label: gdsc_off
    a6xx_gmu_disable_gdsc(adreno_dev);
    a6xx_rdpm_cx_freq_update(gmu, (0 as u32));
    return ret;
    0 as i32
}

// source line 2610
unsafe extern "C" fn set_acd(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void) {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    (*(adreno_dev)).acd_enabled = (*(((r#priv) as *mut bool)));
    a6xx_gmu_aop_send_acd_state(gmu, (*(adreno_dev)).acd_enabled);
}

// source line 2618
unsafe extern "C" fn a6xx_gmu_acd_set(mut device: *mut kgsl_device, mut val: bool) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    if IS_ERR_OR_NULL(((((*(gmu)).mailbox).channel) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(adreno_dev)).acd_enabled) as i32)) == (((val) as i32))) {
        return (0 as i32);
    }
    return adreno_power_cycle(adreno_dev, Some(set_acd), (((((&raw mut (val))) as *mut bool)) as *mut core::ffi::c_void));
}

// source line 2647
unsafe extern "C" fn a6xx_gmu_bus_set(mut adreno_dev: *mut adreno_device, mut buslevel: i32, mut ab: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = (0 as i32);
    kgsl_icc_set_tag(pwr, buslevel);
    if ((buslevel) != ((*(pwr)).cur_buslevel)) {
        ret = a6xx_gmu_dcvs_set(adreno_dev, (255 as i32), buslevel);
        if (ret) != 0 {
            return ret;
        }
        (*(pwr)).cur_buslevel = buslevel;
    }
    if ((ab) != ((*(pwr)).cur_ab)) {
        icc_set_bw((*(pwr)).icc_path, ((ab).wrapping_mul((((1000 as i32)) as u32))), (0 as u32));
        (*(pwr)).cur_ab = ab;
    }
    trace_kgsl_buslevel(device, (*(pwr)).active_pwrlevel, (((*(pwr)).cur_buslevel) as u32), (*(pwr)).cur_ab);
    return ret;
}

// source line 2673
unsafe extern "C" fn a6xx_free_gmu_globals(mut gmu: *mut a6xx_gmu_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(a6xx_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(gmu)).global_entries))) && (((((i) as u64)) < ((16 as u64)))))) { break '__kf_loop_1; }
            let mut md: *mut kgsl_memdesc = (((((((&raw mut (*(gmu)).gmu_globals)) as *mut kgsl_memdesc)).wrapping_offset((i) as isize))) as *mut kgsl_memdesc);
            if (!(((*(md)).gmuaddr) != 0)) {
                continue '__kf_loop_1;
            }
            iommu_unmap(((*(device)).gmu_core).domain, (((*(md)).gmuaddr) as u64), (*(md)).size);
            if ((((((atomic_read((((((&raw mut (*(md)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((512 as u64)))) != ((0 as u64))) {
                kgsl_sharedmem_free(md);
            }
            memset(((md) as *mut core::ffi::c_void), (0 as i32), (208u64));
        }
    }
    if !(((*(device)).gmu_core).domain).is_null() {
        iommu_detach_device(((*(device)).gmu_core).domain, (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device));
        iommu_domain_free(((*(device)).gmu_core).domain);
        ((*(device)).gmu_core).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    }
    (*(gmu)).global_entries = (0 as u32);
}

// source line 2701
unsafe extern "C" fn a6xx_gmu_aop_mailbox_init(mut adreno_dev: *mut adreno_device, mut gmu: *mut a6xx_gmu_device) -> i32 {
    let mut mailbox: *mut kgsl_mailbox = (((&raw mut (*(gmu)).mailbox)) as *mut kgsl_mailbox);
    ((*(mailbox)).client).dev = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    ((*(mailbox)).client).tx_block = ((1 as i32)) != 0;
    ((*(mailbox)).client).tx_tout = (((1000 as i32)) as u64);
    ((*(mailbox)).client).knows_txdone = ((0 as i32)) != 0;
    (*(mailbox)).channel = mbox_request_channel((((&raw mut (*(mailbox)).client)) as *mut mbox_client), (0 as i32));
    if __kforge_is_err((((*(mailbox)).channel) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((*(mailbox)).channel) as *const core::ffi::c_void))) as i32);
    }
    (*(adreno_dev)).acd_enabled = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 2719
unsafe extern "C" fn a6xx_gmu_acd_probe(mut device: *mut kgsl_device, mut gmu: *mut a6xx_gmu_device, mut node: *mut device_node) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut pwrlevel: *mut kgsl_pwrlevel = (((((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut kgsl_pwrlevel);
    let mut cmd: *mut hfi_acd_table_cmd = (((&raw mut ((*(gmu)).hfi).acd_table)) as *mut hfi_acd_table_cmd);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cmd_idx: i32 = (0 as i32);
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((256 as u64)))) != 0)) {
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(cmd)).hdr)) as *mut u32, (((7 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(cmd)).version)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(cmd)).stride)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(cmd)).enable_by_level)) as *mut u32, (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
            if ((*(pwrlevel)).acd_level) != 0 {
                { let __up = ((&raw mut (*(cmd)).enable_by_level)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((((1 as i32)) << ((((i).wrapping_add((1 as i32)))) as u32))) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
                (*((((&raw mut (*(cmd)).data)) as *mut u32)).wrapping_offset(({ let __old = cmd_idx; let __nv = (__old).wrapping_add(1); cmd_idx = __nv; __old }) as isize)) = (*(pwrlevel)).acd_level;
            }
            { let __old = pwrlevel; let __nv = (__old).wrapping_offset(-1); pwrlevel = __nv; __old };
        }
    }
    if (!((core::ptr::read_unaligned(((&raw mut (*(cmd)).enable_by_level)) as *const u32)) != 0)) {
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(cmd)).num_levels)) as *mut u32, ((cmd_idx) as u32));
    ret = a6xx_gmu_aop_mailbox_init(adreno_dev, gmu);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"AOP mailbox init failed: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
}

// source line 2762
unsafe extern "C" fn a6xx_gmu_reg_probe(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = kgsl_regmap_add_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), ((*(device)).gmu_core).pdev, ((b"kgsl_gmu_reg\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_regmap_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to map the GMU registers\n\0".as_ptr()) as *const u8));
 };
    }
    return ret;
}

// source line 2775
unsafe extern "C" fn a6xx_gmu_clk_probe(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut tbl_size: i32 = 0 as i32;
    let mut num_freqs: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    '__lbl_default_gmu_freq: {
        gmu = to_a6xx_gmu(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        ret = devm_clk_bulk_get_all((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (((&raw mut (*(gmu)).clks)) as *mut *mut clk_bulk_data));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (ret))) { break '__kf_loop_1; }
                    if (!((strcmp(((*((*(gmu)).clks).wrapping_offset((i) as isize))).id, ((b"apb_pclk\0".as_ptr()) as *const u8))) != 0)) {
                        ((*((*(gmu)).clks).wrapping_offset((i) as isize))).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                        break '__kf_loop_1;
                    }
                }
            }
        }
        (*(gmu)).num_clks = ret;
        if ((of_get_property(((((*(((*(device)).gmu_core).pdev)).dev).of_node) as *const device_node), ((b"qcom,gmu-freq-table\0".as_ptr()) as *const u8), (((&raw mut (tbl_size))) as *mut i32))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void))) {
            break '__lbl_default_gmu_freq;
        }
        num_freqs = (({ let __a: u64 = { let __a: u64 = ((tbl_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        if ((((num_freqs) as u64)) != ((2 as u64))) {
            break '__lbl_default_gmu_freq;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_freqs))) { break '__kf_loop_2; }
                offset = ((i).wrapping_mul((2 as i32)));
                ret = of_property_read_u32_index(((((*(((*(device)).gmu_core).pdev)).dev).of_node) as *const device_node), ((b"qcom,gmu-freq-table\0".as_ptr()) as *const u8), ((offset) as u32), (((((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                if (ret) != 0 {
                    break '__lbl_default_gmu_freq;
                }
                ret = of_property_read_u32_index(((((*(((*(device)).gmu_core).pdev)).dev).of_node) as *const device_node), ((b"qcom,gmu-freq-table\0".as_ptr()) as *const u8), ((((offset).wrapping_add((1 as i32)))) as u32), (((((((&raw mut (*(gmu)).vlvls)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                if (ret) != 0 {
                    break '__lbl_default_gmu_freq;
                }
            }
        }
        return (0 as i32);
    } // label: default_gmu_freq
    (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((200000000 as i32)) as u32);
    (*((((&raw mut (*(gmu)).vlvls)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((48 as i32)) as u32);
    (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((500000000 as i32)) as u32);
    (*((((&raw mut (*(gmu)).vlvls)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((128 as i32)) as u32);
    if (adreno_is_a660(adreno_dev)) != 0 {
        (*((((&raw mut (*(gmu)).vlvls)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((64 as i32)) as u32);
    }
    return (0 as i32);
    0 as i32
}

// source line 2840
unsafe extern "C" fn a6xx_gmu_rdpm_probe(mut gmu: *mut a6xx_gmu_device, mut device: *mut kgsl_device) {
    let mut res: *mut resource = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"rdpm_cx\0".as_ptr()) as *const u8));
    if !(res).is_null() {
        (*(gmu)).rdpm_cx_virt = devm_ioremap((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (*(res)).start, resource_size(((res) as *const resource)));
    }
    res = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"rdpm_mx\0".as_ptr()) as *const u8));
    if !(res).is_null() {
        (*(gmu)).rdpm_mx_virt = devm_ioremap((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (*(res)).start, resource_size(((res) as *const resource)));
    }
}

// source line 2858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_remove(mut device: *mut kgsl_device) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    if (!(IS_ERR_OR_NULL(((((*(gmu)).mailbox).channel) as *const core::ffi::c_void)))) {
        mbox_free_channel(((*(gmu)).mailbox).channel);
    }
    (*(adreno_dev)).acd_enabled = ((0 as i32)) != 0;
    if !((*(gmu)).fw_image).is_null() {
        release_firmware((*(gmu)).fw_image);
    }
    a6xx_free_gmu_globals(gmu);
    vfree((((*(gmu)).itcm_shadow) as *const core::ffi::c_void));
    kobject_put((((&raw mut (*(gmu)).log_kobj)) as *mut kobject));
    kobject_put((((&raw mut (*(gmu)).stats_kobj)) as *mut kobject));
}

// source line 2879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_probe(mut device: *mut kgsl_device, mut pdev: *mut platform_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        gmu = to_a6xx_gmu(adreno_dev);
        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        ((*(device)).gmu_core).pdev = pdev;
        dma_set_coherent_mask((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (18446744073709551615 as u64));
        ((*(((*(device)).gmu_core).pdev)).dev).dma_mask = (((&raw mut ((*(((*(device)).gmu_core).pdev)).dev).coherent_dma_mask)) as *mut u64);
        set_dma_ops((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const dma_map_ops));
        res = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"rscc\0".as_ptr()) as *const u8));
        if !(res).is_null() {
            (*(gmu)).rscc_virt = devm_ioremap((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (*(res)).start, resource_size(((res) as *const resource)));
            if (((*(gmu)).rscc_virt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"rscc ioremap failed\n\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
        }
        a6xx_gmu_rdpm_probe(gmu, device);
        ret = kgsl_pwrctrl_probe_gdscs(device, pdev);
        if (ret) != 0 {
            return ret;
        }
        ret = a6xx_gmu_clk_probe(adreno_dev);
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        ret = gmu_core_iommu_init(device);
        if (ret) != 0 {
            break '__lbl_error;
        }
        if (adreno_is_a650_family(adreno_dev)) != 0 {
            (*(gmu)).vma = (((&raw mut (a6xx_gmu_vma))) as *mut gmu_vma_entry);
            (*(gmu)).num_vmas = (((5 as u64)) as u32);
        } else {
            (*(gmu)).vma = (((&raw mut (a6xx_gmu_vma_legacy))) as *mut gmu_vma_entry);
            (*(gmu)).num_vmas = (((5 as u64)) as u32);
        }
        ret = a6xx_gmu_reg_probe(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = a6xx_build_rpmh_tables(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        if ((((*((*(adreno_dev)).gpucore)).features) & ((64 as u64)))) != 0 {
            (*(gmu)).idle_level = (((3 as i32)) as u32);
            (*(adreno_dev)).ifpc_hyst = (((5760 as u64)) as u32);
            (*(adreno_dev)).ifpc_hyst_floor = (((3840 as u64)) as u32);
        } else {
            (*(gmu)).idle_level = (0 as u32);
        }
        a6xx_gmu_acd_probe(device, gmu, ((*(pdev)).dev).of_node);
        set_bit((((4 as i32)) as i64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *mut u64));
        ((*(gmu)).trace).seq_num = (0 as u16);
        ((*(device)).gmu_core).dev_ops = (((&raw const (a6xx_gmudev))) as *const gmu_dev_ops);
        (*(gmu)).log_stream_enable = ((0 as i32)) != 0;
        (*(gmu)).log_group_mask = (((3 as i32)) as u32);
        (*(gmu)).stats_enable = ((0 as i32)) != 0;
        (*(gmu)).stats_mask = (((1 as u64)) as u32);
        (*(gmu)).stats_interval = (((4 as i32)) as u32);
        kobject_init_and_add((((&raw mut (*(gmu)).log_kobj)) as *mut kobject), (((((&raw mut (log_kobj_type))) as *mut kobj_type)) as *const kobj_type), (((&raw mut (*(dev)).kobj)) as *mut kobject), ((b"log\0".as_ptr()) as *const u8));
        kobject_init_and_add((((&raw mut (*(gmu)).stats_kobj)) as *mut kobject), (((((&raw mut (stats_kobj_type))) as *mut kobj_type)) as *const kobj_type), (((&raw mut (*(dev)).kobj)) as *mut kobject), ((b"stats\0".as_ptr()) as *const u8));
        of_property_read_u32(((((*(((*(device)).gmu_core).pdev)).dev).of_node) as *const device_node), ((b"qcom,gmu-perf-ddr-bw\0".as_ptr()) as *const u8), (((&raw mut (*(gmu)).perf_ddr_bw)) as *mut u32));
        (*(gmu)).irq = kgsl_request_irq(((*(device)).gmu_core).pdev, ((b"kgsl_gmu_irq\0".as_ptr()) as *const u8), Some(a6xx_gmu_irq_handler), ((device) as *mut core::ffi::c_void));
        if (((*(gmu)).irq) >= ((0 as i32))) {
            return (0 as i32);
        }
        ret = (*(gmu)).irq;
    } // label: error
    a6xx_gmu_remove(device);
    return ret;
    0 as i32
}

// source line 2990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_halt_gbif(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    kgsl_regwrite(device, (((15429 as i32)) as u32), (((1 as u64)) as u32));
    ret = adreno_wait_for_halt_ack(device, (15430 as i32), (((1 as u64)) as u32));
    kgsl_regwrite(device, (((15429 as i32)) as u32), (((2 as u64)) as u32));
    ret = adreno_wait_for_halt_ack(device, (15430 as i32), (((2 as u64)) as u32));
    return ret;
}

// source line 3010
unsafe extern "C" fn a6xx_gmu_power_off(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        gmu = to_a6xx_gmu(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        ret = (0 as i32);
        if (*(device)).gmu_fault {
            break '__lbl_error;
        }
        ret = a6xx_gmu_wait_for_lowest_idle(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = a6xx_complete_rpmh_votes(adreno_dev, (((2 as i32)) as u32));
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = a6xx_gmu_notify_slumber(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = a6xx_gmu_wait_for_idle(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = a6xx_rscc_sleep_sequence(adreno_dev);
        a6xx_rdpm_mx_freq_update(gmu, (0 as u32));
        if (!((adreno_is_a630(adreno_dev)) != 0)) {
            ret = a6xx_halt_gbif(adreno_dev);
            kgsl_regwrite(device, (((15429 as i32)) as u32), (0 as u32));
        }
        a6xx_gmu_irq_disable(adreno_dev);
        a6xx_hfi_stop(adreno_dev);
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
        a6xx_gmu_disable_gdsc(adreno_dev);
        a6xx_rdpm_cx_freq_update(gmu, (0 as u32));
        kgsl_pwrctrl_set_state(device, (0 as u32));
        return ret;
    } // label: error
    a6xx_gmu_irq_disable(adreno_dev);
    a6xx_hfi_stop(adreno_dev);
    a6xx_gmu_suspend(adreno_dev);
    return ret;
    0 as i32
}

// source line 3069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_enable_gpu_irq(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_pwrctrl_irq(device, ((1 as i32)) != 0);
    adreno_irqctrl(adreno_dev, (1 as i32));
}

// source line 3078
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_disable_gpu_irq(mut adreno_dev: *mut adreno_device) {
    kgsl_pwrctrl_irq((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), ((0 as i32)) != 0);
    if a6xx_gmu_gx_is_on(adreno_dev) {
        adreno_irqctrl(adreno_dev, (0 as i32));
    }
}

// source line 3087
unsafe extern "C" fn a6xx_fusa_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut fusa_virt: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    if (!((adreno_is_a663(adreno_dev)) != 0)) {
        return;
    }
    res = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"fusa\0".as_ptr()) as *const u8));
    if !(res).is_null() {
        fusa_virt = __ioremap_prot((*(res)).start, resource_size(((res) as *const resource)), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
    }
    if (!(!(fusa_virt).is_null())) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to map fusa\n\0".as_ptr()) as *const u8));
 };
        return;
    }
    _regrmw(fusa_virt, (0 as u32), (((15 as i32)) as u32), (((5 as i32)) as u32));
    _regrmw(fusa_virt, (((82 as i32)) as u32), (((15 as i32)) as u32), (((5 as i32)) as u32));
    iounmap(((fusa_virt) as *mut core::ffi::c_void));
}

// source line 3115
unsafe extern "C" fn a6xx_gpu_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_oob_clear: {
            device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
            adreno_set_active_ctxs_null(adreno_dev);
            ret = kgsl_mmu_start(device);
            if (ret) != 0 {
                break '__lbl_err;
            }
            ret = a6xx_gmu_oob_set(device, (0 as u32));
            if (ret) != 0 {
                break '__lbl_oob_clear;
            }
            ret = a6xx_gmu_hfi_start_msg(adreno_dev);
            if (ret) != 0 {
                break '__lbl_oob_clear;
            }
            memset((((((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data)) as *mut core::ffi::c_void), (0 as i32), (52u64));
            adreno_perfcounter_restore(adreno_dev);
            a6xx_start(adreno_dev);
            adreno_coresight_start(adreno_dev);
            adreno_perfcounter_start(adreno_dev);
            kgsl_mmu_clear_fsr((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu));
            a6xx_enable_gpu_irq(adreno_dev);
            ret = a6xx_rb_start(adreno_dev);
            if (ret) != 0 {
                a6xx_disable_gpu_irq(adreno_dev);
                break '__lbl_oob_clear;
            }
            if !((*(device)).snapshot).is_null() {
                (*((*(device)).snapshot)).recovered = ((1 as i32)) != 0;
            }
            adreno_dispatcher_start(device);
            { let __lp = ((&raw mut (*(device)).reset_counter)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            a6xx_gmu_oob_clear(device, (0 as u32));
            if ((((((*(adreno_dev)).quirks) as u64)) & ((32 as u64)))) != 0 {
                gmu_core_dev_oob_clear(device, (((6 as i32)) as u32));
            }
            return (0 as i32);
        } // label: oob_clear
        a6xx_gmu_oob_clear(device, (0 as u32));
        if ((((((*(adreno_dev)).quirks) as u64)) & ((32 as u64)))) != 0 {
            gmu_core_dev_oob_clear(device, (((6 as i32)) as u32));
        }
    } // label: err
    a6xx_gmu_power_off(adreno_dev);
    return ret;
    0 as i32
}

// source line 3190
unsafe extern "C" fn gmu_idle_timer(mut t: *mut timer_list) {
    let mut device: *mut kgsl_device = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1640 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    kgsl_schedule_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct));
}

// source line 3198
unsafe extern "C" fn a6xx_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_a6xx_gmu_91();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return (0 as i32);
    }
    kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
    ret = a6xx_gmu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_gpu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    kgsl_start_idle_timer(device);
    kgsl_pwrscale_wake(device);
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    ((*(device)).pwrctrl).last_stat_updated = ktime_get();
    kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
    return ret;
}

// source line 3234
unsafe extern "C" fn a6xx_first_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut ret: i32 = 0 as i32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return a6xx_boot(adreno_dev);
        }
        return (0 as i32);
    }
    { {
}
_printk(((b"\x016boot_kpi: M - DRIVER ADRENO Init\0".as_ptr()) as *const u8)) };
    ret = a6xx_ringbuffer_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_microcode_read(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_gmu_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
    ret = a6xx_gmu_first_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    a6xx_fusa_init(adreno_dev);
    ret = a6xx_gpu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    adreno_get_bus_counters(adreno_dev);
    (*(adreno_dev)).cooperative_reset = ((((*((*(adreno_dev)).gpucore)).features) & ((512 as u64)))) != 0;
    adreno_create_profile_buffer(adreno_dev);
    set_bit((0 as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    if ((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0 {
        (*(adreno_dev)).bcl_enabled = ((1 as i32)) != 0;
    }
    ((*(device)).pwrscale).devfreq_enabled = ((1 as i32)) != 0;
    ((*(device)).pwrctrl).last_stat_updated = ktime_get();
    kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
    { {
}
_printk(((b"\x016boot_kpi: M - DRIVER ADRENO Ready\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 3321
unsafe extern "C" fn a630_vbif_halt(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    kgsl_regwrite(device, (((12416 as i32)) as u32), (((15 as i32)) as u32));
    ret = adreno_wait_for_halt_ack(device, (12417 as i32), (((15 as i32)) as u32));
    kgsl_regwrite(device, (((12416 as i32)) as u32), (0 as u32));
    return ret;
}

// source line 3336
unsafe extern "C" fn a6xx_power_off(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_no_gx_power: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_a6xx_gmu(adreno_dev);
        { let mut __ret_warn_on: i32 = (((!((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_a6xx_gmu_92();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        adreno_suspend_context(device);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return (0 as i32);
        }
        kgsl_pwrctrl_request_state(device, (((128 as i32)) as u32));
        ret = a6xx_gmu_oob_set(device, (0 as u32));
        if (ret) != 0 {
            a6xx_gmu_oob_clear(device, (0 as u32));
            break '__lbl_no_gx_power;
        }
        if a6xx_irq_pending(adreno_dev) {
            a6xx_gmu_oob_clear(device, (0 as u32));
            return ((16 as i32)).wrapping_neg();
        }
        kgsl_pwrscale_update_stats(device);
        adreno_coresight_stop(adreno_dev);
        adreno_perfcounter_save(adreno_dev);
        if (adreno_is_a630(adreno_dev)) != 0 {
            a630_vbif_halt(adreno_dev);
        }
        adreno_irqctrl(adreno_dev, (0 as i32));
        a6xx_gmu_oob_clear(device, (0 as u32));
    } // label: no_gx_power
    kgsl_pwrctrl_irq(device, ((0 as i32)) != 0);
    a6xx_gmu_power_off(adreno_dev);
    adreno_set_active_ctxs_null(adreno_dev);
    adreno_dispatcher_stop(adreno_dev);
    adreno_ringbuffer_stop(adreno_dev);
    adreno_llcc_slice_deactivate(adreno_dev);
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    timer_delete_sync((((&raw mut (*(device)).idle_timer)) as *mut timer_list));
    kgsl_pwrscale_sleep(device);
    kgsl_pwrctrl_clear_l3_vote(device);
    kgsl_pwrctrl_set_state(device, (((128 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 3412
unsafe extern "C" fn gmu_idle_check(mut work: *mut work_struct) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1608 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        gmu = to_a6xx_gmu(adreno_dev);
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_done;
        }
        if (((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0) || (((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((*(device)).idle_jiffies))) as i64)) < ((0 as i64))))))) {
            kgsl_pwrscale_update(device);
            kgsl_start_idle_timer(device);
            break '__lbl_done;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            break '__lbl_done;
        }
        spin_lock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
        if ((*(device)).submit_now) != 0 {
            spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
            kgsl_pwrscale_update(device);
            kgsl_start_idle_timer(device);
            break '__lbl_done;
        }
        (*(device)).skip_inline_submit = ((1 as i32)) != 0;
        spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
        ret = a6xx_power_off(adreno_dev);
        if ((ret) == (((16 as i32)).wrapping_neg())) {
            kgsl_pwrscale_update(device);
            kgsl_start_idle_timer(device);
        }
    } // label: done
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 3456
unsafe extern "C" fn a6xx_gmu_first_open(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = a6xx_first_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
    adreno_active_count_put(adreno_dev);
    return (0 as i32);
}

// source line 3480
unsafe extern "C" fn a6xx_gmu_last_close(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return a6xx_power_off(adreno_dev);
    }
    return (0 as i32);
}

// source line 3490
unsafe extern "C" fn a6xx_gmu_active_count_get(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_a6xx_gmu_93();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        ret = a6xx_boot(adreno_dev);
    }
    if ((ret) == ((0 as i32))) {
        atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
    }
    trace_kgsl_active_count(device, ((core::ptr::null_mut::<core::ffi::c_void>()) as u64));
    return ret;
}

// source line 3515
unsafe extern "C" fn a6xx_gmu_pm_suspend(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_a6xx_gmu(adreno_dev);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return (0 as i32);
        }
        kgsl_pwrctrl_request_state(device, (((16 as i32)) as u32));
        reinit_completion((((&raw mut (*(device)).halt_gate)) as *mut completion));
        ret = kgsl_active_count_wait(device, (0 as i32), (((300 as i32)) as u64));
        if (ret) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Timed out waiting for the active count\n\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        ret = adreno_idle(device);
        if (ret) != 0 {
            break '__lbl_err;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            a6xx_power_off(adreno_dev);
        }
        set_bit((((4 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        adreno_get_gpu_halt(adreno_dev);
        kgsl_pwrctrl_set_state(device, (((16 as i32)) as u32));
        return (0 as i32);
    } // label: err
    adreno_dispatcher_start(device);
    return ret;
    0 as i32
}

// source line 3556
unsafe extern "C" fn a6xx_gmu_pm_resume(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"resume invoked without a suspend\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_a6xx_gmu_94();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    adreno_put_gpu_halt(adreno_dev);
    adreno_dispatcher_start(device);
    clear_bit((((4 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
}

// source line 3572
unsafe extern "C" fn a6xx_gmu_touch_wakeup(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_a6xx_gmu(adreno_dev);
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            return;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_done;
        }
        kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
        ret = a6xx_gmu_boot(adreno_dev);
        if (ret) != 0 {
            return;
        }
        ret = a6xx_gpu_boot(adreno_dev);
        if (ret) != 0 {
            return;
        }
        kgsl_pwrscale_wake(device);
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        ((*(device)).pwrctrl).last_stat_updated = ktime_get();
        kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
    } // label: done
    mod_timer((((&raw mut (*(device)).idle_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(adreno_wake_timeout))));
}

// source line 3640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_device_probe(mut pdev: *mut platform_device, mut chipid: u32, mut gpucore: *const adreno_gpu_core) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut a6xx_dev: *mut a6xx_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_device);
    let mut ret: i32 = 0 as i32;
    a6xx_dev = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (19584u64), (3264 as u32))) as *mut a6xx_device);
    if (!(!(a6xx_dev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    adreno_dev = (((&raw mut (*(a6xx_dev)).adreno_dev)) as *mut adreno_device);
    (*(adreno_dev)).irq_mask = (((332456898 as i32)) as u32);
    ret = a6xx_probe_common(pdev, adreno_dev, chipid, gpucore);
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_dispatcher_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).func = Some(gmu_idle_check);
        }
    }
    timer_init_key((((&raw mut (*(device)).idle_timer)) as *mut timer_list), Some(gmu_idle_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    return (0 as i32);
}

// source line 3674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_reset(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    a6xx_disable_gpu_irq(adreno_dev);
    a6xx_gmu_irq_disable(adreno_dev);
    a6xx_hfi_stop(adreno_dev);
    a6xx_gmu_suspend(adreno_dev);
    a6xx_reset_preempt_records(adreno_dev);
    adreno_llcc_slice_deactivate(adreno_dev);
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    return a6xx_boot(adreno_dev);
}

// source line 3697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_hfi_probe(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    let mut hfi: *mut a6xx_hfi = (((&raw mut (*(gmu)).hfi)) as *mut a6xx_hfi);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    (*(hfi)).irq = kgsl_request_irq(((*(device)).gmu_core).pdev, ((b"kgsl_hfi_irq\0".as_ptr()) as *const u8), Some(a6xx_hfi_irq_handler), ((device) as *mut core::ffi::c_void));
    return (if (((*(hfi)).irq) < ((0 as i32))) { (*(hfi)).irq } else { (0 as i32) });
}

// source line 3709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_add_to_minidump(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut a6xx_dev: *mut a6xx_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5024 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_device) };
    let mut ret: i32 = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_a6xx_device\0".as_ptr()) as *const u8), ((a6xx_dev) as *mut core::ffi::c_void), (19584u64));
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_gmu_log\0".as_ptr()) as *const u8), (*(((*(a6xx_dev)).gmu).gmu_log)).hostptr, (*(((*(a6xx_dev)).gmu).gmu_log)).size);
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_hfi_mem\0".as_ptr()) as *const u8), (*((((*(a6xx_dev)).gmu).hfi).hfi_mem)).hostptr, (*((((*(a6xx_dev)).gmu).hfi).hfi_mem)).size);
    if (ret) != 0 {
        return ret;
    }
    if (((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0)) {
        ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_gmu_dump_mem\0".as_ptr()) as *const u8), (*(((*(a6xx_dev)).gmu).dump_mem)).hostptr, (*(((*(a6xx_dev)).gmu).dump_mem)).size);
    }
    return ret;
}

// source line 3737
unsafe extern "C" fn a6xx_gmu_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((master) as *const device))) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut a6xx_gpudev: *const a6xx_gpudev = to_a6xx_gpudev(gpudev);
    let mut ret: i32 = 0 as i32;
    ret = a6xx_gmu_probe(device, { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) });
    if (ret) != 0 {
        return ret;
    }
    if ((*(a6xx_gpudev)).hfi_probe).is_some() {
        ret = (((*(a6xx_gpudev)).hfi_probe).unwrap_unchecked())(adreno_dev);
        if (ret) != 0 {
            a6xx_gmu_remove(device);
            return ret;
        }
    }
    return (0 as i32);
}

// source line 3761
unsafe extern "C" fn a6xx_gmu_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((master) as *const device))) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut a6xx_gpudev: *const a6xx_gpudev = to_a6xx_gpudev(gpudev);
    if ((*(a6xx_gpudev)).hfi_remove).is_some() {
        (((*(a6xx_gpudev)).hfi_remove).unwrap_unchecked())(adreno_dev);
    }
    a6xx_gmu_remove(device);
}

// source line 3780
unsafe extern "C" fn a6xx_gmu_probe_dev(mut pdev: *mut platform_device) -> i32 {
    return component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (a6xx_gmu_component_ops))) as *const component_ops));
}

// source line 3785
unsafe extern "C" fn a6xx_gmu_remove_dev(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (a6xx_gmu_component_ops))) as *const component_ops));
}

