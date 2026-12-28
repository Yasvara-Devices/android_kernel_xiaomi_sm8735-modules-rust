// ===========================================================================
// LAYER 1: Module Core Logic — adreno_gen8_gmu
// Source: qcom/opensource/graphics-kernel/adreno_gen8_gmu.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t53_trace_gmu_ao_sync"]
    fn trace_gmu_ao_sync(ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t53_trace_kgsl_active_count"]
    fn trace_kgsl_active_count(device: *mut kgsl_device, ip: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t53_trace_kgsl_buslevel"]
    fn trace_kgsl_buslevel(device: *mut kgsl_device, pwrlevel: u32, bus: u32, avg_bw: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t53_trace_kgsl_gmu_oob_clear"]
    fn trace_kgsl_gmu_oob_clear(mask: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t53_trace_kgsl_gmu_oob_set"]
    fn trace_kgsl_gmu_oob_set(mask: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t53_trace_kgsl_gmu_pwrlevel"]
    fn trace_kgsl_gmu_pwrlevel(freq: u64, prev_freq: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut gen8_gmu_vma: [gmu_vma_entry; 6] = unsafe { { let mut __init: [gmu_vma_entry; 6] = core::mem::zeroed();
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
__init[5].start = (3221225472 as u32);
__init[5].size = (((536870912 as i32)) as u32);
__init[5].next_va = (3221225472 as u32);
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
    pub static mut gen8_rscc_tcsm_drv0_status_reglist: [u32; 10] = unsafe { { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (((842 as i32)) as u32);
__init[1] = (((1010 as i32)) as u32);
__init[2] = (((1178 as i32)) as u32);
__init[3] = (((1346 as i32)) as u32);
__init[4] = (((1514 as i32)) as u32);
__init[5] = (((1682 as i32)) as u32);
__init[6] = (((1850 as i32)) as u32);
__init[7] = (((2018 as i32)) as u32);
__init[8] = (((2186 as i32)) as u32);
__init[9] = (((2354 as i32)) as u32);
__init } };
    pub static gen8_gmudev: gmu_dev_ops = unsafe { { let mut __init: gmu_dev_ops = core::mem::zeroed();
__init.oob_set = Some(gen8_gmu_oob_set);
__init.oob_clear = Some(gen8_gmu_oob_clear);
__init.ifpc_store = Some(gen8_gmu_ifpc_store);
__init.ifpc_isenabled = Some(gen8_gmu_ifpc_isenabled);
__init.cooperative_reset = Some(gen8_gmu_cooperative_reset);
__init.wait_for_active_transition = Some(gen8_gmu_wait_for_active_transition);
__init.scales_bandwidth = Some(gen8_gmu_scales_bandwidth);
__init.acd_set = Some(gen8_gmu_acd_set);
__init.bcl_sid_set = Some(gen8_bcl_sid_set);
__init.bcl_sid_get = Some(gen8_bcl_sid_get);
__init.send_nmi = Some(gen8_gmu_send_nmi);
__init } };
    #[unsafe(no_mangle)]
    pub static gen8_gmu_power_ops: adreno_power_ops = unsafe { { let mut __init: adreno_power_ops = core::mem::zeroed();
__init.first_open = Some(gen8_gmu_first_open);
__init.last_close = Some(gen8_gmu_last_close);
__init.active_count_get = Some(gen8_gmu_active_count_get);
__init.pm_suspend = Some(gen8_gmu_pm_suspend);
__init.pm_resume = Some(gen8_gmu_pm_resume);
__init.touch_wakeup = Some(gen8_gmu_touch_wakeup);
__init.gpu_clock_set = Some(gen8_gmu_clock_set);
__init.gpu_bus_set = Some(gen8_gmu_bus_set);
__init } };
    pub static gen8_gmu_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(gen8_gmu_bind);
__init.unbind = Some(gen8_gmu_unbind);
__init } };
    pub static gen8_gmu_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 103u8;
__init[0].compatible[6] = 101u8;
__init[0].compatible[7] = 110u8;
__init[0].compatible[8] = 56u8;
__init[0].compatible[9] = 45u8;
__init[0].compatible[10] = 103u8;
__init[0].compatible[11] = 109u8;
__init[0].compatible[12] = 117u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut gen8_gmu_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(gen8_gmu_probe_dev);
__init.remove = Some(gen8_gmu_remove_dev);
__init.driver.name = ((b"adreno-gen8-gmu\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (gen8_gmu_match_table))) as *const of_device_id);
__init } };
}
use __globals::gen8_gmu_vma;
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
use __globals::gen8_rscc_tcsm_drv0_status_reglist;
use __globals::gen8_gmudev;
pub use __globals::gen8_gmu_power_ops;
use __globals::gen8_gmu_component_ops;
use __globals::gen8_gmu_match_table;
pub use __globals::gen8_gmu_driver;

// source line 60
unsafe extern "C" fn log_stream_enable_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4480 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    let mut val: bool = false;
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (val))) as *mut bool));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).log_stream_enable = val;
    adreno_mark_for_coldboot(gen8_gmu_to_adreno(gmu));
    return ((count) as i64);
}

// source line 76
unsafe extern "C" fn log_stream_enable_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4480 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(gmu)).log_stream_enable) as i32))) as i64);
}

// source line 83
unsafe extern "C" fn log_group_mask_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4480 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).log_group_mask = val;
    adreno_mark_for_coldboot(gen8_gmu_to_adreno(gmu));
    return ((count) as i64);
}

// source line 99
unsafe extern "C" fn log_group_mask_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4480 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%x\n\0".as_ptr()) as *const u8), (*(gmu)).log_group_mask)) as i64);
}

// source line 124
unsafe extern "C" fn stats_enable_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    let mut val: bool = false;
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (val))) as *mut bool));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).stats_enable = val;
    adreno_mark_for_coldboot(gen8_gmu_to_adreno(gmu));
    return ((count) as i64);
}

// source line 140
unsafe extern "C" fn stats_enable_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(gmu)).stats_enable) as i32))) as i64);
}

// source line 147
unsafe extern "C" fn stats_mask_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).stats_mask = val;
    adreno_mark_for_coldboot(gen8_gmu_to_adreno(gmu));
    return ((count) as i64);
}

// source line 163
unsafe extern "C" fn stats_mask_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%x\n\0".as_ptr()) as *const u8), (*(gmu)).stats_mask)) as i64);
}

// source line 170
unsafe extern "C" fn stats_interval_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (*(gmu)).stats_interval = val;
    adreno_mark_for_coldboot(gen8_gmu_to_adreno(gmu));
    return ((count) as i64);
}

// source line 186
unsafe extern "C" fn stats_interval_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut gmu: *mut gen8_gmu_device = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((4592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_gmu_device) };
    return ((scnprintf(buf, (4096 as u64), ((b"%x\n\0".as_ptr()) as *const u8), (*(gmu)).stats_interval)) as i64);
}

// source line 215
unsafe extern "C" fn gen8_timed_poll_check_rscc(mut gmu: *mut gen8_gmu_device, mut offset: u32, mut expected_ret: u32, mut timeout: u32, mut mask: u32) -> i32 {
    let mut value: u32 = 0 as u32;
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

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn to_gen8_gmu(mut adreno_dev: *mut adreno_device) -> *mut gen8_gmu_device {
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    return (((&raw mut (*(gen8_dev)).gmu)) as *mut gen8_gmu_device);
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_to_adreno(mut gmu: *mut gen8_gmu_device) -> *mut adreno_device {
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((gmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    return (((&raw mut (*(gen8_dev)).adreno_dev)) as *mut adreno_device);
}

// source line 242
unsafe extern "C" fn gen8_gmu_power_config(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    gmu_core_regwrite(device, (((128015 as i32)) as u32), (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((128000 as i32)) as u32), (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((128001 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 252
unsafe extern "C" fn gmu_ao_sync_event(mut adreno_dev: *mut adreno_device) {
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut flags: u64 = 0 as u64;
    let mut ticks: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = arch_local_irq_save();
        }
    }
    ticks = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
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

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_device_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    gmu_core_reset_trace_header((((&raw mut (*(gmu)).trace)) as *mut kgsl_gmu_trace));
    gmu_ao_sync_event(adreno_dev);
    gmu_core_regwrite(device, (((129024 as i32)) as u32), (0 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    if (gmu_core_timed_poll_check(device, (((129052 as i32)) as u32), (((256 as u64)) as u32), (((100 as i32)) as u32), (((511 as u64)) as u32))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU failed to come out of reset\n\0".as_ptr()) as *const u8));
 };
        gmu_core_fault_snapshot(device, (((1 as i32)) as u32));
        return ((110 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_hfi_start(mut adreno_dev: *mut adreno_device) -> i32 {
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

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_rscc_wakeup_sequence(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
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
    if (gen8_timed_poll_check_rscc(gmu, (((257 as i32)) as u32), (0 as u32), (((100 as i32)) as u32), (!((0 as u32))))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GPU RSC sequence stuck in waking up GPU\n\0".as_ptr()) as *const u8));
 };
        return ((110 as i32)).wrapping_neg();
    }
    gmu_core_regwrite(device, (((146183 as i32)) as u32), (0 as u32));
    clear_bit((((3 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_rscc_sleep_sequence(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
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
    gmu_core_regread(device, (((129481 as i32)) as u32), (((&raw mut (*(gmu)).log_wptr_retention)) as *mut u32));
    gmu_core_regwrite(device, (((146183 as i32)) as u32), (((1 as u64)) as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    ret = gen8_timed_poll_check_rscc(gmu, (((4 as i32)) as u32), (((65536 as u64)) as u32), (((100 as i32)) as u32), (((65536 as u64)) as u32));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GPU RSC power off fail\n\0".as_ptr()) as *const u8));
 };
        return ((110 as i32)).wrapping_neg();
    }
    gmu_core_regwrite(device, (((146183 as i32)) as u32), (0 as u32));
    set_bit((((3 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 391
unsafe extern "C" fn find_gmu_memdesc(mut gmu: *mut gen8_gmu_device, mut addr: u32, mut size: u32) -> *mut kgsl_memdesc {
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

// source line 407
unsafe extern "C" fn find_vma_block(mut gmu: *mut gen8_gmu_device, mut addr: u32, mut size: u32) -> i32 {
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

// source line 422
unsafe extern "C" fn load_tcm(mut adreno_dev: *mut adreno_device, mut src: *const u8, mut tcm_start: u32, mut base: u32, mut blk: *const gmu_block_header) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut tcm_offset: u32 = ((((((tcm_start) as u64)).wrapping_add({ let __a: u64 = (((((*(blk)).addr).wrapping_sub(base))) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
    kgsl_regmap_bulk_write((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), tcm_offset, ((src) as *const core::ffi::c_void), (((((*(blk)).size) >> (((2 as i32)) as u32))) as i32));
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_load_fw(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut fw: *const u8 = (*((*(gmu)).fw_image)).data;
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
_dev_err(((gmu_pdev_dev) as *const device), ((b"Unknown block in GMU FW addr:0x%x size:0x%x\n\0".as_ptr()) as *const u8), (*(blk)).addr, (*(blk)).size);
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
_dev_err(((gmu_pdev_dev) as *const device), ((b"No backing memory for GMU FW block addr:0x%x size:0x%x\n\0".as_ptr()) as *const u8), (*(blk)).addr, (*(blk)).size);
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

// source line 489
unsafe extern "C" fn oob_to_str(mut req: u32) -> *const u8 {
    match ((req) as i128) {
        0 => '__kf_sw_1: {
            return ((b"oob_gpu\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"oob_perfcntr\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"oob_boot_slumber\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"oob_dcvs\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 505
unsafe extern "C" fn trigger_reset_recovery(mut adreno_dev: *mut adreno_device, mut req: u32) {
    if ((req) != ((((1 as i32)) as u32))) {
        return;
    }
    adreno_scheduler_fault(adreno_dev, (((128 as u64)) as u32));
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_oob_set(mut device: *mut kgsl_device, mut req: u32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    let mut set: i32 = 0 as i32;
    let mut check: i32 = 0 as i32;
    if ((((req) == ((((1 as i32)) as u32)))) && (({ let __lp = ((&raw mut (*(gmu)).num_oob_perfcntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0)) {
        return (0 as i32);
    }
    if ((req) >= ((((6 as i32)) as u32))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unsupported OOB request %s\n\0".as_ptr()) as *const u8), oob_to_str(req));
 };
        return ((22 as i32)).wrapping_neg();
    }
    set = (((((1 as u64)) << (((((((30 as i32)) as u32)).wrapping_sub(((req).wrapping_mul((((2 as i32)) as u32)))))) as u32))) as i32);
    check = (((((1 as u64)) << (((((((31 as i32)) as u32)).wrapping_sub(req))) as u32))) as i32);
    gmu_core_regwrite(device, (((129428 as i32)) as u32), ((set) as u32));
    if (gmu_core_timed_poll_check(device, (((129426 as i32)) as u32), ((check) as u32), (((100 as i32)) as u32), ((check) as u32))) != 0 {
        if ((req) == ((((1 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(gmu)).num_oob_perfcntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"OOB request %s timed out\n\0".as_ptr()) as *const u8), oob_to_str(req));
    __kabi_asm_msm_kgsl_adreno_gen8_gmu_133();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        ret = ((110 as i32)).wrapping_neg();
        gmu_core_fault_snapshot(device, (((3 as i32)) as u32));
        trigger_reset_recovery(adreno_dev, req);
    }
    gmu_core_regwrite(device, (((129425 as i32)) as u32), ((check) as u32));
    trace_kgsl_gmu_oob_set(((set) as u32));
    return ret;
}

// source line 557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_oob_clear(mut device: *mut kgsl_device, mut req: u32) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut clear: i32 = (((((1 as u64)) << (((((((31 as i32)) as u32)).wrapping_sub(((req).wrapping_mul((((2 as i32)) as u32)))))) as u32))) as i32);
    if ((((req) == ((((1 as i32)) as u32)))) && (({ let __lp = ((&raw mut (*(gmu)).num_oob_perfcntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0)) {
        return;
    }
    if ((req) >= ((((6 as i32)) as u32))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unsupported OOB clear %s\n\0".as_ptr()) as *const u8), oob_to_str(req));
 };
        return;
    }
    gmu_core_regwrite(device, (((129428 as i32)) as u32), ((clear) as u32));
    trace_kgsl_gmu_oob_clear(((clear) as u32));
}

// source line 577
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_irq_enable(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut hfi: *mut gen8_hfi = (((&raw mut (*(gmu)).hfi)) as *mut gen8_hfi);
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (!((0 as u32))));
    gmu_core_regwrite(device, (((146180 as i32)) as u32), (!((0 as u32))));
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (((!((32774 as u64)))) as u32));
    gmu_core_regwrite(device, (((146182 as i32)) as u32), (((!((41 as u64)))) as u32));
    enable_irq((((*(hfi)).irq) as u32));
    enable_irq((((*(gmu)).irq) as u32));
    if (((*(device)).cx_host_irq_num) <= ((0 as i32))) {
        return;
    }
    kgsl_regwrite(device, (((161841 as i32)) as u32), (!((0 as u32))));
    kgsl_regwrite(device, (((161843 as i32)) as u32), (((2147483648 as u64)) as u32));
    enable_irq((((*(device)).cx_host_irq_num) as u32));
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_irq_disable(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut hfi: *mut gen8_hfi = (((&raw mut (*(gmu)).hfi)) as *mut gen8_hfi);
    disable_irq((((*(gmu)).irq) as u32));
    disable_irq((((*(hfi)).irq) as u32));
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (!((0 as u32))));
    gmu_core_regwrite(device, (((146182 as i32)) as u32), (!((0 as u32))));
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (!((0 as u32))));
    gmu_core_regwrite(device, (((146180 as i32)) as u32), (!((0 as u32))));
    if (((*(device)).cx_host_irq_num) <= ((0 as i32))) {
        return;
    }
    disable_irq((((*(device)).cx_host_irq_num) as u32));
    kgsl_regwrite(device, (((161843 as i32)) as u32), (!((0 as u32))));
    kgsl_regwrite(device, (((161841 as i32)) as u32), (!((0 as u32))));
}

// source line 631
unsafe extern "C" fn gen8_gmu_hfi_start_msg(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut req: hfi_start_cmd = core::mem::zeroed::<hfi_start_cmd>();
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut (req).hdr)) as *mut u32), (10 as i32), (4u64));
    if (ret) != 0 {
        return ret;
    }
    return gen8_hfi_send_generic_req(adreno_dev, (((((&raw mut (req))) as *mut hfi_start_cmd)) as *mut core::ffi::c_void), (((4u64)) as u32));
}

// source line 656
unsafe extern "C" fn gen8_complete_rpmh_votes(mut gmu: *mut gen8_gmu_device, mut timeout: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((10 as u64)))) { break '__kf_loop_1; }
            { let __old = ret; let __nv = (__old | (gen8_timed_poll_check_rscc(gmu, (*((((&raw mut (gen8_rscc_tcsm_drv0_status_reglist))) as *mut u32)).wrapping_offset((i) as isize)), (((1 as u64)) as u32), timeout, (((1 as u64)) as u32)))); ret = __nv; __nv };
        }
    }
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"RPMH votes timedout: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_gx_is_on(mut adreno_dev: *mut adreno_device) -> bool {
    let mut val: u32 = 0 as u32;
    gmu_core_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129000 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    return (!((((((val) as u64)) & ((3 as u64)))) != 0));
}

// source line 686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_rpmh_pwr_state_is_active(mut device: *mut kgsl_device) -> bool {
    let mut val: u32 = 0 as u32;
    gmu_core_regread(device, (((129001 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    return ((if ((val) == ((0 as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 694
unsafe extern "C" fn idle_level_name(mut level: i32) -> *const u8 {
    if ((level) == ((0 as i32))) {
        return ((b"GPU_HW_ACTIVE\0".as_ptr()) as *const u8);
    } else {
        if ((level) == ((3 as i32))) {
            return ((b"GPU_HW_IFPC\0".as_ptr()) as *const u8);
        }
    }
    return ((b"(Unknown)\0".as_ptr()) as *const u8);
}

// source line 704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_wait_for_lowest_idle(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut reg: u32 = 0 as u32;
    let mut reg1: u32 = 0 as u32;
    let mut reg2: u32 = 0 as u32;
    let mut reg3: u32 = 0 as u32;
    let mut reg4: u32 = 0 as u32;
    let mut t: u64 = 0 as u64;
    let mut ts1: u64 = 0 as u64;
    let mut ts2: u64 = 0 as u64;
    ts1 = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    t = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((100 as i32)) as u32))));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            gmu_core_regread(device, (((129001 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
            gmu_core_regread(device, (((129000 as i32)) as u32), (((&raw mut (reg1))) as *mut u32));
            if (((*(gmu)).idle_level) == (reg)) {
                if (!((((((*(gmu)).idle_level) == ((((3 as i32)) as u32)))) && ((!((((((reg1) as u64)) & ((3 as u64)))) != 0)))))) {
                    return (0 as i32);
                }
            }
            usleep_range((((10 as i32)) as u64), (((100 as i32)) as u64));
        }
        if !((!(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((t).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64)))))))) { break '__kf_loop_1; }
    }
    gmu_core_regread(device, (((129001 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    gmu_core_regread(device, (((129000 as i32)) as u32), (((&raw mut (reg1))) as *mut u32));
    if (((*(gmu)).idle_level) == (reg)) {
        if (!((((((*(gmu)).idle_level) == ((((3 as i32)) as u32)))) && ((!((((((reg1) as u64)) & ((3 as u64)))) != 0)))))) {
            return (0 as i32);
        }
    }
    ts2 = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    gmu_core_regread(device, (((146188 as i32)) as u32), (((&raw mut (reg2))) as *mut u32));
    gmu_core_regread(device, (((146197 as i32)) as u32), (((&raw mut (reg3))) as *mut u32));
    gmu_core_regread(device, (((128996 as i32)) as u32), (((&raw mut (reg4))) as *mut u32));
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
_dev_err(((gmu_pdev_dev) as *const device), ((b"RPMH_POWER_STATE=%x GFX_PWR_CLK_STATUS=%x\n\0".as_ptr()) as *const u8), reg, reg1);
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"CX_BUSY_STATUS=%x\n\0".as_ptr()) as *const u8), reg2);
 };
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"RBBM_INT_UNMASKED_STATUS=%x PWR_COL_KEEPALIVE=%x\n\0".as_ptr()) as *const u8), reg3, reg4);
 };
    if (!((((((reg1) as u64)) & ((3 as u64)))) != 0)) {
        gen8_regread_aperture(device, (((2233 as i32)) as u32), (((&raw mut (reg))) as *mut u32), (((2 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2233 as i32)) as u32), (((&raw mut (reg1))) as *mut u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
        kgsl_regread(device, (((2082 as i32)) as u32), (((&raw mut (reg2))) as *mut u32));
        kgsl_regread(device, (((2240 as i32)) as u32), (((&raw mut (reg3))) as *mut u32));
        { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"GEN8_CP_PIPE_STATUS_PIPE BV:%x BR:%x\n\0".as_ptr()) as *const u8), reg, reg1);
 };
        { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"CP2GMU_STATUS=%x CONTEXT_SWITCH_CNTL=%x\n\0".as_ptr()) as *const u8), reg2, reg3);
 };
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen8_gmu_134();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    gmu_core_fault_snapshot(device, (((12 as i32)) as u32));
    return ((110 as i32)).wrapping_neg();
}

// source line 789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_wait_for_idle(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut status2: u32 = 0 as u32;
    let mut ts1: u64 = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    if (gmu_core_timed_poll_check(device, (((146188 as i32)) as u32), (0 as u32), (((100 as i32)) as u32), (((1073741824 as u64)) as u32))) != 0 {
        gmu_core_regread(device, (((146189 as i32)) as u32), (((&raw mut (status2))) as *mut u32));
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU not idling: status2=0x%x %llx %llx\n\0".as_ptr()) as *const u8), status2, ts1, (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev));
 };
        gmu_core_fault_snapshot(device, (((13 as i32)) as u32));
        return ((110 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_version_info(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    gmu_core_regread(device, (((119800 as i32)) as u32), (((&raw mut ((*(gmu)).ver).core)) as *mut u32));
    gmu_core_regread(device, (((119801 as i32)) as u32), (((&raw mut ((*(gmu)).ver).core_dev)) as *mut u32));
    gmu_core_regread(device, (((119802 as i32)) as u32), (((&raw mut ((*(gmu)).ver).pwr)) as *mut u32));
    gmu_core_regread(device, (((119803 as i32)) as u32), (((&raw mut ((*(gmu)).ver).pwr_dev)) as *mut u32));
    gmu_core_regread(device, (((119804 as i32)) as u32), (((&raw mut ((*(gmu)).ver).hfi)) as *mut u32));
    if ((((*(gmu)).ver).core) < ((*(gen8_core)).gmu_fw_version)) {
        {
            #[unsafe(link_section = ".data..read_mostly")]
            #[used(compiler)]
            static mut __print_once: bool = false;
            if (!(__print_once)) {
                __print_once = ((1 as i32)) != 0;
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU FW version 0x%x error (expected 0x%x)\n\0".as_ptr()) as *const u8), ((*(gmu)).ver).core, (*(gen8_core)).gmu_fw_version);
 };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_itcm_shadow(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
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

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_register_config(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut val: u32 = 0 as u32;
    atomic_set((((&raw mut (*(gmu)).cm3_fault)) as *mut atomic_t), (0 as i32));
    gmu_core_regwrite(device, (((129001 as i32)) as u32), (((15 as i32)) as u32));
    gmu_core_regwrite(device, (((129005 as i32)) as u32), (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((129004 as i32)) as u32), (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((129052 as i32)) as u32), (0 as u32));
    gmu_core_regwrite(device, (((129025 as i32)) as u32), (((2 as i32)) as u32));
    gmu_core_regwrite(device, (((129413 as i32)) as u32), (*(((*(gmu)).hfi).hfi_mem)).gmuaddr);
    gmu_core_regwrite(device, (((129412 as i32)) as u32), (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((146193 as i32)) as u32), (((2160593056 as u64)) as u32));
    gmu_core_regwrite(device, (((129069 as i32)) as u32), (((16466 as i32)) as u32));
    kgsl_regmap_multi_write((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*(gen8_core)).gbif, (((*(gen8_core)).gbif_count) as i32));
    kgsl_regwrite(device, (((15429 as i32)) as u32), (((8 as u64)) as u32));
    if (!(IS_ERR_OR_NULL((((*(gmu)).vrb) as *const core::ffi::c_void)))) {
        gmu_core_regwrite(device, (((129483 as i32)) as u32), (*((*(gmu)).vrb)).gmuaddr);
    }
    gmu_core_regwrite(device, (((129481 as i32)) as u32), (*(gmu)).log_wptr_retention);
    gmu_core_regwrite(device, (((129482 as i32)) as u32), (((((({ {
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
(((((((*((*(adreno_dev)).gpucore)).gpurev) as u64)) & ((16711680 as u64)))) >> (((16 as i32)) as u32)) } }) << (((24 as i32)) as u32))) & ((4278190080 as u64))) } }) | ({ {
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
(((((((*((*(adreno_dev)).gpucore)).gpurev) as u64)) & ((65280 as u64)))) >> (((8 as i32)) as u32)) } }) << (((16 as i32)) as u32))) & ((16711680 as u64))) } }))) | ({ {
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
(((((*((*(adreno_dev)).gpucore)).gpurev) as u64)) & ((255 as u64))) } }) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) as u32));
    val = (((((((((*((*(gmu)).gmu_log)).gmuaddr) as u64)) & ((4294963200 as u64)))) | ((15 as u64)))) as u32);
    gmu_core_regwrite(device, (((129480 as i32)) as u32), val);
    gen8_gmu_power_config(adreno_dev);
    if (*(adreno_dev)).bcl_enabled {
        gmu_core_regrmw(device, (((130112 as i32)) as u32), (4294967040 as u32), (((420942592 as u64)) as u32));
    }
}

// source line 944
unsafe extern "C" fn find_va(mut vma: *mut gmu_vma_entry, mut addr: u32, mut size: u32) -> *mut gmu_vma_node {
    let mut node: *mut rb_node = ((*(vma)).vma_root).rb_node;
    '__kf_loop_1: while ((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node))) {
        let mut data: *mut gmu_vma_node = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gmu_vma_node) };
        if ((((addr).wrapping_add(size))) <= ((*(data)).va)) {
            node = (*(node)).rb_left;
        } else {
            if ((addr) >= ((((*(data)).va).wrapping_add((*(data)).size)))) {
                node = (*(node)).rb_right;
            } else {
                return data;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_vma_node);
}

// source line 962
unsafe extern "C" fn vma_is_dynamic(mut vma_id: i32) -> bool {
    return ((vma_id) == ((4 as i32)));
}

// source line 968
unsafe extern "C" fn insert_va(mut vma: *mut gmu_vma_entry, mut addr: u32, mut size: u32) -> i32 {
    let mut node: *mut *mut rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut rb_node);
    let mut parent: *mut rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
    let mut new: *mut gmu_vma_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (10240 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (10240 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gmu_vma_node);
    if ((new) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_vma_node))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(new)).va = addr;
    (*(new)).size = size;
    node = (((&raw mut ((*(vma)).vma_root).rb_node)) as *mut *mut rb_node);
    '__kf_loop_1: while (((*(node))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node))) {
        let mut this: *mut gmu_vma_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_vma_node);
        parent = (*(node));
        this = { {
}
(((((((parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gmu_vma_node) };
        if ((((addr).wrapping_add(size))) <= ((*(this)).va)) {
            node = (((&raw mut (*(parent)).rb_left)) as *mut *mut rb_node);
        } else {
            if ((addr) >= ((((*(this)).va).wrapping_add((*(this)).size)))) {
                node = (((&raw mut (*(parent)).rb_right)) as *mut *mut rb_node);
            } else {
                kfree(((new) as *const core::ffi::c_void));
                return ((17 as i32)).wrapping_neg();
            }
        }
    }
    rb_link_node((((&raw mut (*(new)).node)) as *mut rb_node), parent, node);
    rb_insert_color((((&raw mut (*(new)).node)) as *mut rb_node), (((&raw mut (*(vma)).vma_root)) as *mut rb_root));
    return (0 as i32);
}

// source line 1003
unsafe extern "C" fn find_unmapped_va(mut vma: *mut gmu_vma_entry, mut size: u32, mut va_align: u32) -> u32 {
    let mut node: *mut rb_node = rb_first((((((&raw mut (*(vma)).vma_root)) as *mut rb_root)) as *const rb_root));
    let mut cur: u32 = (*(vma)).start;
    let mut found: bool = ((0 as i32)) != 0;
    cur = ((((cur).wrapping_add(((va_align).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((va_align).wrapping_sub((((1 as i32)) as u32)))))));
    '__kf_loop_1: while !(node).is_null() {
        let mut data: *mut gmu_vma_node = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gmu_vma_node) };
        if ((((cur).wrapping_add(size))) <= ((*(data)).va)) {
            found = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
        cur = (((((((*(data)).va).wrapping_add((*(data)).size))).wrapping_add(((va_align).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((va_align).wrapping_sub((((1 as i32)) as u32)))))));
        node = rb_next(((node) as *const rb_node));
    }
    if (((!(found))) && (((((cur).wrapping_add(size))) <= ((((*(vma)).start).wrapping_add((*(vma)).size)))))) {
        found = ((1 as i32)) != 0;
    }
    return (if (((found) as i32)) != 0 { cur } else { (0 as u32) });
}

// source line 1029
unsafe extern "C" fn _map_gmu_dynamic(mut gmu: *mut gen8_gmu_device, mut md: *mut kgsl_memdesc, mut addr: u32, mut vma_id: u32, mut attrs: i32, mut align: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device);
    let mut vma: *mut gmu_vma_entry = (((((*(gmu)).vma).wrapping_offset((vma_id) as isize))) as *mut gmu_vma_entry);
    let mut vma_node: *mut gmu_vma_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_vma_node);
    let mut ret: i32 = 0 as i32;
    let mut size: u32 = (((((((*(md)).size).wrapping_add(((((hfi_get_gmu_sz_alignment(align)) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((hfi_get_gmu_sz_alignment(align)) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as u32);
    spin_lock((((&raw mut (*(vma)).lock)) as *mut spinlock));
    if (!((addr) != 0)) {
        addr = find_unmapped_va(vma, size, hfi_get_gmu_va_alignment(align));
        if ((addr) == ((0 as u32))) {
            spin_unlock((((&raw mut (*(vma)).lock)) as *mut spinlock));
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Insufficient VA space size: %x\n\0".as_ptr()) as *const u8), size);
 };
            return ((12 as i32)).wrapping_neg();
        }
    }
    ret = insert_va(vma, addr, size);
    spin_unlock((((&raw mut (*(vma)).lock)) as *mut spinlock));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Could not insert va: %x size %x\n\0".as_ptr()) as *const u8), addr, size);
 };
        return ret;
    }
    ret = gmu_core_map_memdesc(((*(device)).gmu_core).domain, md, ((addr) as u64), attrs);
    if (!((ret) != 0)) {
        (*(md)).gmuaddr = addr;
        return (0 as i32);
    }
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Unable to map GMU kernel block: addr:0x%08x size:0x%llx :%d\n\0".as_ptr()) as *const u8), addr, (*(md)).size, ret);
 };
    spin_lock((((&raw mut (*(vma)).lock)) as *mut spinlock));
    vma_node = find_va(vma, (*(md)).gmuaddr, size);
    if !(vma_node).is_null() {
        rb_erase((((&raw mut (*(vma_node)).node)) as *mut rb_node), (((&raw mut (*(vma)).vma_root)) as *mut rb_root));
    }
    spin_unlock((((&raw mut (*(vma)).lock)) as *mut spinlock));
    kfree(((vma_node) as *const core::ffi::c_void));
    return ret;
}

// source line 1084
unsafe extern "C" fn _map_gmu_static(mut gmu: *mut gen8_gmu_device, mut md: *mut kgsl_memdesc, mut addr: u32, mut vma_id: u32, mut attrs: i32, mut align: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut vma: *mut gmu_vma_entry = (((((*(gmu)).vma).wrapping_offset((vma_id) as isize))) as *mut gmu_vma_entry);
    let mut ret: i32 = 0 as i32;
    let mut size: u32 = (((((((*(md)).size).wrapping_add(((((hfi_get_gmu_sz_alignment(align)) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((((hfi_get_gmu_sz_alignment(align)) as u64)).wrapping_sub((((1 as i32)) as u64)))))))) as u32);
    if (!((addr) != 0)) {
        addr = (((((*(vma)).next_va).wrapping_add(((hfi_get_gmu_va_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))) & ((!(((hfi_get_gmu_va_alignment(align)).wrapping_sub((((1 as i32)) as u32)))))));
    }
    ret = gmu_core_map_memdesc(((*(device)).gmu_core).domain, md, ((addr) as u64), attrs);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to map GMU kernel block: addr:0x%08x size:0x%llx :%d\n\0".as_ptr()) as *const u8), addr, (*(md)).size, ret);
 };
        return ret;
    }
    (*(md)).gmuaddr = addr;
    (*(vma)).next_va = (((*(md)).gmuaddr).wrapping_add(size));
    return (0 as i32);
}

// source line 1112
unsafe extern "C" fn _map_gmu(mut gmu: *mut gen8_gmu_device, mut md: *mut kgsl_memdesc, mut addr: u32, mut vma_id: u32, mut attrs: i32, mut align: u32) -> i32 {
    return (if (((vma_is_dynamic(((vma_id) as i32))) as i32)) != 0 { _map_gmu_dynamic(gmu, md, addr, vma_id, attrs, align) } else { _map_gmu_static(gmu, md, addr, vma_id, attrs, align) });
}

// source line 1121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_import_buffer(mut gmu: *mut gen8_gmu_device, mut vma_id: u32, mut md: *mut kgsl_memdesc, mut attrs: u32, mut align: u32) -> i32 {
    return _map_gmu(gmu, md, (0 as u32), vma_id, ((attrs) as i32), align);
}

// source line 1127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_reserve_gmu_kernel_block(mut gmu: *mut gen8_gmu_device, mut addr: u32, mut size: u32, mut vma_id: u32, mut align: u32) -> *mut kgsl_memdesc {
    let mut ret: i32 = 0 as i32;
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut device: *mut kgsl_device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut attrs: i32 = (35 as i32);
    if (((((*(gmu)).global_entries) as u64)) == ((16 as u64))) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    md = (((((((&raw mut (*(gmu)).gmu_globals)) as *mut kgsl_memdesc)).wrapping_offset(((*(gmu)).global_entries) as isize))) as *mut kgsl_memdesc);
    ret = kgsl_allocate_kernel(device, md, ((size) as u64), (0 as u64), (((512 as u64)) as u32));
    if (ret) != 0 {
        memset(((md) as *mut core::ffi::c_void), (0 as i32), (208u64));
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    ret = _map_gmu(gmu, md, addr, vma_id, attrs, align);
    if (ret) != 0 {
        kgsl_sharedmem_free(md);
        memset(((md) as *mut core::ffi::c_void), (0 as i32), (208u64));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    { let __lp = ((&raw mut (*(gmu)).global_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return md;
}

// source line 1158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_reserve_gmu_kernel_block_fixed(mut gmu: *mut gen8_gmu_device, mut addr: u32, mut size: u32, mut vma_id: u32, mut resource: *const u8, mut attrs: i32, mut align: u32) -> *mut kgsl_memdesc {
    let mut ret: i32 = 0 as i32;
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut device: *mut kgsl_device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    if (((((*(gmu)).global_entries) as u64)) == ((16 as u64))) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    md = (((((((&raw mut (*(gmu)).gmu_globals)) as *mut kgsl_memdesc)).wrapping_offset(((*(gmu)).global_entries) as isize))) as *mut kgsl_memdesc);
    ret = kgsl_memdesc_init_fixed(device, ((*(device)).gmu_core).pdev, resource, md);
    if (ret) != 0 {
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    ret = _map_gmu(gmu, md, addr, vma_id, attrs, align);
    sg_free_table((*(md)).sgt);
    kfree((((*(md)).sgt) as *const core::ffi::c_void));
    (*(md)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    if (!((ret) != 0)) {
        { let __lp = ((&raw mut (*(gmu)).global_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to map GMU kernel block: addr:0x%08x size:0x%llx :%d\n\0".as_ptr()) as *const u8), addr, (*(md)).size, ret);
 };
        memset(((md) as *mut core::ffi::c_void), (0 as i32), (208u64));
        md = ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    return md;
}

// source line 1192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_alloc_gmu_kernel_block(mut gmu: *mut gen8_gmu_device, mut md: *mut kgsl_memdesc, mut size: u32, mut vma_id: u32, mut attrs: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut device: *mut kgsl_device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    ret = kgsl_allocate_kernel(device, md, ((size) as u64), (0 as u64), (((512 as u64)) as u32));
    if (ret) != 0 {
        return ret;
    }
    ret = _map_gmu(gmu, md, (0 as u32), vma_id, attrs, (0 as u32));
    if (ret) != 0 {
        kgsl_sharedmem_free(md);
    }
    return ret;
}

// source line 1209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_free_gmu_block(mut gmu: *mut gen8_gmu_device, mut md: *mut kgsl_memdesc) {
    let mut vma_id: i32 = 0 as i32;
    let mut vma: *mut gmu_vma_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_vma_entry);
    let mut vma_node: *mut gmu_vma_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_vma_node);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    '__lbl_free: {
        vma_id = find_vma_block(gmu, (*(md)).gmuaddr, (((*(md)).size) as u32));
        device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
        if ((((vma_id) < ((0 as i32)))) || ((!(vma_is_dynamic(vma_id))))) {
            return;
        }
        vma = (((((*(gmu)).vma).wrapping_offset((vma_id) as isize))) as *mut gmu_vma_entry);
        if (((*(md)).size) != (iommu_unmap(((*(device)).gmu_core).domain, (((*(md)).gmuaddr) as u64), (*(md)).size))) {
            break '__lbl_free;
        }
        spin_lock((((&raw mut (*(vma)).lock)) as *mut spinlock));
        vma_node = find_va(vma, (*(md)).gmuaddr, (((*(md)).size) as u32));
        if !(vma_node).is_null() {
            rb_erase((((&raw mut (*(vma_node)).node)) as *mut rb_node), (((&raw mut (*(vma)).vma_root)) as *mut rb_root));
        }
        spin_unlock((((&raw mut (*(vma)).lock)) as *mut spinlock));
        kfree(((vma_node) as *const core::ffi::c_void));
    } // label: free
    kgsl_sharedmem_free(md);
}

// source line 1239
unsafe extern "C" fn gen8_gmu_process_prealloc(mut gmu: *mut gen8_gmu_device, mut blk: *mut gmu_block_header) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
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
    md = gen8_reserve_gmu_kernel_block(gmu, (*(blk)).addr, (*(blk)).value, ((id) as u32), (0 as u32));
    return PTR_ERR_OR_ZERO(((md) as *const core::ffi::c_void));
}

// source line 1267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_parse_fw(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut blk: *mut gmu_block_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_block_header);
    let mut ret: i32 = 0 as i32;
    let mut offset: i32 = (0 as i32);
    let mut gmufw_name: *const u8 = (*(gen8_core)).gmufw_name;
    if (!(!((*(gmu)).fw_image).is_null())) {
        if (((*(gen8_core)).gmufw_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
            return ((22 as i32)).wrapping_neg();
        }
        ret = request_firmware((((&raw mut (*(gmu)).fw_image)) as *mut *const firmware), gmufw_name, gmu_pdev_dev);
        if (ret) != 0 {
            { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"request_firmware (%s) failed: %d\n\0".as_ptr()) as *const u8), gmufw_name, ret);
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
            ret = gen8_gmu_process_prealloc(gmu, blk);
            if (ret) != 0 {
                return ret;
            }
        }
    }
    return (0 as i32);
}

// source line 1328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_memory_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    if IS_ERR_OR_NULL((((*(gmu)).gmu_log) as *const core::ffi::c_void)) {
        (*(gmu)).gmu_log = gen8_reserve_gmu_kernel_block(gmu, (0 as u32), (((65536 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
    }
    return PTR_ERR_OR_ZERO((((*(gmu)).gmu_log) as *const core::ffi::c_void));
}

// source line 1340
unsafe extern "C" fn gen8_gmu_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = gen8_gmu_parse_fw(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_gmu_memory_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    return gen8_hfi_init(adreno_dev);
}

// source line 1355
unsafe extern "C" fn _do_gbif_halt(mut device: *mut kgsl_device, mut reg: u32, mut ack_reg: u32, mut mask: u32, mut client: *const u8) {
    let mut ack: u32 = 0 as u32;
    let mut t: u64 = 0 as u64;
    kgsl_regwrite(device, reg, mask);
    t = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((100 as i32)) as u32))));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            kgsl_regread(device, ack_reg, (((&raw mut (ack))) as *mut u32));
            if ((((ack) & (mask))) == (mask)) {
                return;
            }
            kgsl_mmu_pagefault_resume((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), ((0 as i32)) != 0);
            usleep_range((((10 as i32)) as u64), (((100 as i32)) as u64));
        }
        if !((!(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((t).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64)))))))) { break '__kf_loop_1; }
    }
    kgsl_mmu_pagefault_resume((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), ((0 as i32)) != 0);
    kgsl_regread(device, ack_reg, (((&raw mut (ack))) as *mut u32));
    if ((((ack) & (mask))) == (mask)) {
        return;
    }
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s GBIF halt timed out\n\0".as_ptr()) as *const u8), client);
 };
}

// source line 1389
unsafe extern "C" fn gen8_gmu_pwrctrl_suspend(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    gmu_core_regwrite(device, (((129005 as i32)) as u32), (((1 as i32)) as u32));
    gen8_complete_rpmh_votes(gmu, (((1 as i32)) as u32));
    gmu_core_regwrite(device, (((146196 as i32)) as u32), (((7 as i32)) as u32));
    gmu_core_regwrite(device, (((146192 as i32)) as u32), (0 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    gmu_core_regwrite(device, (((129024 as i32)) as u32), (((1 as i32)) as u32));
    _do_gbif_halt(device, (((15429 as i32)) as u32), (((15430 as i32)) as u32), (((2 as u64)) as u32), ((b"CX\0".as_ptr()) as *const u8));
    if gen8_gmu_gx_is_on(adreno_dev) {
        kgsl_pwrctrl_enable_gx_gdsc(device);
        kgsl_pwrctrl_disable_gx_gdsc(device);
    }
    gen8_rscc_sleep_sequence(adreno_dev);
    if gen8_gmu_gx_is_on(adreno_dev) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"gx is stuck on\n\0".as_ptr()) as *const u8));
 };
    }
}

// source line 1441
unsafe extern "C" fn gen8_gmu_notify_slumber(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut bus_level: i32 = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).default_pwrlevel) as isize))).bus_freq) as i32);
    let mut perf_idx: i32 = ((((((((*(gmu)).dcvs_table).gpu_level_num).wrapping_sub((*(pwr)).default_pwrlevel))).wrapping_sub((((1 as i32)) as u32)))) as i32);
    let mut req: hfi_prep_slumber_cmd = { let mut __init: hfi_prep_slumber_cmd = core::mem::zeroed();
__init.freq = ((perf_idx) as u32);
__init.bw = ((bus_level) as u32);
__init };
    let mut ret: i32 = 0 as i32;
    { let __up = ((&raw mut (req).bw)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (adreno_gmu_bus_ab_quantize(adreno_dev, (0 as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    gmu_core_regwrite(device, (((130064 as i32)) as u32), (0 as u32));
    ret = _CMD_MSG_HDR((((&raw mut (req).hdr)) as *mut u32), (33 as i32), (12u64));
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_hfi_send_generic_req(adreno_dev, (((((&raw mut (req))) as *mut hfi_prep_slumber_cmd)) as *mut core::ffi::c_void), (((12u64)) as u32));
    gmu_core_regwrite(device, (((146192 as i32)) as u32), (0 as u32));
    gmu_core_regwrite(device, (((129005 as i32)) as u32), (((1 as i32)) as u32));
    return ret;
}

// source line 1478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_suspend(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    gen8_gmu_pwrctrl_suspend(adreno_dev);
    clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
    kgsl_pwrctrl_disable_cx_gdsc(device);
    gen8_rdpm_cx_freq_update(gmu, (0 as u32));
    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Suspended GMU\n\0".as_ptr()) as *const u8));
 };
    kgsl_pwrctrl_set_state(device, (0 as u32));
}

// source line 1496
unsafe extern "C" fn gen8_gmu_dcvs_set(mut adreno_dev: *mut adreno_device, mut gpu_pwrlevel: i32, mut bus_level: i32, mut ab: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut table: *mut gen8_dcvs_table = (((&raw mut (*(gmu)).dcvs_table)) as *mut gen8_dcvs_table);
    let mut req: hfi_gx_bw_perf_vote_cmd = { let mut __init: hfi_gx_bw_perf_vote_cmd = core::mem::zeroed();
__init.ack_type = (((1 as i32)) as u32);
__init.freq = (((255 as i32)) as u32);
__init.bw = (((255 as i32)) as u32);
__init };
    let mut ret: i32 = (0 as i32);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    if ((((gpu_pwrlevel) != ((255 as i32)))) && (((((gpu_pwrlevel) as u32)) >= ((((*(table)).gpu_level_num).wrapping_sub((((1 as i32)) as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((gpu_pwrlevel) as u32)) < ((((*(table)).gpu_level_num).wrapping_sub((((1 as i32)) as u32))))) {
        core::ptr::write_unaligned(((&raw mut (req).freq)) as *mut u32, (((((*(table)).gpu_level_num).wrapping_sub(((gpu_pwrlevel) as u32)))).wrapping_sub((((1 as i32)) as u32))));
    }
    if ((((bus_level) < ((*(pwr)).ddr_table_count))) && (((bus_level) > ((0 as i32))))) {
        core::ptr::write_unaligned(((&raw mut (req).bw)) as *mut u32, ((bus_level) as u32));
    }
    { let __up = ((&raw mut (req).bw)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (adreno_gmu_bus_ab_quantize(adreno_dev, ab))); core::ptr::write_unaligned(__up, __nv); __nv };
    if ((((core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32)) == ((((255 as i32)) as u32)))) && (((((core::ptr::read_unaligned(((&raw mut (req).bw)) as *const u32)) as u64)) == ((4294902015 as u64))))) {
        return (0 as i32);
    }
    ret = _CMD_MSG_HDR((((&raw mut (req).hdr)) as *mut u32), (30 as i32), (16u64));
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_hfi_send_generic_req(adreno_dev, (((((&raw mut (req))) as *mut hfi_gx_bw_perf_vote_cmd)) as *mut core::ffi::c_void), (((16u64)) as u32));
    if (ret) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_gmu_dcvs_set\0".as_ptr()) as *const u8))) != 0 {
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
        gen8_rdpm_mx_freq_update(gmu, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((*(gmu)).dcvs_table).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32)) as isize))).freq)) as *const u32));
    }
    return ret;
}

// source line 1556
unsafe extern "C" fn gen8_gmu_clock_set(mut adreno_dev: *mut adreno_device, mut pwrlevel: u32) -> i32 {
    return gen8_gmu_dcvs_set(adreno_dev, ((pwrlevel) as i32), (255 as i32), (((65535 as i32)) as u32));
}

// source line 1561
unsafe extern "C" fn gen8_gmu_ifpc_store(mut device: *mut kgsl_device, mut val: u32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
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

// source line 1584
unsafe extern "C" fn gen8_gmu_ifpc_isenabled(mut device: *mut kgsl_device) -> u32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    return (((((*(gmu)).idle_level) == ((((3 as i32)) as u32)))) as u32);
}

// source line 1592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_send_nmi(mut device: *mut kgsl_device, mut force: bool, mut gf_policy: u32) {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    let mut ticks: u64 = 0 as u64;
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut result: u32 = 0 as u32;
    '__lbl_done: {
        '__lbl_nmi: {
            adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
            gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
            ticks = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
            gmu = to_gen8_gmu(adreno_dev);
            if (((((gen8_gmu_gx_is_on(adreno_dev)) as i32)) != 0) && ((((adreno_smmu_is_stalled(adreno_dev)) as i32)) != 0)) {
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
            gmu_core_regread(device, (((129052 as i32)) as u32), (((&raw mut (result))) as *mut u32));
            if (((result) & ((((3584 as i32)) as u32)))) != 0 {
                return;
            }
        } // label: nmi
        gmu_core_regwrite(device, (((129427 as i32)) as u32), (!((0 as u32))));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        gmu_core_regrmw(device, (((129069 as i32)) as u32), (((512 as u64)) as u32), (((512 as u64)) as u32));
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
                __kabi_asm_msm_kgsl_adreno_gen8_gmu_135();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
}

// source line 1654
unsafe extern "C" fn gen8_gmu_cooperative_reset(mut device: *mut kgsl_device) {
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
    gen8_gmu_send_nmi(device, ((1 as i32)) != 0, (0 as u32));
    gmu_core_regread(device, (((129052 as i32)) as u32), (((&raw mut (result))) as *mut u32));
    if ((((result) & ((((2048 as i32)) as u32)))) != ((((2048 as i32)) as u32))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU cooperative reset NMI timed out 0x%x\n\0".as_ptr()) as *const u8), result);
 };
    }
}

// source line 1684
unsafe extern "C" fn gen8_gmu_wait_for_active_transition(mut device: *mut kgsl_device) -> i32 {
    let mut reg: u32 = 0 as u32;
    if (gmu_core_timed_poll_check(device, (((129001 as i32)) as u32), (0 as u32), (((100 as i32)) as u32), (((15 as u64)) as u32))) != 0 {
        gmu_core_regread(device, (((129001 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU failed to move to ACTIVE state, Current state: 0x%x\n\0".as_ptr()) as *const u8), reg);
 };
        return ((110 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1701
unsafe extern "C" fn gen8_gmu_scales_bandwidth(mut device: *mut kgsl_device) -> bool {
    return ((1 as i32)) != 0;
}

// source line 1706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_handle_watchdog(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut mask: u32 = 0 as u32;
    gmu_core_regread(device, (((146182 as i32)) as u32), (((&raw mut (mask))) as *mut u32));
    gmu_core_regwrite(device, (((146182 as i32)) as u32), ((((((mask) as u64)) | ((1 as u64)))) as u32));
    gen8_gmu_send_nmi(device, ((0 as i32)) != 0, (0 as u32));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_gmu_handle_watchdog\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU watchdog expired interrupt received\n\0".as_ptr()) as *const u8));
 };
        }
    }
}

// source line 1722
unsafe extern "C" fn gen8_gmu_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gen8_gpudev: *const gen8_gpudev = to_gen8_gpudev((*((*(adreno_dev)).gpucore)).gpudev);
    let mut status: u32 = (0 as u32);
    gmu_core_regread(device, (((146181 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    gmu_core_regwrite(device, (((146180 as i32)) as u32), status);
    if (((((status) as u64)) & ((32 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_gmu_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"AHB bus error interrupt received\n\0".as_ptr()) as *const u8));
 };
        }
    }
    if (((((status) as u64)) & ((1 as u64)))) != 0 {
        (((*(gen8_gpudev)).handle_watchdog).unwrap_unchecked())(adreno_dev);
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
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_gmu_irq_handler\0".as_ptr()) as *const u8))) != 0 {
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
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_gmu_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unhandled GMU interrupts 0x%lx\n\0".as_ptr()) as *const u8), ((((status) as u64)) & ((!((41 as u64))))));
 };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 1757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_aop_send_acd_state(mut gmu: *mut gen8_gmu_device, mut flag: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
    let mut msg_buf: [u8; 36] = core::mem::zeroed::<[u8; 36]>();
    let mut size: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if IS_ERR_OR_NULL((((*(gmu)).qmp) as *const core::ffi::c_void)) {
        return;
    }
    size = ((scnprintf((((&raw mut (msg_buf))) as *mut u8), (36u64), ((b"{class: gpu, res: acd, val: %d}\0".as_ptr()) as *const u8), ((flag) as i32))) as u32);
    ret = qmp_send((*(gmu)).qmp, (((((&raw mut (msg_buf))) as *mut u8)) as *const u8), ((((((size).wrapping_add((((1 as i32)) as u32)))).wrapping_add((3 as u32)))) & ((!((3 as u32))))));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"AOP qmp send message failed: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
}

// source line 1776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_clock_set_rate(mut adreno_dev: *mut adreno_device, mut req_freq: u32) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    gen8_rdpm_cx_freq_update(gmu, { let __a: u32 = req_freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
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

// source line 1798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_enable_clks(mut adreno_dev: *mut adreno_device, mut level: u32) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = gen8_gmu_clock_set_rate(adreno_dev, (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset((level) as isize)));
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

// source line 1826
unsafe extern "C" fn gen8_gmu_first_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut level: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_gdsc_off: {
        '__lbl_clks_gdsc_off: {
            '__lbl_err: {
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
                gmu = to_gen8_gmu(adreno_dev);
                kgsl_pwrctrl_request_state(device, (((32 as i32)) as u32));
                gen8_gmu_aop_send_acd_state(gmu, (*(adreno_dev)).acd_enabled);
                ret = kgsl_pwrctrl_enable_cx_gdsc(device);
                if (ret) != 0 {
                    return ret;
                }
                ret = gen8_gmu_enable_clks(adreno_dev, (0 as u32));
                if (ret) != 0 {
                    break '__lbl_gdsc_off;
                }
                gen8_enable_ahb_timeout_detection(adreno_dev);
                gen8_cx_timer_init(adreno_dev);
                ret = gen8_gmu_load_fw(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                ret = gen8_gmu_version_info(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                ret = gen8_gmu_itcm_shadow(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                ret = gen8_scm_gpu_init_cx_regs(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                gen8_gmu_register_config(adreno_dev);
                gen8_gmu_irq_enable(adreno_dev);
                level = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).default_pwrlevel) as isize))).bus_min) as i32);
                icc_set_bw((*(pwr)).icc_path, (0 as u32), (*((*(pwr)).ddr_table).wrapping_offset((level) as isize)));
                adreno_clear_gpu_fault(adreno_dev);
                ret = gen8_gmu_device_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                ret = gen8_gmu_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                gen8_get_gpu_feature_info(adreno_dev);
                ret = gen8_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                if ((((((((*(adreno_dev)).gmu_ab) as i32)) != 0) && (((gen8_hfi_send_get_value(adreno_dev, (((122 as i32)) as u32), (0 as u32))) == ((1 as i32)))))) && ((!(({ let mut __ret_do_once: bool = (!((!((!(((*((*(adreno_dev)).gpucore)).num_ddr_channels) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Number of DDR channel is not specified in gpu core\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_gen8_gmu_136();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) }) != 0)))) {
                    set_bit((((15 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
                } else {
                    (*(adreno_dev)).gmu_ab = ((0 as i32)) != 0;
                }
                icc_set_bw((*(pwr)).icc_path, (0 as u32), (0 as u32));
                (*(device)).gmu_fault = ((0 as i32)) != 0;
                kgsl_pwrctrl_set_state(device, (((32 as i32)) as u32));
                return (0 as i32);
            } // label: err
            gen8_gmu_irq_disable(adreno_dev);
            if (*(device)).gmu_fault {
                gen8_gmu_suspend(adreno_dev);
                return ret;
            }
        } // label: clks_gdsc_off
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
    } // label: gdsc_off
    kgsl_pwrctrl_disable_cx_gdsc(device);
    gen8_rdpm_cx_freq_update(gmu, (0 as u32));
    return ret;
    0 as i32
}

// source line 1933
unsafe extern "C" fn gen8_gmu_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_gdsc_off: {
        '__lbl_clks_gdsc_off: {
            '__lbl_err: {
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                gmu = to_gen8_gmu(adreno_dev);
                ret = (0 as i32);
                kgsl_pwrctrl_request_state(device, (((32 as i32)) as u32));
                ret = kgsl_pwrctrl_enable_cx_gdsc(device);
                if (ret) != 0 {
                    return ret;
                }
                ret = gen8_gmu_enable_clks(adreno_dev, (0 as u32));
                if (ret) != 0 {
                    break '__lbl_gdsc_off;
                }
                gen8_enable_ahb_timeout_detection(adreno_dev);
                gen8_cx_timer_init(adreno_dev);
                ret = gen8_rscc_wakeup_sequence(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                ret = gen8_gmu_load_fw(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                gen8_gmu_register_config(adreno_dev);
                gen8_gmu_irq_enable(adreno_dev);
                adreno_clear_gpu_fault(adreno_dev);
                ret = gen8_gmu_device_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                ret = gen8_gmu_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                ret = gen8_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                (*(device)).gmu_fault = ((0 as i32)) != 0;
                kgsl_pwrctrl_set_state(device, (((32 as i32)) as u32));
                return (0 as i32);
            } // label: err
            gen8_gmu_irq_disable(adreno_dev);
            if (*(device)).gmu_fault {
                gen8_gmu_suspend(adreno_dev);
                return ret;
            }
        } // label: clks_gdsc_off
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
    } // label: gdsc_off
    kgsl_pwrctrl_disable_cx_gdsc(device);
    gen8_rdpm_cx_freq_update(gmu, (0 as u32));
    return ret;
    0 as i32
}

// source line 2011
unsafe extern "C" fn set_acd(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void) {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    (*(adreno_dev)).acd_enabled = (*(((r#priv) as *mut bool)));
    gen8_gmu_aop_send_acd_state(gmu, (*(adreno_dev)).acd_enabled);
}

// source line 2019
unsafe extern "C" fn gen8_gmu_acd_set(mut device: *mut kgsl_device, mut val: bool) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    if IS_ERR_OR_NULL((((*(gmu)).qmp) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(adreno_dev)).acd_enabled) as i32)) == (((val) as i32))) {
        return (0 as i32);
    }
    return adreno_power_cycle(adreno_dev, Some(set_acd), (((((&raw mut (val))) as *mut bool)) as *mut core::ffi::c_void));
}

// source line 2040
unsafe extern "C" fn gen8_bcl_sid_set(mut device: *mut kgsl_device, mut sid_id: u32, mut sid_val: u64) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut bcl_data: u32 = 0 as u32;
    let mut val: u32 = ((sid_val) as u32);
    if (((!(((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0))) || ((!(({ {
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
(((((*(adreno_dev)).bcl_data) as u64)) & ((1 as u64))) } }) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((sid_id) as i128) {
        0 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(adreno_dev)).bcl_data)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((254 as u64)))) as u32))); *__lp = __nv; __nv };
            bcl_data = (((((((*(adreno_dev)).bcl_data) as u64)) | ({ {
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
((((((val) as u64)) << (((1 as i32)) as u32))) & ((254 as u64))) } }))) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(adreno_dev)).bcl_data)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((32512 as u64)))) as u32))); *__lp = __nv; __nv };
            bcl_data = (((((((*(adreno_dev)).bcl_data) as u64)) | ({ {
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
((((((val) as u64)) << (((8 as i32)) as u32))) & ((32512 as u64))) } }))) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __lp = ((&raw mut (*(adreno_dev)).bcl_data)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4161536 as u64)))) as u32))); *__lp = __nv; __nv };
            bcl_data = (((((((*(adreno_dev)).bcl_data) as u64)) | ({ {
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
((((((val) as u64)) << (((15 as i32)) as u32))) & ((4161536 as u64))) } }))) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    return adreno_power_cycle_u32(adreno_dev, (((&raw mut (*(adreno_dev)).bcl_data)) as *mut u32), bcl_data);
}

// source line 2069
unsafe extern "C" fn gen8_bcl_sid_get(mut device: *mut kgsl_device, mut sid_id: u32) -> u64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if (((!(((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0))) || ((!(({ {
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
(((((*(adreno_dev)).bcl_data) as u64)) & ((1 as u64))) } }) != 0)))) {
        return (0 as u64);
    }
    match ((sid_id) as i128) {
        0 => '__kf_sw_1: {
            return { {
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
(((((((*(adreno_dev)).bcl_data) as u64)) & ((254 as u64)))) >> (((1 as i32)) as u32)) } };
        },
        1 => '__kf_sw_1: {
            return { {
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
(((((((*(adreno_dev)).bcl_data) as u64)) & ((32512 as u64)))) >> (((8 as i32)) as u32)) } };
        },
        2 => '__kf_sw_1: {
            return { {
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
(((((((*(adreno_dev)).bcl_data) as u64)) & ((4161536 as u64)))) >> (((15 as i32)) as u32)) } };
        },
        _ => '__kf_sw_1: {
            return (0 as u64);
        },
    }
    0 as u64
}

// source line 2103
unsafe extern "C" fn gen8_gmu_bus_set(mut adreno_dev: *mut adreno_device, mut buslevel: i32, mut ab: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = (0 as i32);
    if ((buslevel) == ((*(pwr)).cur_buslevel)) {
        buslevel = (255 as i32);
    }
    if ((((ab) == ((*(pwr)).cur_ab))) || (((((ab) == ((0 as u32)))) && (((((*(adreno_dev)).gmu_ab) as i32)) != 0)))) {
        ab = (((65535 as i32)) as u32);
    }
    if ((((ab) == ((((65535 as i32)) as u32)))) && (((buslevel) == ((255 as i32))))) {
        return (0 as i32);
    }
    ret = gen8_gmu_dcvs_set(adreno_dev, (255 as i32), buslevel, ab);
    if (ret) != 0 {
        return ret;
    }
    if ((buslevel) != ((255 as i32))) {
        (*(pwr)).cur_buslevel = buslevel;
    }
    if ((ab) != ((((65535 as i32)) as u32))) {
        if (!((*(adreno_dev)).gmu_ab)) {
            icc_set_bw((*(pwr)).icc_path, ((ab).wrapping_mul((((1000 as i32)) as u32))), (0 as u32));
        }
        (*(pwr)).cur_ab = ab;
    }
    trace_kgsl_buslevel(device, (*(pwr)).active_pwrlevel, (((*(pwr)).cur_buslevel) as u32), (*(pwr)).cur_ab);
    return ret;
}

// source line 2137
unsafe extern "C" fn gen8_free_gmu_globals(mut gmu: *mut gen8_gmu_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(gen8_gmu_to_adreno(gmu))).dev)) as *mut kgsl_device);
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

// source line 2165
unsafe extern "C" fn gen8_gmu_qmp_aoss_init(mut adreno_dev: *mut adreno_device, mut gmu: *mut gen8_gmu_device) -> i32 {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    (*(gmu)).qmp = qmp_get(gmu_pdev_dev);
    if __kforge_is_err((((*(gmu)).qmp) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err((((*(gmu)).qmp) as *const core::ffi::c_void))) as i32);
    }
    (*(adreno_dev)).acd_enabled = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 2178
unsafe extern "C" fn gen8_gmu_acd_probe(mut device: *mut kgsl_device, mut gmu: *mut gen8_gmu_device, mut node: *mut device_node) {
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
    ret = gen8_gmu_qmp_aoss_init(adreno_dev, gmu);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"AOP qmp init failed: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
}

// source line 2221
unsafe extern "C" fn gen8_gmu_reg_probe(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = kgsl_regmap_add_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), ((*(device)).gmu_core).pdev, ((b"gmu\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_regmap_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to map the GMU registers\n\0".as_ptr()) as *const u8));
 };
    }
    kgsl_regmap_add_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), ((*(device)).gmu_core).pdev, ((b"gmu_ao_blk_dec0\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_regmap_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ret;
}

// source line 2240
unsafe extern "C" fn gen8_gmu_clk_probe(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu_pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut gmu_pdev_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut tbl_size: i32 = 0 as i32;
    let mut num_freqs: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    '__lbl_default_gmu_freq: {
        gmu_pdev = ((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev;
        gmu_pdev_dev = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
        gmu = to_gen8_gmu(adreno_dev);
        ret = devm_clk_bulk_get_all(gmu_pdev_dev, (((&raw mut (*(gmu)).clks)) as *mut *mut clk_bulk_data));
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
        if ((of_get_property(((((*(gmu_pdev)).dev).of_node) as *const device_node), ((b"qcom,gmu-freq-table\0".as_ptr()) as *const u8), (((&raw mut (tbl_size))) as *mut i32))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void))) {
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
                ret = of_property_read_u32_index(((((*(gmu_pdev)).dev).of_node) as *const device_node), ((b"qcom,gmu-freq-table\0".as_ptr()) as *const u8), ((offset) as u32), (((((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                if (ret) != 0 {
                    break '__lbl_default_gmu_freq;
                }
                ret = of_property_read_u32_index(((((*(gmu_pdev)).dev).of_node) as *const device_node), ((b"qcom,gmu-freq-table\0".as_ptr()) as *const u8), ((((offset).wrapping_add((1 as i32)))) as u32), (((((((&raw mut (*(gmu)).vlvls)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                if (ret) != 0 {
                    break '__lbl_default_gmu_freq;
                }
            }
        }
        return (0 as i32);
    } // label: default_gmu_freq
    (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((200000000 as i32)) as u32);
    (*((((&raw mut (*(gmu)).vlvls)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((64 as i32)) as u32);
    (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((500000000 as i32)) as u32);
    (*((((&raw mut (*(gmu)).vlvls)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((128 as i32)) as u32);
    return (0 as i32);
    0 as i32
}

// source line 2303
unsafe extern "C" fn gen8_gmu_rdpm_probe(mut gmu: *mut gen8_gmu_device, mut device: *mut kgsl_device) {
    let mut res: *mut resource = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"rdpm_cx\0".as_ptr()) as *const u8));
    if !(res).is_null() {
        (*(gmu)).rdpm_cx_virt = devm_ioremap((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (*(res)).start, resource_size(((res) as *const resource)));
    }
    res = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"rdpm_mx\0".as_ptr()) as *const u8));
    if !(res).is_null() {
        (*(gmu)).rdpm_mx_virt = devm_ioremap((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (*(res)).start, resource_size(((res) as *const resource)));
    }
}

// source line 2319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_remove(mut device: *mut kgsl_device) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    if (!(IS_ERR_OR_NULL((((*(gmu)).qmp) as *const core::ffi::c_void)))) {
        qmp_put((*(gmu)).qmp);
    }
    (*(adreno_dev)).acd_enabled = ((0 as i32)) != 0;
    if !((*(gmu)).fw_image).is_null() {
        release_firmware((*(gmu)).fw_image);
    }
    gen8_free_gmu_globals(gmu);
    vfree((((*(gmu)).itcm_shadow) as *const core::ffi::c_void));
    kobject_put((((&raw mut (*(gmu)).log_kobj)) as *mut kobject));
    kobject_put((((&raw mut (*(gmu)).stats_kobj)) as *mut kobject));
}

// source line 2345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_probe(mut device: *mut kgsl_device, mut pdev: *mut platform_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vma: *mut gmu_vma_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_vma_entry);
    '__lbl_error: {
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        gmu = to_gen8_gmu(adreno_dev);
        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        ((*(device)).gmu_core).pdev = pdev;
        dma_set_coherent_mask((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (18446744073709551615 as u64));
        ((*(((*(device)).gmu_core).pdev)).dev).dma_mask = (((&raw mut ((*(((*(device)).gmu_core).pdev)).dev).coherent_dma_mask)) as *mut u64);
        set_dma_ops((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), (core::ptr::null_mut::<core::ffi::c_void>() as *const dma_map_ops));
        res = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"rscc\0".as_ptr()) as *const u8));
        if !(res).is_null() {
            (*(gmu)).rscc_virt = devm_ioremap((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (*(res)).start, resource_size(((res) as *const resource)));
            if (!(!((*(gmu)).rscc_virt).is_null())) {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"rscc ioremap failed\n\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
        }
        gen8_gmu_rdpm_probe(gmu, device);
        ret = kgsl_pwrctrl_probe_gdscs(device, pdev);
        if (ret) != 0 {
            return ret;
        }
        ret = gen8_gmu_clk_probe(adreno_dev);
        if (ret) != 0 {
            return ret;
        }
        ret = gmu_core_iommu_init(device);
        if (ret) != 0 {
            break '__lbl_error;
        }
        (*(gmu)).vma = (((&raw mut (gen8_gmu_vma))) as *mut gmu_vma_entry);
        (*(gmu)).num_vmas = (((6 as u64)) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(gmu)).num_vmas))) { break '__kf_loop_1; }
                vma = (((((((&raw mut (gen8_gmu_vma))) as *mut gmu_vma_entry)).wrapping_offset((i) as isize))) as *mut gmu_vma_entry);
                (*(vma)).vma_root = { let mut __init: rb_root = core::mem::zeroed();
__init.rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
__init };
                {
                    spinlock_check((((&raw mut (*(vma)).lock)) as *mut spinlock));
                    (*((((&raw mut (*(vma)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
            }
        }
        ret = gen8_gmu_reg_probe(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        if ((((*((*(adreno_dev)).gpucore)).features) & ((4194304 as u64)))) != 0 {
            (*(adreno_dev)).gmu_ab = ((1 as i32)) != 0;
        }
        ret = gen8_build_rpmh_tables(adreno_dev);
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
        gen8_gmu_acd_probe(device, gmu, ((*(pdev)).dev).of_node);
        set_bit((((4 as i32)) as i64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *mut u64));
        ((*(device)).gmu_core).dev_ops = (((&raw const (gen8_gmudev))) as *const gmu_dev_ops);
        ((*(device)).gmu_core).gf_panic = (0 as u32);
        (*(gmu)).log_stream_enable = ((0 as i32)) != 0;
        (*(gmu)).log_group_mask = (((3 as i32)) as u32);
        ((*(gmu)).trace).seq_num = (0 as u16);
        (*(gmu)).stats_enable = ((0 as i32)) != 0;
        (*(gmu)).stats_mask = (((1 as u64)) as u32);
        (*(gmu)).stats_interval = (((4 as i32)) as u32);
        kobject_init_and_add((((&raw mut (*(gmu)).log_kobj)) as *mut kobject), (((((&raw mut (log_kobj_type))) as *mut kobj_type)) as *const kobj_type), (((&raw mut (*(dev)).kobj)) as *mut kobject), ((b"log\0".as_ptr()) as *const u8));
        kobject_init_and_add((((&raw mut (*(gmu)).stats_kobj)) as *mut kobject), (((((&raw mut (stats_kobj_type))) as *mut kobj_type)) as *const kobj_type), (((&raw mut (*(dev)).kobj)) as *mut kobject), ((b"stats\0".as_ptr()) as *const u8));
        of_property_read_u32(((((*(((*(device)).gmu_core).pdev)).dev).of_node) as *const device_node), ((b"qcom,gmu-perf-ddr-bw\0".as_ptr()) as *const u8), (((&raw mut (*(gmu)).perf_ddr_bw)) as *mut u32));
        {
            spinlock_check((((&raw mut ((*(gmu)).hfi).cmdq_lock)) as *mut spinlock));
            (*((((&raw mut ((*(gmu)).hfi).cmdq_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        (*(gmu)).irq = kgsl_request_irq(((*(device)).gmu_core).pdev, ((b"gmu\0".as_ptr()) as *const u8), Some(gen8_gmu_irq_handler), ((device) as *mut core::ffi::c_void));
        if (((*(gmu)).irq) >= ((0 as i32))) {
            return (0 as i32);
        }
        ret = (*(gmu)).irq;
    } // label: error
    gen8_gmu_remove(device);
    return ret;
    0 as i32
}

// source line 2464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_halt_gbif(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    kgsl_regwrite(device, (((15429 as i32)) as u32), (((1 as u64)) as u32));
    ret = adreno_wait_for_halt_ack(device, (15430 as i32), (((1 as u64)) as u32));
    kgsl_regwrite(device, (((15429 as i32)) as u32), (((2 as u64)) as u32));
    ret = adreno_wait_for_halt_ack(device, (15430 as i32), (((2 as u64)) as u32));
    kgsl_regwrite(device, (((15429 as i32)) as u32), (0 as u32));
    return ret;
}

// source line 2485
unsafe extern "C" fn gen8_gmu_power_off(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        gmu = to_gen8_gmu(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        ret = (0 as i32);
        if (*(device)).gmu_fault {
            break '__lbl_error;
        }
        ret = gen8_gmu_wait_for_lowest_idle(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = gen8_complete_rpmh_votes(gmu, (((2 as i32)) as u32));
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = gen8_gmu_notify_slumber(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = gen8_gmu_wait_for_idle(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = gen8_rscc_sleep_sequence(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        gen8_rdpm_mx_freq_update(gmu, (0 as u32));
        ret = gen8_halt_gbif(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        gen8_gmu_irq_disable(adreno_dev);
        gen8_hfi_stop(adreno_dev);
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
        kgsl_pwrctrl_disable_cx_gdsc(device);
        gen8_rdpm_cx_freq_update(gmu, (0 as u32));
        kgsl_pwrctrl_set_state(device, (0 as u32));
        return (0 as i32);
    } // label: error
    gen8_gmu_irq_disable(adreno_dev);
    gen8_hfi_stop(adreno_dev);
    gen8_gmu_suspend(adreno_dev);
    return ret;
    0 as i32
}

// source line 2544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_enable_gpu_irq(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_pwrctrl_irq(device, ((1 as i32)) != 0);
    adreno_irqctrl(adreno_dev, (1 as i32));
}

// source line 2553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_disable_gpu_irq(mut adreno_dev: *mut adreno_device) {
    kgsl_pwrctrl_irq((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), ((0 as i32)) != 0);
    if gen8_gmu_gx_is_on(adreno_dev) {
        adreno_irqctrl(adreno_dev, (0 as i32));
    }
}

// source line 2561
unsafe extern "C" fn gen8_gpu_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gen8_core: *const adreno_gen8_core = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gen8_core);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_oob_clear: {
            gen8_core = to_gen8_core(adreno_dev);
            device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
            adreno_set_active_ctxs_null(adreno_dev);
            ret = kgsl_mmu_start(device);
            if (ret) != 0 {
                break '__lbl_err;
            }
            ret = gen8_gmu_oob_set(device, (0 as u32));
            if (ret) != 0 {
                break '__lbl_oob_clear;
            }
            ret = gen8_gmu_hfi_start_msg(adreno_dev);
            if (ret) != 0 {
                break '__lbl_oob_clear;
            }
            memset((((((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data)) as *mut core::ffi::c_void), (0 as i32), (52u64));
            gen8_start(adreno_dev);
            if ((!((*(gen8_core)).qos_value).is_null()) && ((((adreno_is_preemption_enabled(adreno_dev)) as i32)) != 0)) {
                kgsl_regwrite(device, (((8 as i32)) as u32), (*((*(gen8_core)).qos_value).wrapping_offset(((*((*(adreno_dev)).cur_rb)).id) as isize)));
            }
            adreno_coresight_start(adreno_dev);
            adreno_perfcounter_start(adreno_dev);
            kgsl_mmu_clear_fsr((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu));
            gen8_enable_gpu_irq(adreno_dev);
            ret = gen8_rb_start(adreno_dev);
            if (ret) != 0 {
                gen8_disable_gpu_irq(adreno_dev);
                break '__lbl_oob_clear;
            }
            if !((*(device)).snapshot).is_null() {
                (*((*(device)).snapshot)).recovered = ((1 as i32)) != 0;
            }
            adreno_dispatcher_start(device);
            { let __lp = ((&raw mut (*(device)).reset_counter)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            gen8_gmu_oob_clear(device, (0 as u32));
            return (0 as i32);
        } // label: oob_clear
        gen8_gmu_oob_clear(device, (0 as u32));
    } // label: err
    gen8_gmu_power_off(adreno_dev);
    return ret;
    0 as i32
}

// source line 2632
unsafe extern "C" fn gmu_idle_timer(mut t: *mut timer_list) {
    let mut device: *mut kgsl_device = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1640 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    kgsl_schedule_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct));
}

// source line 2640
unsafe extern "C" fn gen8_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen8_gmu_137();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return (0 as i32);
    }
    kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
    ret = gen8_gmu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_gpu_boot(adreno_dev);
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

// source line 2671
unsafe extern "C" fn gen8_first_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut ret: i32 = 0 as i32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return gen8_boot(adreno_dev);
        }
        return (0 as i32);
    }
    ret = gen8_ringbuffer_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_microcode_read(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_gmu_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
    ret = gen8_gmu_first_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_gpu_boot(adreno_dev);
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
    return (0 as i32);
}

// source line 2752
unsafe extern "C" fn gen8_irq_pending(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    kgsl_regread(device, (((106 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    return (((((status) & ((*(adreno_dev)).irq_mask))) != 0) || ((atomic_read((((((&raw mut (*(adreno_dev)).pending_irq_refcnt)) as *mut atomic_t)) as *const atomic_t))) != 0));
}

// source line 2764
unsafe extern "C" fn gen8_power_off(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_no_gx_power: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen8_gmu(adreno_dev);
        { let mut __ret_warn_on: i32 = (((!((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen8_gmu_138();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        adreno_suspend_context(device);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return (0 as i32);
        }
        kgsl_pwrctrl_request_state(device, (((128 as i32)) as u32));
        ret = gen8_gmu_oob_set(device, (0 as u32));
        if (ret) != 0 {
            break '__lbl_no_gx_power;
        }
        if gen8_irq_pending(adreno_dev) {
            gen8_gmu_oob_clear(device, (0 as u32));
            return ((16 as i32)).wrapping_neg();
        }
        kgsl_pwrscale_update_stats(device);
        adreno_coresight_stop(adreno_dev);
        adreno_irqctrl(adreno_dev, (0 as i32));
    } // label: no_gx_power
    gen8_gmu_oob_clear(device, (0 as u32));
    kgsl_pwrctrl_irq(device, ((0 as i32)) != 0);
    gen8_gmu_power_off(adreno_dev);
    adreno_set_active_ctxs_null(adreno_dev);
    adreno_dispatcher_stop(adreno_dev);
    adreno_ringbuffer_stop(adreno_dev);
    adreno_llcc_slice_deactivate(adreno_dev);
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    timer_delete_sync((((&raw mut (*(device)).idle_timer)) as *mut timer_list));
    kgsl_pwrscale_sleep(device);
    kgsl_pwrctrl_clear_l3_vote(device);
    gen8_reset_preempt_records(adreno_dev);
    kgsl_pwrctrl_set_state(device, (((128 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 2835
unsafe extern "C" fn gmu_idle_check(mut work: *mut work_struct) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1608 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        gmu = to_gen8_gmu(adreno_dev);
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
        ret = gen8_power_off(adreno_dev);
        if ((ret) == (((16 as i32)).wrapping_neg())) {
            kgsl_pwrscale_update(device);
            kgsl_start_idle_timer(device);
        }
    } // label: done
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 2879
unsafe extern "C" fn gen8_gmu_first_open(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = gen8_first_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
    adreno_active_count_put(adreno_dev);
    return (0 as i32);
}

// source line 2903
unsafe extern "C" fn gen8_gmu_last_close(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return gen8_power_off(adreno_dev);
    }
    return (0 as i32);
}

// source line 2913
unsafe extern "C" fn gen8_gmu_active_count_get(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen8_gmu_139();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32)))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        ret = gen8_boot(adreno_dev);
    }
    if ((ret) == ((0 as i32))) {
        atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
    }
    trace_kgsl_active_count(device, ((core::ptr::null_mut::<core::ffi::c_void>()) as u64));
    return ret;
}

// source line 2938
unsafe extern "C" fn gen8_gmu_pm_suspend(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen8_gmu(adreno_dev);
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
            gen8_power_off(adreno_dev);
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

// source line 2979
unsafe extern "C" fn gen8_gmu_pm_resume(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"resume invoked without a suspend\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_gen8_gmu_140();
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

// source line 2995
unsafe extern "C" fn gen8_gmu_touch_wakeup(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen8_gmu(adreno_dev);
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            return;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_done;
        }
        kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
        ret = gen8_gmu_boot(adreno_dev);
        if (ret) != 0 {
            return;
        }
        ret = gen8_gpu_boot(adreno_dev);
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

// source line 3052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_device_probe(mut pdev: *mut platform_device, mut chipid: u32, mut gpucore: *const adreno_gpu_core) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gen8_dev: *mut gen8_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_device);
    let mut ret: i32 = 0 as i32;
    gen8_dev = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (19704u64), (3264 as u32))) as *mut gen8_device);
    if (!(!(gen8_dev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    adreno_dev = (((&raw mut (*(gen8_dev)).adreno_dev)) as *mut adreno_device);
    (*(adreno_dev)).irq_mask = (((869434306 as i32)) as u32);
    ret = gen8_probe_common(pdev, adreno_dev, chipid, gpucore);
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

// source line 3086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_reset(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    gen8_disable_gpu_irq(adreno_dev);
    gen8_gmu_irq_disable(adreno_dev);
    gen8_hfi_stop(adreno_dev);
    gen8_gmu_suspend(adreno_dev);
    gen8_reset_preempt_records(adreno_dev);
    adreno_llcc_slice_deactivate(adreno_dev);
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    return gen8_boot(adreno_dev);
}

// source line 3109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_hfi_probe(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu_pdev: *mut platform_device = ((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev;
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut hfi: *mut gen8_hfi = (((&raw mut (*(gmu)).hfi)) as *mut gen8_hfi);
    (*(hfi)).irq = kgsl_request_irq(gmu_pdev, ((b"hfi\0".as_ptr()) as *const u8), Some(gen8_hfi_irq_handler), (((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device)) as *mut core::ffi::c_void));
    return (if (((*(hfi)).irq) < ((0 as i32))) { (*(hfi)).irq } else { (0 as i32) });
}

// source line 3121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_gmu_add_to_minidump(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    let mut ret: i32 = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_gen8_device\0".as_ptr()) as *const u8), ((gen8_dev) as *mut core::ffi::c_void), (19704u64));
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_gmu_log\0".as_ptr()) as *const u8), (*(((*(gen8_dev)).gmu).gmu_log)).hostptr, (*(((*(gen8_dev)).gmu).gmu_log)).size);
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_hfi_mem\0".as_ptr()) as *const u8), (*((((*(gen8_dev)).gmu).hfi).hfi_mem)).hostptr, (*((((*(gen8_dev)).gmu).hfi).hfi_mem)).size);
    return ret;
}

// source line 3143
unsafe extern "C" fn gen8_gmu_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((master) as *const device))) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut gen8_gpudev: *const gen8_gpudev = to_gen8_gpudev(gpudev);
    let mut ret: i32 = 0 as i32;
    ret = gen8_gmu_probe(device, { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) });
    if (ret) != 0 {
        return ret;
    }
    if ((*(gen8_gpudev)).hfi_probe).is_some() {
        ret = (((*(gen8_gpudev)).hfi_probe).unwrap_unchecked())(adreno_dev);
        if (ret) != 0 {
            gen8_gmu_remove(device);
            return ret;
        }
    }
    return (0 as i32);
}

// source line 3167
unsafe extern "C" fn gen8_gmu_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((master) as *const device))) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut gen8_gpudev: *const gen8_gpudev = to_gen8_gpudev(gpudev);
    if ((*(gen8_gpudev)).hfi_remove).is_some() {
        (((*(gen8_gpudev)).hfi_remove).unwrap_unchecked())(adreno_dev);
    }
    gen8_gmu_remove(device);
}

// source line 3186
unsafe extern "C" fn gen8_gmu_probe_dev(mut pdev: *mut platform_device) -> i32 {
    return component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (gen8_gmu_component_ops))) as *const component_ops));
}

// source line 3191
unsafe extern "C" fn gen8_gmu_remove_dev(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (gen8_gmu_component_ops))) as *const component_ops));
}

