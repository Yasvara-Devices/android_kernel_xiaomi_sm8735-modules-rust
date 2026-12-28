// ===========================================================================
// LAYER 1: Module Core Logic — adreno_sysfs
// Source: qcom/opensource/graphics-kernel/adreno_sysfs.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t70_trace_adreno_dcvs_tuning"]
    fn trace_adreno_dcvs_tuning(param: u32, mingap: u32, penalty: u32, numbusy: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static adreno_attr_ft_policy: adreno_sysfs_attribute_u32 = unsafe { { let mut __init: adreno_sysfs_attribute_u32 = core::mem::zeroed();
__init.attr.attr.name = ((b"ft_policy\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_u32);
__init.attr.store = Some(adreno_sysfs_store_u32);
__init.show = Some(_ft_policy_show);
__init.store = Some(_ft_policy_store);
__init } };
    pub static adreno_attr_ft_pagefault_policy: adreno_sysfs_attribute_u32 = unsafe { { let mut __init: adreno_sysfs_attribute_u32 = core::mem::zeroed();
__init.attr.attr.name = ((b"ft_pagefault_policy\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_u32);
__init.attr.store = Some(adreno_sysfs_store_u32);
__init.show = Some(_ft_pagefault_policy_show);
__init.store = Some(_ft_pagefault_policy_store);
__init } };
    pub static adreno_attr_rt_bus_hint: adreno_sysfs_attribute_u32 = unsafe { { let mut __init: adreno_sysfs_attribute_u32 = core::mem::zeroed();
__init.attr.attr.name = ((b"rt_bus_hint\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_u32);
__init.attr.store = Some(adreno_sysfs_store_u32);
__init.show = Some(_rt_bus_hint_show);
__init.store = Some(_rt_bus_hint_store);
__init } };
    pub static adreno_attr_ft_hang_intr_status: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"ft_hang_intr_status\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>::None);
__init.show = Some(_ft_hang_intr_status_show);
__init } };
    pub static adreno_attr_gpu_llc_slice_enable: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"gpu_llc_slice_enable\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_gpu_llc_slice_enable_show);
__init.store = Some(_gpu_llc_slice_enable_store);
__init } };
    pub static adreno_attr_gpuhtw_llc_slice_enable: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"gpuhtw_llc_slice_enable\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_gpuhtw_llc_slice_enable_show);
__init.store = Some(_gpuhtw_llc_slice_enable_store);
__init } };
    pub static mut dev_attr_wake_nice: dev_ext_attribute = unsafe { { let mut __init: dev_ext_attribute = core::mem::zeroed();
__init.attr.attr.name = ((b"wake_nice\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(device_show_int as *const ());
__init.attr.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(device_store_int as *const ());
__init.var = (((((&raw mut (adreno_wake_nice))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    pub static mut dev_attr_wake_timeout: dev_ext_attribute = unsafe { { let mut __init: dev_ext_attribute = core::mem::zeroed();
__init.attr.attr.name = ((b"wake_timeout\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>>(device_show_int as *const ());
__init.attr.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(device_store_int as *const ());
__init.var = (((((&raw mut (adreno_wake_timeout))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static adreno_attr_sptp_pc: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"sptp_pc\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_sptp_pc_show);
__init.store = Some(_sptp_pc_store);
__init } };
    pub static adreno_attr_lm: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"lm\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_lm_show);
__init.store = Some(_lm_store);
__init } };
    pub static adreno_attr_hwcg: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"hwcg\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_hwcg_show);
__init.store = Some(_hwcg_store);
__init } };
    pub static adreno_attr_throttling: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"throttling\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_throttling_show);
__init.store = Some(_throttling_store);
__init } };
    pub static adreno_attr_ifpc: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"ifpc\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_ifpc_show);
__init.store = Some(_ifpc_store);
__init } };
    pub static adreno_attr_ifpc_count: adreno_sysfs_attribute_u32 = unsafe { { let mut __init: adreno_sysfs_attribute_u32 = core::mem::zeroed();
__init.attr.attr.name = ((b"ifpc_count\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_u32);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>::None);
__init.show = Some(_ifpc_count_show);
__init } };
    pub static adreno_attr_acd: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"acd\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_acd_show);
__init.store = Some(_acd_store);
__init } };
    pub static adreno_attr_bcl: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"bcl\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_bcl_show);
__init.store = Some(_bcl_store);
__init } };
    pub static adreno_attr_clx: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"clx\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_clx_show);
__init.store = Some(_clx_store);
__init } };
    pub static adreno_attr_l3_vote: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"l3_vote\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_l3_vote_show);
__init.store = Some(_l3_vote_store);
__init } };
    pub static adreno_attr_perfcounter: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"perfcounter\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_perfcounter_show);
__init.store = Some(_perfcounter_store);
__init } };
    pub static adreno_attr_lpac: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"lpac\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_lpac_show);
__init.store = Some(_lpac_store);
__init } };
    pub static adreno_attr_dms: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"dms\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_dms_show);
__init.store = Some(_dms_store);
__init } };
    pub static adreno_attr_touch_wake: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"touch_wake\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_touch_wake_show);
__init.store = Some(_touch_wake_store);
__init } };
    pub static adreno_attr_gmu_ab: adreno_sysfs_attribute_bool = unsafe { { let mut __init: adreno_sysfs_attribute_bool = core::mem::zeroed();
__init.attr.attr.name = ((b"gmu_ab\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_bool);
__init.attr.store = Some(adreno_sysfs_store_bool);
__init.show = Some(_gmu_ab_show);
__init.store = Some(_gmu_ab_store);
__init } };
    pub static mut dev_attr_gpu_model: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gpu_model\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(gpu_model_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_gpufaults: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gpufaults\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(gpufaults_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_gpufault_procs: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gpufault_procs\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(gpufault_procs_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static adreno_attr_dcvs_tuning_mingap: adreno_sysfs_attribute_u32 = unsafe { { let mut __init: adreno_sysfs_attribute_u32 = core::mem::zeroed();
__init.attr.attr.name = ((b"dcvs_tuning_mingap\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_u32);
__init.attr.store = Some(adreno_sysfs_store_u32);
__init.show = Some(_dcvs_tuning_mingap_show);
__init.store = Some(_dcvs_tuning_mingap_store);
__init } };
    pub static adreno_attr_dcvs_tuning_penalty: adreno_sysfs_attribute_u32 = unsafe { { let mut __init: adreno_sysfs_attribute_u32 = core::mem::zeroed();
__init.attr.attr.name = ((b"dcvs_tuning_penalty\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_u32);
__init.attr.store = Some(adreno_sysfs_store_u32);
__init.show = Some(_dcvs_tuning_penalty_show);
__init.store = Some(_dcvs_tuning_penalty_store);
__init } };
    pub static adreno_attr_dcvs_tuning_numbusy: adreno_sysfs_attribute_u32 = unsafe { { let mut __init: adreno_sysfs_attribute_u32 = core::mem::zeroed();
__init.attr.attr.name = ((b"dcvs_tuning_numbusy\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((420 as i32)) as u16);
__init.attr.show = Some(adreno_sysfs_show_u32);
__init.attr.store = Some(adreno_sysfs_store_u32);
__init.show = Some(_dcvs_tuning_numbusy_show);
__init.store = Some(_dcvs_tuning_numbusy_store);
__init } };
    pub static mut _attr_list: [*const attribute; 30] = unsafe { { let mut __init: [*const attribute; 30] = core::mem::zeroed();
__init[0] = (((&raw const ((adreno_attr_ft_policy).attr).attr)) as *const attribute);
__init[1] = (((&raw const ((adreno_attr_ft_pagefault_policy).attr).attr)) as *const attribute);
__init[2] = (((&raw const ((adreno_attr_rt_bus_hint).attr).attr)) as *const attribute);
__init[3] = (((&raw const ((adreno_attr_ft_hang_intr_status).attr).attr)) as *const attribute);
__init[4] = (((((&raw mut ((dev_attr_wake_nice).attr).attr)) as *mut attribute)) as *const attribute);
__init[5] = (((((&raw mut ((dev_attr_wake_timeout).attr).attr)) as *mut attribute)) as *const attribute);
__init[6] = (((&raw const ((adreno_attr_sptp_pc).attr).attr)) as *const attribute);
__init[7] = (((&raw const ((adreno_attr_lm).attr).attr)) as *const attribute);
__init[8] = (((&raw const ((adreno_attr_hwcg).attr).attr)) as *const attribute);
__init[9] = (((&raw const ((adreno_attr_throttling).attr).attr)) as *const attribute);
__init[10] = (((&raw const ((adreno_attr_gpu_llc_slice_enable).attr).attr)) as *const attribute);
__init[11] = (((&raw const ((adreno_attr_gpuhtw_llc_slice_enable).attr).attr)) as *const attribute);
__init[12] = (((&raw const ((adreno_attr_ifpc).attr).attr)) as *const attribute);
__init[13] = (((&raw const ((adreno_attr_ifpc_count).attr).attr)) as *const attribute);
__init[14] = (((&raw const ((adreno_attr_acd).attr).attr)) as *const attribute);
__init[15] = (((&raw const ((adreno_attr_bcl).attr).attr)) as *const attribute);
__init[16] = (((((&raw mut (dev_attr_gpu_model).attr)) as *mut attribute)) as *const attribute);
__init[17] = (((&raw const ((adreno_attr_l3_vote).attr).attr)) as *const attribute);
__init[18] = (((&raw const ((adreno_attr_perfcounter).attr).attr)) as *const attribute);
__init[19] = (((&raw const ((adreno_attr_lpac).attr).attr)) as *const attribute);
__init[20] = (((&raw const ((adreno_attr_dms).attr).attr)) as *const attribute);
__init[21] = (((&raw const ((adreno_attr_touch_wake).attr).attr)) as *const attribute);
__init[22] = (((&raw const ((adreno_attr_gmu_ab).attr).attr)) as *const attribute);
__init[23] = (((&raw const ((adreno_attr_clx).attr).attr)) as *const attribute);
__init[24] = (((((&raw mut (dev_attr_gpufaults).attr)) as *mut attribute)) as *const attribute);
__init[25] = (((((&raw mut (dev_attr_gpufault_procs).attr)) as *mut attribute)) as *const attribute);
__init[26] = (((&raw const ((adreno_attr_dcvs_tuning_mingap).attr).attr)) as *const attribute);
__init[27] = (((&raw const ((adreno_attr_dcvs_tuning_penalty).attr).attr)) as *const attribute);
__init[28] = (((&raw const ((adreno_attr_dcvs_tuning_numbusy).attr).attr)) as *const attribute);
__init[29] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute);
__init } };
    pub static gpu_sysfs_attr_gpu_model: kgsl_gpu_sysfs_attr = unsafe { { let mut __init: kgsl_gpu_sysfs_attr = core::mem::zeroed();
__init.attr.name = ((b"gpu_model\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(_gpu_model_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kgsl_device, *const u8, u64) -> i64>::None);
__init } };
}
use __globals::adreno_attr_ft_policy;
use __globals::adreno_attr_ft_pagefault_policy;
use __globals::adreno_attr_rt_bus_hint;
use __globals::adreno_attr_ft_hang_intr_status;
use __globals::adreno_attr_gpu_llc_slice_enable;
use __globals::adreno_attr_gpuhtw_llc_slice_enable;
use __globals::dev_attr_wake_nice;
use __globals::dev_attr_wake_timeout;
use __globals::adreno_attr_sptp_pc;
use __globals::adreno_attr_lm;
use __globals::adreno_attr_hwcg;
use __globals::adreno_attr_throttling;
use __globals::adreno_attr_ifpc;
use __globals::adreno_attr_ifpc_count;
use __globals::adreno_attr_acd;
use __globals::adreno_attr_bcl;
use __globals::adreno_attr_clx;
use __globals::adreno_attr_l3_vote;
use __globals::adreno_attr_perfcounter;
use __globals::adreno_attr_lpac;
use __globals::adreno_attr_dms;
use __globals::adreno_attr_touch_wake;
use __globals::adreno_attr_gmu_ab;
use __globals::dev_attr_gpu_model;
use __globals::dev_attr_gpufaults;
use __globals::dev_attr_gpufault_procs;
use __globals::adreno_attr_dcvs_tuning_mingap;
use __globals::adreno_attr_dcvs_tuning_penalty;
use __globals::adreno_attr_dcvs_tuning_numbusy;
use __globals::_attr_list;
use __globals::gpu_sysfs_attr_gpu_model;

// source line 20
unsafe extern "C" fn _gpu_model_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), adreno_get_gpu_model(device))) as i64);
}

// source line 25
unsafe extern "C" fn gpu_model_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return _gpu_model_show(device, buf);
}

// source line 33
unsafe extern "C" fn _l3_vote_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if ((((*((*(adreno_dev)).gpucore)).features) & ((8192 as u64)))) != 0 {
        (*(device)).l3_vote = val;
    }
    return (0 as i32);
}

// source line 43
unsafe extern "C" fn _l3_vote_show(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    return (*(device)).l3_vote;
}

// source line 50
unsafe extern "C" fn _ft_policy_store(mut adreno_dev: *mut adreno_device, mut val: u32) -> i32 {
    (*(adreno_dev)).ft_policy = ((((val) as u64)) & ((255 as u64)));
    return (0 as i32);
}

// source line 57
unsafe extern "C" fn _ft_policy_show(mut adreno_dev: *mut adreno_device) -> u32 {
    return (((*(adreno_dev)).ft_policy) as u32);
}

// source line 62
unsafe extern "C" fn _ft_pagefault_policy_store(mut adreno_dev: *mut adreno_device, mut val: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    { let __old = val; let __nv = (__old & ((((15 as u64)) as u32))); val = __nv; __nv };
    if (((*(device)).state) == ((((2 as i32)) as u32))) {
        ret = kgsl_mmu_set_pagefault_policy((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), ((val) as u64));
    }
    if ((ret) == ((0 as i32))) {
        ((*(device)).mmu).pfpolicy = ((val) as u64);
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 83
unsafe extern "C" fn _ft_pagefault_policy_show(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    return ((((*(device)).mmu).pfpolicy) as u32);
}

// source line 90
unsafe extern "C" fn _rt_bus_hint_store(mut adreno_dev: *mut adreno_device, mut val: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwrctrl: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if ((val) > (((*((((&raw mut (*(pwrctrl)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((0 as i32)) as isize))).bus_max)) {
        return ((22 as i32)).wrapping_neg();
    }
    adreno_power_cycle_u32(adreno_dev, (((&raw mut (*(pwrctrl)).rt_bus_hint)) as *mut u32), val);
    return (0 as i32);
}

// source line 102
unsafe extern "C" fn _rt_bus_hint_show(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    return ((*(device)).pwrctrl).rt_bus_hint;
}

// source line 129
unsafe extern "C" fn __dcvs_tuning_scm_entry(mut adreno_dev: *mut adreno_device, mut param: u32, mut val: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut mingap: u32 = (0 as u32);
    let mut penalty: u32 = (0 as u32);
    let mut numbusy: u32 = (0 as u32);
    let mut save: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    match ((param) as i128) {
        0 => '__kf_sw_1: {
            mingap = (((((32 as u64)) | ({ {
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
((((val) as u64)) & ((31 as u64))) } }))) as u32);
            save = (((&raw mut (*(adreno_dev)).dcvs_tuning_mingap_lvl)) as *mut u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            penalty = (((((32 as u64)) | ({ {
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
((((val) as u64)) & ((31 as u64))) } }))) as u32);
            save = (((&raw mut (*(adreno_dev)).dcvs_tuning_penalty_lvl)) as *mut u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            numbusy = (((((32 as u64)) | ({ {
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
((((val) as u64)) & ((31 as u64))) } }))) as u32);
            save = (((&raw mut (*(adreno_dev)).dcvs_tuning_numbusy_lvl)) as *mut u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (!((mutex_trylock((((&raw mut (*(adreno_dev)).dcvs_tuning_mutex)) as *mut mutex))) != 0)) {
        return ((35 as i32)).wrapping_neg();
    }
    ret = qcom_scm_kgsl_dcvs_tuning(mingap, penalty, numbusy);
    if ((ret) == ((0 as i32))) {
        (*(save)) = val;
        trace_adreno_dcvs_tuning(param, (*(adreno_dev)).dcvs_tuning_mingap_lvl, (*(adreno_dev)).dcvs_tuning_penalty_lvl, (*(adreno_dev)).dcvs_tuning_numbusy_lvl);
    }
    mutex_unlock((((&raw mut (*(adreno_dev)).dcvs_tuning_mutex)) as *mut mutex));
    return ret;
}

// source line 175
unsafe extern "C" fn _dcvs_tuning_mingap_store(mut adreno_dev: *mut adreno_device, mut val: u32) -> i32 {
    if ((val) > ((((3 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return __dcvs_tuning_scm_entry(adreno_dev, (0 as u32), val);
}

// source line 184
unsafe extern "C" fn _dcvs_tuning_mingap_show(mut adreno_dev: *mut adreno_device) -> u32 {
    return (*(adreno_dev)).dcvs_tuning_mingap_lvl;
}

// source line 189
unsafe extern "C" fn _dcvs_tuning_penalty_store(mut adreno_dev: *mut adreno_device, mut val: u32) -> i32 {
    if ((val) > ((((3 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return __dcvs_tuning_scm_entry(adreno_dev, (((1 as i32)) as u32), val);
}

// source line 198
unsafe extern "C" fn _dcvs_tuning_penalty_show(mut adreno_dev: *mut adreno_device) -> u32 {
    return (*(adreno_dev)).dcvs_tuning_penalty_lvl;
}

// source line 203
unsafe extern "C" fn _dcvs_tuning_numbusy_store(mut adreno_dev: *mut adreno_device, mut val: u32) -> i32 {
    if ((val) > ((((3 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    return __dcvs_tuning_scm_entry(adreno_dev, (((2 as i32)) as u32), val);
}

// source line 212
unsafe extern "C" fn _dcvs_tuning_numbusy_show(mut adreno_dev: *mut adreno_device) -> u32 {
    return (*(adreno_dev)).dcvs_tuning_numbusy_lvl;
}

// source line 217
unsafe extern "C" fn _gpu_llc_slice_enable_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((((IS_ERR_OR_NULL((((*(adreno_dev)).gpu_llc_slice) as *const core::ffi::c_void))) as i32)) != 0) || ((((((*(adreno_dev)).gpu_llc_slice_enable) as i32)) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).gpu_llc_slice_enable)) as *mut bool), val);
}

// source line 227
unsafe extern "C" fn _gpu_llc_slice_enable_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).gpu_llc_slice_enable;
}

// source line 232
unsafe extern "C" fn _gpuhtw_llc_slice_enable_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((((IS_ERR_OR_NULL((((*(adreno_dev)).gpuhtw_llc_slice) as *const core::ffi::c_void))) as i32)) != 0) || ((((((*(adreno_dev)).gpuhtw_llc_slice_enable) as i32)) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).gpuhtw_llc_slice_enable)) as *mut bool), val);
}

// source line 242
unsafe extern "C" fn _gpuhtw_llc_slice_enable_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).gpuhtw_llc_slice_enable;
}

// source line 247
unsafe extern "C" fn _ft_hang_intr_status_show(mut adreno_dev: *mut adreno_device) -> bool {
    return ((1 as i32)) != 0;
}

// source line 253
unsafe extern "C" fn _hwcg_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((((*(adreno_dev)).hwcg_enabled) as i32)) == (((val) as i32))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).hwcg_enabled)) as *mut bool), val);
}

// source line 262
unsafe extern "C" fn _hwcg_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).hwcg_enabled;
}

// source line 267
unsafe extern "C" fn _throttling_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((!((adreno_is_a540(adreno_dev)) != 0))) || ((((((*(adreno_dev)).throttling_enabled) as i32)) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).throttling_enabled)) as *mut bool), val);
}

// source line 277
unsafe extern "C" fn _throttling_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).throttling_enabled;
}

// source line 282
unsafe extern "C" fn _sptp_pc_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((!(((((*((*(adreno_dev)).gpucore)).features) & ((1 as u64)))) != 0))) || ((((((*(adreno_dev)).sptp_pc_enabled) as i32)) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).sptp_pc_enabled)) as *mut bool), val);
}

// source line 292
unsafe extern "C" fn _sptp_pc_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).sptp_pc_enabled;
}

// source line 297
unsafe extern "C" fn _lm_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((!(((((*((*(adreno_dev)).gpucore)).features) & ((8 as u64)))) != 0))) || ((((((*(adreno_dev)).lm_enabled) as i32)) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).lm_enabled)) as *mut bool), val);
}

// source line 307
unsafe extern "C" fn _lm_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).lm_enabled;
}

// source line 312
unsafe extern "C" fn _ifpc_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    return gmu_core_dev_ifpc_store((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), ((val) as u32));
}

// source line 317
unsafe extern "C" fn _ifpc_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (gmu_core_dev_ifpc_isenabled((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))) != 0;
}

// source line 322
unsafe extern "C" fn _touch_wake_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if val {
        adreno_touch_wake((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device));
    }
    return (0 as i32);
}

// source line 329
unsafe extern "C" fn _touch_wake_show(mut adreno_dev: *mut adreno_device) -> bool {
    return ((0 as i32)) != 0;
}

// source line 334
unsafe extern "C" fn _ifpc_count_show(mut adreno_dev: *mut adreno_device) -> u32 {
    return (*(adreno_dev)).ifpc_count;
}

// source line 339
unsafe extern "C" fn _acd_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).acd_enabled;
}

// source line 344
unsafe extern "C" fn _acd_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    return gmu_core_dev_acd_set((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), val);
}

// source line 349
unsafe extern "C" fn _gmu_ab_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).gmu_ab;
}

// source line 354
unsafe extern "C" fn _gmu_ab_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((((((*(adreno_dev)).gmu_ab) as i32)) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).gmu_ab)) as *mut bool), val);
}

// source line 364
unsafe extern "C" fn _bcl_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).bcl_enabled;
}

// source line 369
unsafe extern "C" fn _bcl_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((!(((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0))) || ((((((*(adreno_dev)).bcl_enabled) as i32)) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).bcl_enabled)) as *mut bool), val);
}

// source line 379
unsafe extern "C" fn _clx_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).clx_enabled;
}

// source line 384
unsafe extern "C" fn _clx_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((!(((((*((*(adreno_dev)).gpucore)).features) & ((1048576 as u64)))) != 0))) || ((((((*(adreno_dev)).clx_enabled) as i32)) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).clx_enabled)) as *mut bool), val);
}

// source line 392
unsafe extern "C" fn _dms_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).dms_enabled;
}

// source line 397
unsafe extern "C" fn _dms_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((((((*(adreno_dev)).dms_enabled) as i32)) == (((val) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).dms_enabled)) as *mut bool), val);
}

// source line 406
unsafe extern "C" fn _perfcounter_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).perfcounter;
}

// source line 411
unsafe extern "C" fn _perfcounter_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    if (((((*(adreno_dev)).perfcounter) as i32)) == (((val) as i32))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).perfcounter)) as *mut bool), val);
}

// source line 419
unsafe extern "C" fn _lpac_show(mut adreno_dev: *mut adreno_device) -> bool {
    return (*(adreno_dev)).lpac_enabled;
}

// source line 424
unsafe extern "C" fn _lpac_store(mut adreno_dev: *mut adreno_device, mut val: bool) -> i32 {
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if ((*(gpudev)).lpac_store).is_some() {
        return (((*(gpudev)).lpac_store).unwrap_unchecked())(adreno_dev, val);
    } else {
        return ((22 as i32)).wrapping_neg();
    }
    0 as i32
}

// source line 434
unsafe extern "C" fn gpufaults_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut count: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    _raw_read_lock((((&raw mut (*(adreno_dev)).fault_stats_lock)) as *mut rwlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            { let __old = count; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((count) as isize), (((4094 as u64)).wrapping_sub(count)), ((b"%u \0".as_ptr()) as *const u8), (*((((&raw mut (*(adreno_dev)).fault_counts)) as *mut u32)).wrapping_offset((i) as isize)))) as u64)); count = __nv; __nv };
        }
    }
    _raw_read_unlock((((&raw mut (*(adreno_dev)).fault_stats_lock)) as *mut rwlock));
    (*(buf).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = (((10 as i32)) as u8);
    return ((count) as i64);
}

// source line 452
unsafe extern "C" fn gpufault_procs_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut count: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    _raw_read_lock((((&raw mut (*(adreno_dev)).fault_stats_lock)) as *mut rwlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((10 as u64)))) { break '__kf_loop_1; }
            let mut proc: *mut adreno_fault_proc = (((((((&raw mut (*(adreno_dev)).fault_procs)) as *mut adreno_fault_proc)).wrapping_offset((i) as isize))) as *mut adreno_fault_proc);
            if (!(((*(proc)).fault_count) != 0)) {
                break '__kf_loop_1;
            }
            { let __old = count; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((count) as isize), (((4095 as u64)).wrapping_sub(count)), ((b"%s %u\n\0".as_ptr()) as *const u8), (((&raw mut (*(proc)).comm)) as *mut u8), (*(proc)).fault_count)) as u64)); count = __nv; __nv };
            if ((count) >= ((4095 as u64))) {
                break '__kf_loop_1;
            }
        }
    }
    _raw_read_unlock((((&raw mut (*(adreno_dev)).fault_stats_lock)) as *mut rwlock));
    return ((count) as i64);
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_sysfs_store_u32(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((dev_get_drvdata(((dev) as *const device))) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut _attr: *const adreno_sysfs_attribute_u32 = (({ {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_sysfs_attribute_u32) }) as *const adreno_sysfs_attribute_u32);
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    ret = (((*(_attr)).store).unwrap_unchecked())(adreno_dev, val);
    if (ret) != 0 {
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_sysfs_show_u32(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((dev_get_drvdata(((dev) as *const device))) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut _attr: *const adreno_sysfs_attribute_u32 = (({ {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_sysfs_attribute_u32) }) as *const adreno_sysfs_attribute_u32);
    return ((scnprintf(buf, (4096 as u64), ((b"0x%X\n\0".as_ptr()) as *const u8), (((*(_attr)).show).unwrap_unchecked())(adreno_dev))) as i64);
}

// source line 508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_sysfs_store_bool(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((dev_get_drvdata(((dev) as *const device))) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut _attr: *const adreno_sysfs_attribute_bool = (({ {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_sysfs_attribute_bool) }) as *const adreno_sysfs_attribute_bool);
    let mut val: bool = false;
    let mut ret: i32 = kstrtobool(buf, (((&raw mut (val))) as *mut bool));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    ret = (((*(_attr)).store).unwrap_unchecked())(adreno_dev, val);
    if (ret) != 0 {
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_sysfs_show_bool(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((dev_get_drvdata(((dev) as *const device))) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut _attr: *const adreno_sysfs_attribute_bool = (({ {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_sysfs_attribute_bool) }) as *const adreno_sysfs_attribute_bool);
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((((*(_attr)).show).unwrap_unchecked())(adreno_dev)) as i32))) as i64);
}

// source line 614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_sysfs_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = sysfs_create_files((((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), (((((&raw mut (_attr_list))) as *mut *const attribute)) as *const *const attribute));
    if (!((ret) != 0)) {
        kobject_uevent((((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), (0 as u32));
        ret = sysfs_create_file((((&raw mut (*(device)).gpu_sysfs_kobj)) as *mut kobject), (((&raw const (gpu_sysfs_attr_gpu_model).attr)) as *const attribute));
    }
    return ret;
}

