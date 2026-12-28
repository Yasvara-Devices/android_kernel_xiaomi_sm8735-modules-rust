// ===========================================================================
// LAYER 1: Module Core Logic — cam_soc_util
// Source: qcom/opensource/camera-kernel/drivers/cam_utils/cam_soc_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t7_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut clk_rgltr_bus_ops_profiling: bool = false;
    #[unsafe(no_mangle)]
    pub static mut clk_ops_profiling_hw_and_sw_voting: bool = false;
    pub static mut skip_mmrm_set_rate: u32 = 0 as u32;
    pub static __param_str_skip_mmrm_set_rate: [u8; 19] = [115u8, 107u8, 105u8, 112u8, 95u8, 109u8, 109u8, 114u8, 109u8, 95u8, 115u8, 101u8, 116u8, 95u8, 114u8, 97u8, 116u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_skip_mmrm_set_rate: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_skip_mmrm_set_rate))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (skip_mmrm_set_rate))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static mut supported_clk_info: [u8; 256] = [0 as u8; 256];
    pub static mut wrapper_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut wrapper_clk_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (wrapper_clk_list))) as *mut list_head);
__init.prev = (((&raw mut (wrapper_clk_list))) as *mut list_head);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_cesta_crm_dev: *const device = (core::ptr::null::<core::ffi::c_void>() as *const device);
    pub static cam_soc_util_clk_lvl_options: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(cam_soc_util_clk_lvl_options_open);
__init.read = Some(cam_soc_util_clk_lvl_options_read);
__init } };
    pub static cam_soc_util_clk_lvl_control: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_soc_util_clk_lvl_control_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
    pub static cam_soc_util_clk_lvl_control_low: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_soc_util_clk_lvl_control_low_open);
__init.release = Some(simple_attr_release);
__init.read = Some(simple_attr_read);
__init.write = Some(simple_attr_write);
__init.llseek = Some(generic_file_llseek);
__init } };
}
pub use __globals::clk_rgltr_bus_ops_profiling;
pub use __globals::clk_ops_profiling_hw_and_sw_voting;
use __globals::skip_mmrm_set_rate;
use __globals::__param_str_skip_mmrm_set_rate;
use __globals::__param_skip_mmrm_set_rate;
use __globals::supported_clk_info;
use __globals::wrapper_lock;
use __globals::wrapper_clk_list;
pub use __globals::cam_cesta_crm_dev;
use __globals::cam_soc_util_clk_lvl_options;
use __globals::cam_soc_util_clk_lvl_control;
use __globals::cam_soc_util_clk_lvl_control_low;

// source line 112
#[inline(always)]
unsafe extern "C" fn cam_wrapper_crm_get_device(mut name: *const u8) -> *const device {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: *const device = (core::ptr::null_mut::<core::ffi::c_void>() as *const device);
    if (((debug_bypass_drivers) & ((((8 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_crm_get_device\0".as_ptr()) as *const u8), (120 as i32), ((b"Bypass crm get device\0".as_ptr()) as *const u8));
 };
        return (((3735928559 as u32)) as *const device);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = crm_get_device(name);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: crm_get_device (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 134
#[inline(always)]
unsafe extern "C" fn cam_wrapper_crm_write_pwr_states(mut dev: *const device, mut drv_id: u32, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((8 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_crm_write_pwr_states\0".as_ptr()) as *const u8), (142 as i32), ((b"Bypass crm write pwr states\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = crm_write_pwr_states(cam_cesta_crm_dev, drv_id);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: crm_write_pwr_states (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 159
#[inline(always)]
unsafe extern "C" fn cam_wrapper_qcom_clk_crm_set_rate(mut clk: *mut clk, mut client_type: u32, mut client_idx: u32, mut pwr_st: u32, mut rate: u64, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((8 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_qcom_clk_crm_set_rate\0".as_ptr()) as *const u8), (168 as i32), ((b"Bypass qcom clk crm set rate\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = qcom_clk_crm_set_rate(clk, client_type, client_idx, pwr_st, rate);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: qcom_clk_crm_set_rate (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 184
#[inline(always)]
unsafe extern "C" fn cam_wrapper_qcom_clk_crmb_set_rate(mut clk: *mut clk, mut client_type: u32, mut client_idx: u32, mut nd_idx: u32, mut pwr_st: u32, mut ab_rate: u64, mut ib_rate: u64, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((8 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_qcom_clk_crmb_set_rate\0".as_ptr()) as *const u8), (194 as i32), ((b"Bypass qcom clk crmb set rate\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = qcom_clk_crmb_set_rate(clk, client_type, client_idx, nd_idx, pwr_st, ((ab_rate) as u32), ((ib_rate) as u32));
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: qcom_clk_crmb_set_rate (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_is_crmb_supported(mut soc_info: *mut cam_hw_soc_info) -> bool {
    let mut src_clk_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut src_clk_idx: i32 = (*(soc_info)).src_clk_idx;
    src_clk_name = (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize));
    if (*(soc_info)).is_crmb_clk {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_is_crmb_supported\0".as_ptr()) as *const u8), (217 as i32), ((b"CRMB is supported for clk %s\0".as_ptr()) as *const u8), src_clk_name);
 };
}
 };
        return ((1 as i32)) != 0;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_is_crmb_supported\0".as_ptr()) as *const u8), (220 as i32), ((b"CRMB is NOT supported for clk %s\0".as_ptr()) as *const u8), src_clk_name);
 };
}
 };
    return ((0 as i32)) != 0;
}

// source line 240
#[inline(always)]
unsafe extern "C" fn cam_wrapper_clk_set_rate(mut clk: *mut clk, mut rate: u64, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_clk_set_rate\0".as_ptr()) as *const u8), (247 as i32), ((b"Bypass clk set rate\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = clk_set_rate(clk, rate);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: clk_set_rate (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 261
#[inline(always)]
unsafe extern "C" fn cam_wrapper_clk_round_rate(mut clk: *mut clk, mut rate: u64, mut name: *const u8) -> i64 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i64 = 0 as i64;
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_clk_round_rate\0".as_ptr()) as *const u8), (268 as i32), ((b"Bypass clk round rate\0".as_ptr()) as *const u8));
 };
        return ((rate) as i64);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = clk_round_rate(clk, rate);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: clk_round_rate (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_wrapper_clk_get_rate(mut clk: *mut clk, mut name: *const u8) -> u64 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: u64 = 0 as u64;
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_clk_get_rate\0".as_ptr()) as *const u8), (289 as i32), ((b"Bypass clk get rate\0".as_ptr()) as *const u8));
 };
        return (((19200000 as i32)) as u64);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = clk_get_rate(clk);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: clk_get_rate (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 303
#[inline(always)]
unsafe extern "C" fn cam_wrapper_clk_get(mut dev: *mut device, mut id: *const u8) -> *mut clk {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_clk_get\0".as_ptr()) as *const u8), (310 as i32), ((b"Bypass clk get\0".as_ptr()) as *const u8));
 };
        return (((3735928559 as u32)) as *mut clk);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = clk_get(dev, id);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: clk_get (name, time taken in usec)\0".as_ptr()) as *const u8), id, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 324
#[inline(always)]
unsafe extern "C" fn cam_wrapper_clk_put(mut clk: *mut clk, mut name: *const u8) {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_clk_put\0".as_ptr()) as *const u8), (330 as i32), ((b"Bypass clk put\0".as_ptr()) as *const u8));
 };
        return;
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    clk_put(clk);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: clk_put (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
}

// source line 342
#[inline(always)]
unsafe extern "C" fn cam_wrapper_of_clk_get_from_provider(mut clkspec: *mut of_phandle_args, mut name: *const u8) -> *mut clk {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_of_clk_get_from_provider\0".as_ptr()) as *const u8), (350 as i32), ((b"Bypass of clk get from provider\0".as_ptr()) as *const u8));
 };
        return (((3735928559 as u32)) as *mut clk);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = of_clk_get_from_provider(clkspec);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: of_clk_get_from_provider (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 364
#[inline(always)]
unsafe extern "C" fn cam_wrapper_clk_prepare_enable(mut clk: *mut clk, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_clk_prepare_enable\0".as_ptr()) as *const u8), (371 as i32), ((b"Bypass clk prepare enable\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = clk_prepare_enable(clk);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: clk_prepare_enable (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 385
#[inline(always)]
unsafe extern "C" fn cam_wrapper_clk_disable_unprepare(mut clk: *mut clk, mut name: *const u8) {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_clk_disable_unprepare\0".as_ptr()) as *const u8), (391 as i32), ((b"Bypass clk disable unprepare\0".as_ptr()) as *const u8));
 };
        return;
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    clk_disable_unprepare(clk);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: clk_disable_unprepare (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
}

// source line 403
#[inline(always)]
unsafe extern "C" fn cam_wrapper_regulator_get(mut dev: *mut device, mut id: *const u8) -> *mut regulator {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: *mut regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_regulator_get\0".as_ptr()) as *const u8), (411 as i32), ((b"Bypass regulator get\0".as_ptr()) as *const u8));
 };
        return (((3735928559 as u32)) as *mut regulator);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = regulator_get(dev, id);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: regulator_get (name, time taken in usec)\0".as_ptr()) as *const u8), id, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 425
#[inline(always)]
unsafe extern "C" fn cam_wrapper_regulator_put(mut regulator: *mut regulator, mut name: *const u8) {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_regulator_put\0".as_ptr()) as *const u8), (431 as i32), ((b"Bypass regulator put\0".as_ptr()) as *const u8));
 };
        return;
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    regulator_put(regulator);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: regulator_put (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
}

// source line 443
#[inline(always)]
unsafe extern "C" fn cam_wrapper_regulator_disable(mut regulator: *mut regulator, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_regulator_disable\0".as_ptr()) as *const u8), (450 as i32), ((b"Bypass regulator disable\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = regulator_disable(regulator);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: regulator_disable (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 464
#[inline(always)]
unsafe extern "C" fn cam_wrapper_regulator_enable(mut regulator: *mut regulator, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_regulator_enable\0".as_ptr()) as *const u8), (471 as i32), ((b"Bypass regulator enable\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = regulator_enable(regulator);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: regulator_enable (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 485
#[inline(always)]
unsafe extern "C" fn cam_wrapper_regulator_set_voltage(mut regulator: *mut regulator, mut min_uV: i32, mut max_uV: i32, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_regulator_set_voltage\0".as_ptr()) as *const u8), (493 as i32), ((b"Bypass regulator set voltage\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = regulator_set_voltage(regulator, min_uV, max_uV);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: regulator_set_voltage (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 507
#[inline(always)]
unsafe extern "C" fn cam_wrapper_regulator_count_voltages(mut regulator: *mut regulator, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_regulator_count_voltages\0".as_ptr()) as *const u8), (515 as i32), ((b"Bypass regulator count voltages\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = regulator_count_voltages(regulator);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: regulator_count_voltages (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_wrapper_regulator_set_load(mut regulator: *mut regulator, mut uA_load: i32, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_regulator_set_load\0".as_ptr()) as *const u8), (537 as i32), ((b"Bypass regulator set load\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = regulator_set_load(regulator, uA_load);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: regulator_set_load (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_wrapper_regulator_set_mode(mut regulator: *mut regulator, mut mode: u32, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((2 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_regulator_set_mode\0".as_ptr()) as *const u8), (559 as i32), ((b"Bypass regulator set mode\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = regulator_set_mode(regulator, mode);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: regulator_set_mode (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 573
#[inline(always)]
unsafe extern "C" fn cam_wrapper_regulator_is_enabled(mut regulator: *mut regulator, mut name: *const u8) -> i32 {
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut usec: i64 = (0 as i64);
    let mut temp: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((1 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_wrapper_regulator_is_enabled\0".as_ptr()) as *const u8), (581 as i32), ((b"Bypass regulator is enabled\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
}
 };
    temp = regulator_is_enabled(regulator);
    { if clk_rgltr_bus_ops_profiling {
    ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
    { usec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
} else {
    usec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = usec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); usec = __nv; __nv };
}
 };
    trace_cam_log_event(((b"ClkRegBusOpsProfile: regulator_is_enabled (name, time taken in usec)\0".as_ptr()) as *const u8), name, ((usec) as u64), (0 as u64));
}
 };
    return temp;
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_set_bypass_drivers(mut bypass_drivers: u32) {
    debug_bypass_drivers = bypass_drivers;
    { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_soc_util_set_bypass_drivers\0".as_ptr()) as *const u8), (599 as i32), ((b"bypass drivers %d\0".as_ptr()) as *const u8), debug_bypass_drivers);
 };
}

// source line 603
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_cesta_populate_crm_device() -> i32 {
    cam_cesta_crm_dev = cam_wrapper_crm_get_device(((b"cam_crm\0".as_ptr()) as *const u8));
    if (!(!(cam_cesta_crm_dev).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_cesta_populate_crm_device\0".as_ptr()) as *const u8), (607 as i32), ((b"Failed to get cesta crm dev for %s\0".as_ptr()) as *const u8), ((b"cam_crm\0".as_ptr()) as *mut u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_cesta_channel_switch(mut cesta_client_idx: u32, mut identifier: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(cam_cesta_crm_dev).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_cesta_channel_switch\0".as_ptr()) as *const u8), (619 as i32), ((b"camera cesta crm device is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((cesta_client_idx) >= ((0 as u32)))) && (((cesta_client_idx) < ((((3 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_cesta_channel_switch\0".as_ptr()) as *const u8), (625 as i32), ((b"Invalid client index for camera cesta idx: %d max: %d\0".as_ptr()) as *const u8), cesta_client_idx, (3 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((33554432 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (25 as i32), (4 as i32), ((b"cam_soc_util_cesta_channel_switch\0".as_ptr()) as *const u8), (630 as i32), ((b"CESTA Channel switch : hw client idx %d identifier=%s\0".as_ptr()) as *const u8), cesta_client_idx, identifier);
 };
}
 };
    rc = cam_wrapper_crm_write_pwr_states(cam_cesta_crm_dev, cesta_client_idx, identifier);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_cesta_channel_switch\0".as_ptr()) as *const u8), (637 as i32), ((b"Failed to trigger cesta channel switch cesta_client_idx: %u rc: %d\0".as_ptr()) as *const u8), cesta_client_idx, rc);
 };
        return rc;
    }
    return rc;
}

// source line 661
unsafe extern "C" fn cam_soc_util_set_cesta_clk_rate(mut soc_info: *mut cam_hw_soc_info, mut cesta_client_idx: u32, mut high_val: u64, mut low_val: u64, mut applied_high_val: *mut u64, mut applied_low_val: *mut u64) -> i32 {
    let mut src_clk_idx: i32 = 0 as i32;
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut rc: i32 = 0 as i32;
    let mut is_crmb_sup: bool = false;
    '__lbl_end: {
        clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        rc = (0 as i32);
        is_crmb_sup = ((0 as i32)) != 0;
        if (((((!(!(soc_info).is_null()))) || ((((*(soc_info)).src_clk_idx) < ((0 as i32)))))) || ((((*(soc_info)).src_clk_idx) >= ((32 as i32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_cesta_clk_rate\0".as_ptr()) as *const u8), (673 as i32), ((b"Invalid src_clk_idx: %d\0".as_ptr()) as *const u8), (if !(soc_info).is_null() { (*(soc_info)).src_clk_idx } else { ((1 as i32)).wrapping_neg() }));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((((cesta_client_idx) >= ((0 as u32)))) && (((cesta_client_idx) < ((((3 as i32)) as u32))))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_cesta_clk_rate\0".as_ptr()) as *const u8), (679 as i32), ((b"Invalid client index for camera cesta idx: %d max: %d\0".as_ptr()) as *const u8), cesta_client_idx, (3 as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        src_clk_idx = (*(soc_info)).src_clk_idx;
        clk = (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((src_clk_idx) as isize));
        is_crmb_sup = cam_is_crmb_supported(soc_info);
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_cesta_clk_rate\0".as_ptr()) as *const u8), (689 as i32), ((b"%s Requested clk [hi lo]:[%llu %llu] cesta_client_idx:%d is_crmb_sup:%d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)), high_val, low_val, cesta_client_idx, ((is_crmb_sup) as i32));
 };
}
 };
        if (((!((skip_mmrm_set_rate) != 0))) && (!((*(soc_info)).mmrm_handle).is_null())) {
            if (!(is_crmb_sup)) {
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_cesta_clk_rate\0".as_ptr()) as *const u8), (695 as i32), ((b"cesta mmrm hw client: set %s, high-rate %lld low-rate %lld\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)), high_val, low_val);
 };
}
 };
                rc = cam_soc_util_set_hw_client_rate_through_mmrm((*(soc_info)).mmrm_handle, ((low_val) as i64), ((high_val) as i64), (((1 as i32)) as u32), ((cesta_client_idx) as i32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_cesta_clk_rate\0".as_ptr()) as *const u8), (707 as i32), ((b"set_hw_client_rate through mmrm failed on %s clk_id %d low_val %llu high_val %llu client idx=%d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)), (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((src_clk_idx) as isize)), low_val, high_val, cesta_client_idx);
 };
                    return rc;
                }
                break '__lbl_end;
            }
        }
        if is_crmb_sup {
            rc = cam_wrapper_qcom_clk_crmb_set_rate(clk, (0 as u32), cesta_client_idx, (0 as u32), (((1 as i32)) as u32), high_val, (0 as u64), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_cesta_clk_rate\0".as_ptr()) as *const u8), (724 as i32), ((b"Failed in setting cesta crm_B high clk rate, client idx: %u pwr state: %u clk_val: %llu rc: %d\0".as_ptr()) as *const u8), cesta_client_idx, (1 as i32), high_val, rc);
 };
                return rc;
            }
            rc = cam_wrapper_qcom_clk_crmb_set_rate(clk, (0 as u32), cesta_client_idx, (0 as u32), (0 as u32), low_val, (0 as u64), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_cesta_clk_rate\0".as_ptr()) as *const u8), (734 as i32), ((b"Failed in setting cesta crm_B low clk rate, client idx: %u pwr state: %u clk_val: %llu rc: %d\0".as_ptr()) as *const u8), cesta_client_idx, (0 as i32), low_val, rc);
 };
                return rc;
            }
        } else {
            rc = cam_wrapper_qcom_clk_crm_set_rate(clk, (0 as u32), cesta_client_idx, (((1 as i32)) as u32), high_val, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_cesta_clk_rate\0".as_ptr()) as *const u8), (746 as i32), ((b"Failed in setting cesta high clk rate, client idx: %u pwr state: %u clk_val: %llu rc: %d\0".as_ptr()) as *const u8), cesta_client_idx, (1 as i32), high_val, rc);
 };
                return rc;
            }
            rc = cam_wrapper_qcom_clk_crm_set_rate(clk, (0 as u32), cesta_client_idx, (0 as u32), low_val, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_cesta_clk_rate\0".as_ptr()) as *const u8), (756 as i32), ((b"Failed in setting cesta low clk rate, client idx: %u pwr state: %u clk_val: %llu rc: %d\0".as_ptr()) as *const u8), cesta_client_idx, (0 as i32), low_val, rc);
 };
                return rc;
            }
        }
    } // label: end
    if !(applied_high_val).is_null() {
        (*(applied_high_val)) = high_val;
    }
    if !(applied_low_val).is_null() {
        (*(applied_low_val)) = low_val;
    }
    return rc;
    0 as i32
}

// source line 772
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_set_hw_client_rate_through_mmrm(mut mmrm_handle: *mut core::ffi::c_void, mut low_val: i64, mut high_val: i64, mut num_hw_blocks: u32, mut cesta_client_idx: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut client_data: mmrm_client_data = core::mem::zeroed::<mmrm_client_data>();
    (client_data).num_hw_blocks = num_hw_blocks;
    (client_data).crm_drv_idx = ((cesta_client_idx) as u32);
    (client_data).drv_type = (((1 as i32)) as u32);
    (client_data).pwr_st = (((1 as i32)) as u32);
    (client_data).flags = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_hw_client_rate_through_mmrm\0".as_ptr()) as *const u8), (787 as i32), ((b"hw client mmrm=%pK, high_val %ld, low_val %ld, num_blocks=%d, pwr_state: %u, client_idx: %d\0".as_ptr()) as *const u8), mmrm_handle, high_val, low_val, num_hw_blocks, (1 as i32), cesta_client_idx);
 };
}
 };
    rc = mmrm_client_set_value(((mmrm_handle) as *mut mmrm_client), (((&raw mut (client_data))) as *mut mmrm_client_data), ((high_val) as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_hw_client_rate_through_mmrm\0".as_ptr()) as *const u8), (793 as i32), ((b"Set high rate failed rate %ld rc %d\0".as_ptr()) as *const u8), high_val, rc);
 };
        return rc;
    }
    (client_data).pwr_st = (0 as u32);
    rc = mmrm_client_set_value(((mmrm_handle) as *mut mmrm_client), (((&raw mut (client_data))) as *mut mmrm_client_data), ((low_val) as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_hw_client_rate_through_mmrm\0".as_ptr()) as *const u8), (803 as i32), ((b"Set low rate failed rate %ld rc %d\0".as_ptr()) as *const u8), low_val, rc);
 };
    }
    return rc;
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_is_mmrm_supported_on_current_chip() -> bool {
    let mut is_supported: bool = mmrm_client_check_scaling_supported((0 as u32), (((1 as i32)) as u32));
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_is_mmrm_supported_on_current_chip\0".as_ptr()) as *const u8), (837 as i32), ((b"is mmrm supported: %s\0".as_ptr()) as *const u8), (if (((is_supported) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    return is_supported;
}

// source line 842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_mmrm_notifier_callback(mut notifier_data: *mut mmrm_client_notifier_data) -> i32 {
    if (!(!(notifier_data).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_mmrm_notifier_callback\0".as_ptr()) as *const u8), (846 as i32), ((b"Invalid notifier data\0".as_ptr()) as *const u8));
 };
        return ((53 as i32)).wrapping_neg();
    }
    if (((*(notifier_data)).cb_type) == ((((1 as i32)) as u32))) {
        let mut soc_info: *mut cam_hw_soc_info = (((*(notifier_data)).pvt_data) as *mut cam_hw_soc_info);
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_mmrm_notifier_callback\0".as_ptr()) as *const u8), (858 as i32), ((b"Dev %s Clk %s value change from %ld to %ld\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (if (((*(soc_info)).src_clk_idx) == (((1 as i32)).wrapping_neg())) { ((b"No src clk\0".as_ptr()) as *const u8) } else { (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)) }), (((*(notifier_data)).cb_data).val_chng).old_val, (((*(notifier_data)).cb_data).val_chng).new_val);
 };
    }
    return (0 as i32);
}

// source line 864
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_register_mmrm_client(mut clk_id: u32, mut clk: *mut clk, mut is_nrt_dev: bool, mut soc_info: *mut cam_hw_soc_info, mut clk_name: *const u8, mut mmrm_handle: *mut *mut core::ffi::c_void) -> i32 {
    let mut mmrm_client: *mut mmrm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    let mut desc: mmrm_client_desc = core::mem::zeroed::<mmrm_client_desc>();
    if (!(!(mmrm_handle).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_register_mmrm_client\0".as_ptr()) as *const u8), (873 as i32), ((b"Invalid mmrm input\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(mmrm_handle)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_register_mmrm_client\0".as_ptr()) as *const u8), (880 as i32), ((b"Bypass register mmrm client\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    if (!(cam_is_mmrm_supported_on_current_chip())) {
        return (0 as i32);
    }
    (desc).client_type = (0 as u32);
    (((desc).client_info).desc).client_domain = (((1 as i32)) as u32);
    (((desc).client_info).desc).client_id = clk_id;
    (((desc).client_info).desc).clk = clk;
    if (*(soc_info)).is_clk_drv_en {
        (((desc).client_info).desc).hw_drv_instances = (((3 as i32)) as u32);
        (((desc).client_info).desc).num_pwr_states = (((2 as i32)) as u32);
    } else {
        (((desc).client_info).desc).hw_drv_instances = (0 as u32);
        (((desc).client_info).desc).num_pwr_states = (0 as u32);
    }
    snprintf((((((&raw mut (((desc).client_info).desc).name)) as *const u8)) as *mut u8), (128u64), ((b"%s_%s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_name);
    (desc).priority = (((if (((is_nrt_dev) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
    (desc).pvt_data = ((soc_info) as *mut core::ffi::c_void);
    (desc).notifier_callback_fn = Some(cam_mmrm_notifier_callback);
    mmrm_client = mmrm_client_register((((&raw mut (desc))) as *mut mmrm_client_desc));
    if (!(!(mmrm_client).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_register_mmrm_client\0".as_ptr()) as *const u8), (914 as i32), ((b"MMRM Register failed Dev %s clk %s id %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_name, clk_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_register_mmrm_client\0".as_ptr()) as *const u8), (920 as i32), ((b"MMRM Register success Dev %s is_nrt_dev %d clk %s id %d handle=%pK\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, ((is_nrt_dev) as i32), clk_name, clk_id, mmrm_client);
 };
}
 };
    (*(mmrm_handle)) = ((mmrm_client) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_unregister_mmrm_client(mut mmrm_handle: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_unregister_mmrm_client\0".as_ptr()) as *const u8), (932 as i32), ((b"MMRM UnRegister handle=%pK\0".as_ptr()) as *const u8), mmrm_handle);
 };
}
 };
    if !(mmrm_handle).is_null() {
        rc = mmrm_client_deregister(((mmrm_handle) as *mut mmrm_client));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_unregister_mmrm_client\0".as_ptr()) as *const u8), (939 as i32), ((b"Failed in deregister handle=%pK, rc %d\0".as_ptr()) as *const u8), mmrm_handle, rc);
 };
        }
    }
    return rc;
}

// source line 945
unsafe extern "C" fn cam_soc_util_set_sw_client_rate_through_mmrm(mut mmrm_handle: *mut core::ffi::c_void, mut is_nrt_dev: bool, mut min_rate: i64, mut req_rate: i64, mut num_hw_blocks: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut client_data: mmrm_client_data = core::mem::zeroed::<mmrm_client_data>();
    let mut val: mmrm_client_res_value = core::mem::zeroed::<mmrm_client_res_value>();
    (client_data).num_hw_blocks = num_hw_blocks;
    (client_data).flags = (0 as u32);
    (client_data).drv_type = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_sw_client_rate_through_mmrm\0".as_ptr()) as *const u8), (962 as i32), ((b"sw client mmrm=%pK, nrt=%d, min_rate=%ld req_rate %ld, num_blocks=%d\0".as_ptr()) as *const u8), mmrm_handle, ((is_nrt_dev) as i32), min_rate, req_rate, num_hw_blocks);
 };
}
 };
    if is_nrt_dev {
        (val).min = ((min_rate) as u64);
        (val).cur = ((req_rate) as u64);
        rc = mmrm_client_set_value_in_range(((mmrm_handle) as *mut mmrm_client), (((&raw mut (client_data))) as *mut mmrm_client_data), (((&raw mut (val))) as *mut mmrm_client_res_value));
    } else {
        rc = mmrm_client_set_value(((mmrm_handle) as *mut mmrm_client), (((&raw mut (client_data))) as *mut mmrm_client_data), ((req_rate) as u64));
    }
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_sw_client_rate_through_mmrm\0".as_ptr()) as *const u8), (978 as i32), ((b"Set rate failed rate %ld rc %d\0".as_ptr()) as *const u8), req_rate, rc);
 };
    }
    return rc;
}

// source line 1012
unsafe extern "C" fn cam_soc_util_clk_wrapper_register_entry(mut clk_id: u32, mut clk: *mut clk, mut is_src_clk: bool, mut soc_info: *mut cam_hw_soc_info, mut min_clk_rate: i64, mut clk_name: *const u8) -> i32 {
    let mut wrapper_clk: *mut cam_clk_wrapper_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_clk_wrapper_clk);
    let mut wrapper_client: *mut cam_clk_wrapper_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_clk_wrapper_client);
    let mut clock_found: bool = false;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        clock_found = ((0 as i32)) != 0;
        rc = (0 as i32);
        mutex_lock((((&raw mut (wrapper_lock))) as *mut mutex));
        {
            wrapper_clk = { {
}
((((((((*((((&raw mut (wrapper_clk_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_clk) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_clk_wrapper_clk = { {
}
(((((((((*(wrapper_clk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_clk) }; wrapper_clk = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(wrapper_clk)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (wrapper_clk_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1026 as i32), ((b"Clk list id %d num clients %d\0".as_ptr()) as *const u8), (*(wrapper_clk)).clk_id, (*(wrapper_clk)).num_clients);
 };
}
 };
                if (((*(wrapper_clk)).clk_id) == (clk_id)) {
                    clock_found = ((1 as i32)) != 0;
                    {
                        wrapper_client = { {
}
((((((((*((((&raw mut (*(wrapper_clk)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_client) };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cam_clk_wrapper_client = { {
}
(((((((((*(wrapper_client)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_client) }; wrapper_client = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(wrapper_client)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(wrapper_clk)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1035 as i32), ((b"Clk id %d entry client %s\0".as_ptr()) as *const u8), (*(wrapper_clk)).clk_id, (*((*(wrapper_client)).soc_info)).dev_name);
 };
}
 };
                            if (((*(wrapper_client)).soc_info) == (soc_info)) {
                                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1039 as i32), ((b"Register with same soc info, clk id %d, client %s\0".as_ptr()) as *const u8), clk_id, (*(soc_info)).dev_name);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                        }
                    }
                    break '__kf_loop_1;
                }
            }
        }
        if (!(clock_found)) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1049 as i32), ((b"Adding new entry for clk id %d\0".as_ptr()) as *const u8), clk_id);
 };
}
 };
            wrapper_clk = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((216u64), (3264 as u32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1051 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((216u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((216u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_clk_wrapper_clk);
            if (!(!(wrapper_clk).is_null())) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1055 as i32), ((b"Failed in allocating new clk entry %d\0".as_ptr()) as *const u8), clk_id);
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            sized_strscpy((((&raw mut (*(wrapper_clk)).name)) as *mut u8), clk_name, (((128 as i32)) as u64));
            (*(wrapper_clk)).clk_id = clk_id;
            INIT_LIST_HEAD((((&raw mut (*(wrapper_clk)).list)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut (*(wrapper_clk)).client_list)) as *mut list_head));
            list_add_tail((((&raw mut (*(wrapper_clk)).list)) as *mut list_head), (((&raw mut (wrapper_clk_list))) as *mut list_head));
        }
        wrapper_client = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((40u64), (3264 as u32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1067 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((40u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_clk_wrapper_client);
        if (!(!(wrapper_client).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1070 as i32), ((b"Failed in allocating new client entry %d\0".as_ptr()) as *const u8), clk_id);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(wrapper_client)).soc_info = soc_info;
        (*(wrapper_client)).clk = clk;
        if (((((is_src_clk) as i32)) != 0) && ((!(!((*(wrapper_clk)).mmrm_handle).is_null())))) {
            (*(wrapper_clk)).is_nrt_dev = (*(soc_info)).is_nrt_dev;
            (*(wrapper_clk)).min_clk_rate = min_clk_rate;
            (*(wrapper_clk)).soc_info = soc_info;
            rc = cam_soc_util_register_mmrm_client(clk_id, clk, (*(wrapper_clk)).is_nrt_dev, soc_info, clk_name, (((&raw mut (*(wrapper_clk)).mmrm_handle)) as *mut *mut core::ffi::c_void));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1089 as i32), ((b"Failed in register mmrm client Dev %s clk id %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_id);
 };
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((wrapper_client) as *const core::ffi::c_void)); } } else { { kvfree(((wrapper_client) as *const core::ffi::c_void)); } });
                break '__lbl_end;
            }
        }
        INIT_LIST_HEAD((((&raw mut (*(wrapper_client)).list)) as *mut list_head));
        list_add_tail((((&raw mut (*(wrapper_client)).list)) as *mut list_head), (((&raw mut (*(wrapper_clk)).client_list)) as *mut list_head));
        { let __lp = ((&raw mut (*(wrapper_clk)).num_clients)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_register_entry\0".as_ptr()) as *const u8), (1101 as i32), ((b"Adding new client %s for clk[%s] id %d, num clients %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_name, clk_id, (*(wrapper_clk)).num_clients);
 };
}
 };
    } // label: end
    mutex_unlock((((&raw mut (wrapper_lock))) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1108
unsafe extern "C" fn cam_soc_util_clk_wrapper_unregister_entry(mut clk_id: u32, mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut wrapper_clk: *mut cam_clk_wrapper_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_clk_wrapper_clk);
    let mut wrapper_client: *mut cam_clk_wrapper_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_clk_wrapper_client);
    let mut clock_found: bool = false;
    let mut client_found: bool = false;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        clock_found = ((0 as i32)) != 0;
        client_found = ((0 as i32)) != 0;
        rc = (0 as i32);
        mutex_lock((((&raw mut (wrapper_lock))) as *mut mutex));
        {
            wrapper_clk = { {
}
((((((((*((((&raw mut (wrapper_clk_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_clk) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_clk_wrapper_clk = { {
}
(((((((((*(wrapper_clk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_clk) }; wrapper_clk = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(wrapper_clk)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (wrapper_clk_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_unregister_entry\0".as_ptr()) as *const u8), (1121 as i32), ((b"Clk list id %d num clients %d\0".as_ptr()) as *const u8), (*(wrapper_clk)).clk_id, (*(wrapper_clk)).num_clients);
 };
}
 };
                if (((*(wrapper_clk)).clk_id) == (clk_id)) {
                    clock_found = ((1 as i32)) != 0;
                    {
                        wrapper_client = { {
}
((((((((*((((&raw mut (*(wrapper_clk)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_client) };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cam_clk_wrapper_client = { {
}
(((((((((*(wrapper_client)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_client) }; wrapper_client = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(wrapper_client)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(wrapper_clk)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_unregister_entry\0".as_ptr()) as *const u8), (1129 as i32), ((b"Clk id %d entry client %s\0".as_ptr()) as *const u8), (*(wrapper_clk)).clk_id, (*((*(wrapper_client)).soc_info)).dev_name);
 };
}
 };
                            if (((*(wrapper_client)).soc_info) == (soc_info)) {
                                client_found = ((1 as i32)) != 0;
                                break '__kf_loop_2;
                            }
                        }
                    }
                    break '__kf_loop_1;
                }
            }
        }
        if (!(clock_found)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_unregister_entry\0".as_ptr()) as *const u8), (1140 as i32), ((b"Shared clk id %d entry not found\0".as_ptr()) as *const u8), clk_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (!(client_found)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_unregister_entry\0".as_ptr()) as *const u8), (1148 as i32), ((b"Client %pK for Shared clk id %d entry not found\0".as_ptr()) as *const u8), soc_info, clk_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { let __lp = ((&raw mut (*(wrapper_clk)).num_clients)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if ((!((*(wrapper_clk)).mmrm_handle).is_null()) && ((((*(wrapper_clk)).soc_info) == (soc_info)))) {
            cam_soc_util_unregister_mmrm_client((*(wrapper_clk)).mmrm_handle);
            (*(wrapper_clk)).mmrm_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            (*(wrapper_clk)).soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        }
        list_del_init((((&raw mut (*(wrapper_client)).list)) as *mut list_head));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((wrapper_client) as *const core::ffi::c_void)); } } else { { kvfree(((wrapper_client) as *const core::ffi::c_void)); } });
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_unregister_entry\0".as_ptr()) as *const u8), (1164 as i32), ((b"Unregister client %s for clk id %d, num clients %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_id, (*(wrapper_clk)).num_clients);
 };
}
 };
        if (!(((*(wrapper_clk)).num_clients) != 0)) {
            list_del_init((((&raw mut (*(wrapper_clk)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((wrapper_clk) as *const core::ffi::c_void)); } } else { { kvfree(((wrapper_clk) as *const core::ffi::c_void)); } });
        }
    } // label: end
    mutex_unlock((((&raw mut (wrapper_lock))) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1175
unsafe extern "C" fn cam_soc_util_clk_wrapper_set_clk_rate(mut clk_id: u32, mut soc_info: *mut cam_hw_soc_info, mut clk: *mut clk, mut clk_rate: i64) -> i32 {
    let mut wrapper_clk: *mut cam_clk_wrapper_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_clk_wrapper_clk);
    let mut wrapper_client: *mut cam_clk_wrapper_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_clk_wrapper_client);
    let mut clk_found: bool = false;
    let mut client_found: bool = false;
    let mut rc: i32 = 0 as i32;
    let mut final_clk_rate: i64 = 0 as i64;
    let mut active_clients: u32 = 0 as u32;
    let mut set_rate_finish: bool = false;
    '__lbl_end: {
        clk_found = ((0 as i32)) != 0;
        client_found = ((0 as i32)) != 0;
        rc = (0 as i32);
        final_clk_rate = (0 as i64);
        active_clients = (0 as u32);
        if (((!(!(soc_info).is_null()))) || ((!(!(clk).is_null())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_set_clk_rate\0".as_ptr()) as *const u8), (1189 as i32), ((b"Invalid param soc_info %pK clk %pK\0".as_ptr()) as *const u8), soc_info, clk);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (wrapper_lock))) as *mut mutex));
        {
            wrapper_clk = { {
}
((((((((*((((&raw mut (wrapper_clk_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_clk) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_clk_wrapper_clk = { {
}
(((((((((*(wrapper_clk)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_clk) }; wrapper_clk = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(wrapper_clk)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (wrapper_clk_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_set_clk_rate\0".as_ptr()) as *const u8), (1197 as i32), ((b"Clk list id %d num clients %d\0".as_ptr()) as *const u8), (*(wrapper_clk)).clk_id, (*(wrapper_clk)).num_clients);
 };
}
 };
                if (((*(wrapper_clk)).clk_id) == (clk_id)) {
                    clk_found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        if (!(clk_found)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_set_clk_rate\0".as_ptr()) as *const u8), (1206 as i32), ((b"Clk entry not found id %d client %s\0".as_ptr()) as *const u8), clk_id, (*(soc_info)).dev_name);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            wrapper_client = { {
}
((((((((*((((&raw mut (*(wrapper_clk)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_client) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cam_clk_wrapper_client = { {
}
(((((((((*(wrapper_client)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_clk_wrapper_client) }; wrapper_client = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(wrapper_client)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(wrapper_clk)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_set_clk_rate\0".as_ptr()) as *const u8), (1214 as i32), ((b"Clk id %d client %s, clk rate %lld\0".as_ptr()) as *const u8), (*(wrapper_clk)).clk_id, (*((*(wrapper_client)).soc_info)).dev_name, (*(wrapper_client)).curr_clk_rate);
 };
}
 };
                if (((*(wrapper_client)).soc_info) == (soc_info)) {
                    client_found = ((1 as i32)) != 0;
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_set_clk_rate\0".as_ptr()) as *const u8), (1220 as i32), ((b"Clk enable clk id %d, client %s curr %ld new %ld\0".as_ptr()) as *const u8), clk_id, (*((*(wrapper_client)).soc_info)).dev_name, (*(wrapper_client)).curr_clk_rate, clk_rate);
 };
}
 };
                    (*(wrapper_client)).curr_clk_rate = clk_rate;
                }
                if (((*(wrapper_client)).curr_clk_rate) > ((0 as i64))) {
                    { let __old = active_clients; let __nv = (__old).wrapping_add(1); active_clients = __nv; __old };
                }
                if ((final_clk_rate) < ((*(wrapper_client)).curr_clk_rate)) {
                    final_clk_rate = (*(wrapper_client)).curr_clk_rate;
                }
            }
        }
        if (!(client_found)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_set_clk_rate\0".as_ptr()) as *const u8), (1235 as i32), ((b"Wrapper clk enable without client entry clk id %d client %s\0".as_ptr()) as *const u8), clk_id, (*(soc_info)).dev_name);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_wrapper_set_clk_rate\0".as_ptr()) as *const u8), (1243 as i32), ((b"Clk id %d, client %s, clients rate %ld, curr %ld final %ld\0".as_ptr()) as *const u8), (*(wrapper_clk)).clk_id, (*(soc_info)).dev_name, clk_rate, (*(wrapper_clk)).curr_clk_rate, final_clk_rate);
 };
}
 };
        if ((((final_clk_rate) != ((*(wrapper_clk)).curr_clk_rate))) || (((active_clients) != ((*(wrapper_clk)).active_clients)))) {
            set_rate_finish = ((0 as i32)) != 0;
            if (((!((skip_mmrm_set_rate) != 0))) && (!((*(wrapper_clk)).mmrm_handle).is_null())) {
                rc = cam_soc_util_set_sw_client_rate_through_mmrm((*(wrapper_clk)).mmrm_handle, (*(wrapper_clk)).is_nrt_dev, (*(wrapper_clk)).min_clk_rate, final_clk_rate, active_clients);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_set_clk_rate\0".as_ptr()) as *const u8), (1258 as i32), ((b"set_sw_client_rate through mmrm failed clk_id %d, rate=%ld\0".as_ptr()) as *const u8), (*(wrapper_clk)).clk_id, final_clk_rate);
 };
                    break '__lbl_end;
                }
                set_rate_finish = ((1 as i32)) != 0;
            }
            if (((((!(set_rate_finish))) && ((final_clk_rate) != 0))) && (((final_clk_rate) != ((*(wrapper_clk)).curr_clk_rate)))) {
                rc = cam_wrapper_clk_set_rate(clk, ((final_clk_rate) as u64), (((((&raw mut (*(wrapper_clk)).name)) as *mut u8)) as *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_wrapper_set_clk_rate\0".as_ptr()) as *const u8), (1270 as i32), ((b"set_rate failed on clk %d\0".as_ptr()) as *const u8), (*(wrapper_clk)).clk_id);
 };
                    break '__lbl_end;
                }
            }
            (*(wrapper_clk)).curr_clk_rate = final_clk_rate;
            (*(wrapper_clk)).active_clients = active_clients;
        }
    } // label: end
    mutex_unlock((((&raw mut (wrapper_lock))) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_clk_level(mut soc_info: *mut cam_hw_soc_info, mut clk_rate: i64, mut clk_idx: i32, mut clk_lvl: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut clk_rate_round: i64 = 0 as i64;
    if cam_vmrm_proxy_clk_rgl_voting_enable() {
        (*(clk_lvl)) = (1 as i32);
        return (0 as i32);
    }
    if (((((!(!(soc_info).is_null()))) || (((clk_idx) < ((0 as i32)))))) || (((clk_idx) >= ((32 as i32))))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_clk_level\0".as_ptr()) as *const u8), (1296 as i32), ((b"Invalid src_clk_idx: %d\0".as_ptr()) as *const u8), clk_idx);
 };
        (*(clk_lvl)) = ((1 as i32)).wrapping_neg();
        return ((22 as i32)).wrapping_neg();
    }
    clk_rate_round = cam_wrapper_clk_round_rate((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((clk_idx) as isize)), ((clk_rate) as u64), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((clk_idx) as isize)));
    if ((clk_rate_round) < ((0 as i64))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_clk_level\0".as_ptr()) as *const u8), (1305 as i32), ((b"round failed rc = %ld\0".as_ptr()) as *const u8), clk_rate_round);
 };
        (*(clk_lvl)) = ((1 as i32)).wrapping_neg();
        return ((22 as i32)).wrapping_neg();
    }
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_get_clk_level\0".as_ptr()) as *const u8), (1311 as i32), ((b"Bypass get clk level\0".as_ptr()) as *const u8));
 };
        (*(clk_lvl)) = (6 as i32);
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset((i) as isize))) as i32)) != 0) && ((((((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset((clk_idx) as isize))) as i64)) >= (clk_rate_round)))) {
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_clk_level\0".as_ptr()) as *const u8), (1323 as i32), ((b"soc = %d round rate = %ld actual = %lld\0".as_ptr()) as *const u8), (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((i) as isize))) as *mut i32)).wrapping_offset((clk_idx) as isize)), clk_rate_round, clk_rate);
 };
}
 };
                (*(clk_lvl)) = i;
                return (0 as i32);
            }
        }
    }
    { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_get_clk_level\0".as_ptr()) as *const u8), (1329 as i32), ((b"Invalid clock rate %ld\0".as_ptr()) as *const u8), clk_rate_round);
 };
    (*(clk_lvl)) = ((1 as i32)).wrapping_neg();
    return ((22 as i32)).wrapping_neg();
}

// source line 1334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_string_from_level(mut level: u32) -> *const u8 {
    match ((level) as i128) {
        0 => '__kf_sw_1: {
            return ((b"\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"MINSVS[1]\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"LOWSVSD1[2]\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"LOWSVS[3]\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"SVS[4]\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"SVSL1[5]\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"NOM[6]\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"NOML1[7]\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"TURBO[8]\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1370
unsafe extern "C" fn cam_soc_util_get_supported_clk_levels(mut soc_info: *mut cam_hw_soc_info) -> *const u8 {
    let mut i: i32 = (0 as i32);
    scnprintf((((&raw mut (supported_clk_info))) as *mut u8), (256u64), ((b"Supported levels: \0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset((i) as isize))) as i32)) == ((1 as i32))) {
                strlcat((((&raw mut (supported_clk_info))) as *mut u8), cam_soc_util_get_string_from_level(((i) as u32)), (256u64));
                strlcat((((&raw mut (supported_clk_info))) as *mut u8), ((b" \0".as_ptr()) as *const u8), (256u64));
            }
        }
    }
    strlcat((((&raw mut (supported_clk_info))) as *mut u8), ((b"\n\0".as_ptr()) as *const u8), (256u64));
    return (((((&raw mut (supported_clk_info))) as *mut u8)) as *const u8);
}

// source line 1391
unsafe extern "C" fn cam_soc_util_clk_lvl_options_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return (0 as i32);
}

// source line 1398
unsafe extern "C" fn cam_soc_util_clk_lvl_options_read(mut file: *mut file, mut clk_info: *mut u8, mut size_t: u64, mut loff_t: *mut i64) -> i64 {
    let mut soc_info: *mut cam_hw_soc_info = (((*(file)).private_data) as *mut cam_hw_soc_info);
    let mut display_string: *const u8 = cam_soc_util_get_supported_clk_levels(soc_info);
    return simple_read_from_buffer(((clk_info) as *mut core::ffi::c_void), size_t, loff_t, ((display_string) as *const core::ffi::c_void), strlen(display_string));
}

// source line 1415
unsafe extern "C" fn cam_soc_util_set_clk_lvl_override(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = ((data) as *mut cam_hw_soc_info);
    if ((((val) <= ((0 as u64)))) || (((val) >= ((((9 as i32)) as u64))))) {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_set_clk_lvl_override\0".as_ptr()) as *const u8), (1420 as i32), ((b"Invalid clk lvl override %d\0".as_ptr()) as *const u8), val);
 };
        return (0 as i32);
    }
    if (*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset((val) as isize)) {
        (*(soc_info)).clk_level_override_high = ((val) as u32);
    } else {
        (*(soc_info)).clk_level_override_high = (0 as u32);
    }
    return (0 as i32);
}

// source line 1432
unsafe extern "C" fn cam_soc_util_get_clk_lvl_override(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = ((data) as *mut cam_hw_soc_info);
    (*(val)) = (((*(soc_info)).clk_level_override_high) as u64);
    return (0 as i32);
}

// source line 1441
unsafe extern "C" fn cam_soc_util_set_clk_lvl_override_low(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = ((data) as *mut cam_hw_soc_info);
    if ((((val) <= ((0 as u64)))) || (((val) >= ((((9 as i32)) as u64))))) {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_set_clk_lvl_override_low\0".as_ptr()) as *const u8), (1446 as i32), ((b"Invalid clk lvl override %d\0".as_ptr()) as *const u8), val);
 };
        return (0 as i32);
    }
    if (*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset((val) as isize)) {
        (*(soc_info)).clk_level_override_low = ((val) as u32);
    } else {
        (*(soc_info)).clk_level_override_low = (0 as u32);
    }
    return (0 as i32);
}

// source line 1458
unsafe extern "C" fn cam_soc_util_get_clk_lvl_override_low(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = ((data) as *mut cam_hw_soc_info);
    (*(val)) = (((*(soc_info)).clk_level_override_low) as u64);
    return (0 as i32);
}

// source line 20
unsafe extern "C" fn cam_soc_util_clk_lvl_control_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_soc_util_get_clk_lvl_override), Some(cam_soc_util_set_clk_lvl_override), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 22
unsafe extern "C" fn cam_soc_util_clk_lvl_control_low_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%08llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_soc_util_get_clk_lvl_override_low), Some(cam_soc_util_set_clk_lvl_override_low), ((b"%08llu\0".as_ptr()) as *const u8));
}

// source line 1483
unsafe extern "C" fn cam_soc_util_create_clk_lvl_debugfs(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut clkdirptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_end: {
        rc = (0 as i32);
        clkdirptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if (!(cam_debugfs_available())) {
            return (0 as i32);
        }
        if !((*(soc_info)).dentry).is_null() {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_create_clk_lvl_debugfs\0".as_ptr()) as *const u8), (1493 as i32), ((b"Debugfs entry for %s already exists\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
}
 };
            break '__lbl_end;
        }
        rc = cam_debugfs_lookup_subdir(((b"clk\0".as_ptr()) as *const u8), (((&raw mut (clkdirptr))) as *mut *mut dentry));
        if (rc) != 0 {
            rc = cam_debugfs_create_subdir(((b"clk\0".as_ptr()) as *const u8), (((&raw mut (clkdirptr))) as *mut *mut dentry));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_create_clk_lvl_debugfs\0".as_ptr()) as *const u8), (1501 as i32), ((b"DebugFS could not create clk directory!\0".as_ptr()) as *const u8));
 };
                rc = ((2 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        (*(soc_info)).dentry = debugfs_create_dir((*(soc_info)).dev_name, clkdirptr);
        if IS_ERR_OR_NULL((((*(soc_info)).dentry) as *const core::ffi::c_void)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_create_clk_lvl_debugfs\0".as_ptr()) as *const u8), (1510 as i32), ((b"DebugFS could not create directory for dev:%s!\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        debugfs_create_file_full(((b"clk_lvl_options\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(soc_info)).dentry, ((soc_info) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_soc_util_clk_lvl_options))) as *const file_operations));
        debugfs_create_file_full(((b"clk_lvl_control\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(soc_info)).dentry, ((soc_info) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_soc_util_clk_lvl_control))) as *const file_operations));
        debugfs_create_file_full(((b"clk_lvl_control_low\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(soc_info)).dentry, ((soc_info) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_soc_util_clk_lvl_control_low))) as *const file_operations));
    } // label: end
    return rc;
    0 as i32
}

// source line 1525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_level_from_string(mut string: *const u8, mut level: *mut u32) -> i32 {
    if (!(!(level).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((strcmp(string, ((b"suspend\0".as_ptr()) as *const u8))) != 0)) {
        (*(level)) = (0 as u32);
    } else {
        if (!((strcmp(string, ((b"minsvs\0".as_ptr()) as *const u8))) != 0)) {
            (*(level)) = (((1 as i32)) as u32);
        } else {
            if (!((strcmp(string, ((b"lowsvsd1\0".as_ptr()) as *const u8))) != 0)) {
                (*(level)) = (((2 as i32)) as u32);
            } else {
                if (!((strcmp(string, ((b"lowsvs\0".as_ptr()) as *const u8))) != 0)) {
                    (*(level)) = (((3 as i32)) as u32);
                } else {
                    if (!((strcmp(string, ((b"svs\0".as_ptr()) as *const u8))) != 0)) {
                        (*(level)) = (((4 as i32)) as u32);
                    } else {
                        if (!((strcmp(string, ((b"svs_l1\0".as_ptr()) as *const u8))) != 0)) {
                            (*(level)) = (((5 as i32)) as u32);
                        } else {
                            if (!((strcmp(string, ((b"nominal\0".as_ptr()) as *const u8))) != 0)) {
                                (*(level)) = (((6 as i32)) as u32);
                            } else {
                                if (!((strcmp(string, ((b"nominal_l1\0".as_ptr()) as *const u8))) != 0)) {
                                    (*(level)) = (((7 as i32)) as u32);
                                } else {
                                    if (!((strcmp(string, ((b"turbo\0".as_ptr()) as *const u8))) != 0)) {
                                        (*(level)) = (((8 as i32)) as u32);
                                    } else {
                                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_level_from_string\0".as_ptr()) as *const u8), (1550 as i32), ((b"Invalid string %s\0".as_ptr()) as *const u8), string);
 };
                                        return ((22 as i32)).wrapping_neg();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1570
unsafe extern "C" fn cam_soc_util_get_clk_level_to_apply(mut soc_info: *mut cam_hw_soc_info, mut req_level: u32, mut apply_level: *mut u32) -> i32 {
    if ((req_level) >= ((((9 as i32)) as u32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_clk_level_to_apply\0".as_ptr()) as *const u8), (1576 as i32), ((b"Invalid clock level parameter %d\0".as_ptr()) as *const u8), req_level);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset((req_level) as isize))) as i32)) == ((1 as i32))) {
        (*(apply_level)) = req_level;
    } else {
        let mut i: i32 = 0 as i32;
        {
            i = ((((req_level).wrapping_add((((1 as i32)) as u32)))) as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((9 as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset((i) as isize))) as i32)) == ((1 as i32))) {
                    (*(apply_level)) = ((i) as u32);
                    break '__kf_loop_1;
                }
            }
        }
        if ((i) == ((9 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_clk_level_to_apply\0".as_ptr()) as *const u8), (1594 as i32), ((b"No valid clock level found to apply, req=%d\0".as_ptr()) as *const u8), req_level);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_clk_level_to_apply\0".as_ptr()) as *const u8), (1601 as i32), ((b"Req level %s, Applying %s\0".as_ptr()) as *const u8), cam_soc_util_get_string_from_level(req_level), cam_soc_util_get_string_from_level((*(apply_level))));
 };
}
 };
    return (0 as i32);
}

// source line 1606
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_valid_clk_rate(mut soc_info: *mut cam_hw_soc_info, mut req_level: u32, mut apply_rate: *mut i64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut valid_clk_lvl: u32 = 0 as u32;
    rc = cam_soc_util_get_clk_level_to_apply(soc_info, req_level, (((&raw mut (valid_clk_lvl))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_valid_clk_rate\0".as_ptr()) as *const u8), (1616 as i32), ((b"Failed to get clk level to apply rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(apply_rate)) = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((valid_clk_lvl) as isize))) as *mut i32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize))) as i64);
    return rc;
}

// source line 1625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_irq_enable(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_disable_irq: {
        rc = (0 as i32);
        if (!(!(soc_info).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_irq_enable\0".as_ptr()) as *const u8), (1630 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
                if (((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_irq_enable\0".as_ptr()) as *const u8), (1637 as i32), ((b"No IRQ line available for irq: %s dev: %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*(soc_info)).dev_name);
 };
                    rc = ((19 as i32)).wrapping_neg();
                    break '__lbl_disable_irq;
                }
                enable_irq((((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
            }
        }
        return rc;
    } // label: disable_irq
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            disable_irq((((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
        }
    }
    return rc;
    0 as i32
}

// source line 1654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_irq_disable(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_irq_disable\0".as_ptr()) as *const u8), (1659 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) < ((0 as i32))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_irq_disable\0".as_ptr()) as *const u8), (1666 as i32), ((b"No IRQ line available irq: %s dev:\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*(soc_info)).dev_name);
 };
                rc = ((19 as i32)).wrapping_neg();
                continue '__kf_loop_1;
            }
            disable_irq((((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
        }
    }
    return rc;
}

// source line 1677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_clk_round_rate(mut soc_info: *mut cam_hw_soc_info, mut clk_index: u32, mut clk_rate: u64) -> i64 {
    if (((((!(!(soc_info).is_null()))) || (((clk_index) >= ((*(soc_info)).num_clk))))) || (((clk_rate) == ((0 as u64))))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_clk_round_rate\0".as_ptr()) as *const u8), (1682 as i32), ((b"Invalid input params %pK, %d %lu\0".as_ptr()) as *const u8), soc_info, clk_index, clk_rate);
 };
        return ((clk_rate) as i64);
    }
    return cam_wrapper_clk_round_rate((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((clk_index) as isize)), clk_rate, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((clk_index) as isize)));
}

// source line 1705
unsafe extern "C" fn cam_soc_util_set_clk_rate(mut soc_info: *mut cam_hw_soc_info, mut clk: *mut clk, mut clk_name: *const u8, mut clk_rate: i64, mut shared_clk: bool, mut is_src_clk: bool, mut clk_id: u32, mut applied_clk_rate: *mut u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut clk_rate_round: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut set_rate: bool = ((0 as i32)) != 0;
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1715 as i32), ((b"Bypass set clk rate\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    if (!(!(clk_name).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1721 as i32), ((b"Invalid input clk %pK clk_name %pK\0".as_ptr()) as *const u8), clk, clk_name);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1725 as i32), ((b"set %s, rate %lld\0".as_ptr()) as *const u8), clk_name, clk_rate);
 };
}
 };
    if (!(!(clk).is_null())) {
        return (0 as i32);
    }
    if ((clk_rate) > ((0 as i64))) {
        clk_rate_round = cam_wrapper_clk_round_rate(clk, ((clk_rate) as u64), clk_name);
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1730 as i32), ((b"new_rate %ld\0".as_ptr()) as *const u8), clk_rate_round);
 };
}
 };
        if ((clk_rate_round) < ((0 as i64))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1733 as i32), ((b"round failed for clock %s rc = %ld\0".as_ptr()) as *const u8), clk_name, clk_rate_round);
 };
            return ((clk_rate_round) as i32);
        }
        set_rate = ((1 as i32)) != 0;
    } else {
        if ((clk_rate) == (((((2 as i32)).wrapping_neg()) as i64))) {
            clk_rate_round = ((cam_wrapper_clk_get_rate(clk, clk_name)) as i64);
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1739 as i32), ((b"init new_rate %ld\0".as_ptr()) as *const u8), clk_rate_round);
 };
}
 };
            if ((clk_rate_round) == ((0 as i64))) {
                clk_rate_round = cam_wrapper_clk_round_rate(clk, (0 as u64), clk_name);
                if ((clk_rate_round) <= ((0 as i64))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1744 as i32), ((b"round rate failed on %s\0".as_ptr()) as *const u8), clk_name);
 };
                    return ((clk_rate_round) as i32);
                }
            }
            set_rate = ((1 as i32)) != 0;
        }
    }
    if set_rate {
        if shared_clk {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1756 as i32), ((b"Dev %s clk %s id %d Set Shared clk %ld\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_name, clk_id, clk_rate_round);
 };
}
 };
            cam_soc_util_clk_wrapper_set_clk_rate(clk_id, soc_info, clk, clk_rate_round);
        } else {
            let mut set_rate_finish: bool = ((0 as i32)) != 0;
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1767 as i32), ((b"Dev %s clk %s clk_id %d src_idx %d src_clk_id %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_name, clk_id, (*(soc_info)).src_clk_idx, (if (((*(soc_info)).src_clk_idx) == (((1 as i32)).wrapping_neg())) { ((((1 as i32)).wrapping_neg()) as u32) } else { (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)) }));
 };
}
 };
            if (((((((is_src_clk) as i32)) != 0) && (!((*(soc_info)).mmrm_handle).is_null()))) && ((!((skip_mmrm_set_rate) != 0)))) {
                let mut idx: i32 = (*(soc_info)).src_clk_idx;
                let mut min_level: u32 = (*(soc_info)).lowest_clk_level;
                if ((idx) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1775 as i32), ((b"Invalid src clk index\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = cam_soc_util_set_sw_client_rate_through_mmrm((*(soc_info)).mmrm_handle, (*(soc_info)).is_nrt_dev, (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((min_level) as isize))) as *mut i32)).wrapping_offset((idx) as isize))) as i64), clk_rate_round, (((1 as i32)) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1788 as i32), ((b"set_sw_client_rate through mmrm failed on %s clk_id %d, rate=%ld\0".as_ptr()) as *const u8), clk_name, clk_id, clk_rate_round);
 };
                    return rc;
                }
                set_rate_finish = ((1 as i32)) != 0;
            }
            if (!(set_rate_finish)) {
                rc = cam_wrapper_clk_set_rate(clk, ((clk_rate_round) as u64), clk_name);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate\0".as_ptr()) as *const u8), (1797 as i32), ((b"set_rate failed on %s\0".as_ptr()) as *const u8), clk_name);
 };
                    return rc;
                }
            }
        }
    }
    if ((!(applied_clk_rate).is_null()) && (((clk_rate_round) >= ((0 as i64))))) {
        (*(applied_clk_rate)) = ((clk_rate_round) as u64);
    }
    return rc;
}

// source line 1810
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_set_src_clk_rate(mut soc_info: *mut cam_hw_soc_info, mut cesta_client_idx: i32, mut clk_rate_high: u64, mut clk_rate_low: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut src_clk_idx: i32 = 0 as i32;
    let mut scl_clk_idx: i32 = 0 as i32;
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut apply_level: i32 = 0 as i32;
    let mut clk_level_override_high: u32 = 0 as u32;
    let mut clk_level_override_low: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        i = (0 as i32);
        clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        clk_level_override_high = (0 as u32);
        clk_level_override_low = (0 as u32);
        if (((((!(!(soc_info).is_null()))) || ((((*(soc_info)).src_clk_idx) < ((0 as i32)))))) || ((((*(soc_info)).src_clk_idx) >= ((32 as i32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_src_clk_rate\0".as_ptr()) as *const u8), (1824 as i32), ((b"Invalid src_clk_idx: %d\0".as_ptr()) as *const u8), (if !(soc_info).is_null() { (*(soc_info)).src_clk_idx } else { ((1 as i32)).wrapping_neg() }));
 };
            return ((22 as i32)).wrapping_neg();
        }
        src_clk_idx = (*(soc_info)).src_clk_idx;
        clk_level_override_high = (*(soc_info)).clk_level_override_high;
        clk_level_override_low = (*(soc_info)).clk_level_override_low;
        if (((clk_level_override_high) != 0) && ((clk_rate_high) != 0)) {
            clk_rate_high = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((clk_level_override_high) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) as u64);
        }
        if (((clk_level_override_low) != 0) && ((clk_rate_low) != 0)) {
            clk_rate_low = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((clk_level_override_low) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) as u64);
        }
        if (((((((((!((debug_disable_rt_clk_bw_limit) != 0))) && ((!(!(strnstr((*(soc_info)).dev_name, ((b"cpas\0".as_ptr()) as *const u8), strlen((*(soc_info)).dev_name))).is_null()))))) && ((!((*(soc_info)).is_nrt_dev))))) && ((!((clk_level_override_high) != 0))))) && (((clk_rate_high) > ((((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((*(soc_info)).highest_clk_level) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) as u64))))) {
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_set_src_clk_rate\0".as_ptr()) as *const u8), (1846 as i32), ((b"Requested clk rate: %llu greater than max supported rate: %llu for clk: %s\0".as_ptr()) as *const u8), clk_rate_high, (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((*(soc_info)).highest_clk_level) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize)), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)));
 };
        }
        clk = (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((src_clk_idx) as isize));
        rc = cam_soc_util_get_clk_level(soc_info, ((clk_rate_high) as i64), src_clk_idx, (((&raw mut (apply_level))) as *mut i32));
        if (((((rc) != 0) || (((apply_level) < ((0 as i32)))))) || (((apply_level) >= ((9 as i32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_src_clk_rate\0".as_ptr()) as *const u8), (1855 as i32), ((b"set %s, rate %lld dev_name = %s apply level = %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)), clk_rate_high, (*(soc_info)).dev_name, apply_level);
 };
            return ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_src_clk_rate\0".as_ptr()) as *const u8), (1862 as i32), ((b"set %s, cesta_client_idx: %d rate [%ld %ld] dev_name = %s apply level = %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)), cesta_client_idx, clk_rate_high, clk_rate_low, (*(soc_info)).dev_name, apply_level);
 };
}
 };
        if ((((((*(soc_info)).cam_cx_ipeak_enable) as i32)) != 0) && (((clk_rate_high) > ((0 as u64))))) {
            cam_cx_ipeak_update_vote_cx_ipeak(soc_info, apply_level);
        }
        if ((((((*(soc_info)).is_clk_drv_en) as i32)) != 0) && (((((cesta_client_idx) >= ((0 as i32)))) && (((cesta_client_idx) < ((3 as i32))))))) {
            rc = cam_soc_util_set_cesta_clk_rate(soc_info, ((cesta_client_idx) as u32), clk_rate_high, clk_rate_low, (((&raw mut ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((cesta_client_idx) as isize))).high)) as *mut u64), (((&raw mut ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((cesta_client_idx) as isize))).low)) as *mut u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_src_clk_rate\0".as_ptr()) as *const u8), (1877 as i32), ((b"Failed in setting cesta clk rates[high low]:[%ld %ld] client_idx:%d rc:%d\0".as_ptr()) as *const u8), clk_rate_high, clk_rate_low, cesta_client_idx, rc);
 };
                return rc;
            }
            if (!(clk_ops_profiling_hw_and_sw_voting)) {
                break '__lbl_end;
            }
        }
        if cam_vmrm_proxy_clk_rgl_voting_enable() {
            rc = cam_vmrm_set_src_clk_rate((*(soc_info)).hw_id, ((1 as i32)).wrapping_neg(), clk_rate_high, clk_rate_low);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_src_clk_rate\0".as_ptr()) as *const u8), (1888 as i32), ((b"vmrm set src clk rate failed %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            break '__lbl_end;
        }
        rc = cam_soc_util_set_clk_rate(soc_info, clk, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)), ((clk_rate_high) as i64), ((((*(soc_info)).shared_clk_mask) & ((((((1 as i32)) << ((src_clk_idx) as u32))) as u32)))) != 0, ((1 as i32)) != 0, (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((src_clk_idx) as isize)), (((&raw mut ((*(soc_info)).applied_src_clk_rates).sw_client)) as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_src_clk_rate\0".as_ptr()) as *const u8), (1903 as i32), ((b"SET_RATE Failed: src clk: %s, rate %lld, dev_name = %s rc: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)), clk_rate_high, (*(soc_info)).dev_name, rc);
 };
            return rc;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(soc_info)).scl_clk_count))) { break '__kf_loop_1; }
                scl_clk_idx = (*((((&raw mut (*(soc_info)).scl_clk_idx)) as *mut i32)).wrapping_offset((i) as isize));
                if ((scl_clk_idx) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_src_clk_rate\0".as_ptr()) as *const u8), (1912 as i32), ((b"Scl clk index invalid\0".as_ptr()) as *const u8));
 };
}
 };
                    continue '__kf_loop_1;
                }
                clk = (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((scl_clk_idx) as isize));
                rc = cam_soc_util_set_clk_rate(soc_info, clk, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((scl_clk_idx) as isize)), (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((apply_level) as isize))) as *mut i32)).wrapping_offset((scl_clk_idx) as isize))) as i64), ((((*(soc_info)).shared_clk_mask) & ((((((1 as i32)) << ((scl_clk_idx) as u32))) as u32)))) != 0, ((0 as i32)) != 0, (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((scl_clk_idx) as isize)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_set_src_clk_rate\0".as_ptr()) as *const u8), (1927 as i32), ((b"SET_RATE Failed: scl clk: %s, rate %d dev_name = %s, rc: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((scl_clk_idx) as isize)), (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((apply_level) as isize))) as *mut i32)).wrapping_offset((scl_clk_idx) as isize)), (*(soc_info)).dev_name, rc);
 };
                }
            }
        }
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 1935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_put_optional_clk(mut soc_info: *mut cam_hw_soc_info, mut clk_indx: i32) -> i32 {
    if ((clk_indx) < ((0 as i32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_put_optional_clk\0".as_ptr()) as *const u8), (1939 as i32), ((b"Invalid params clk %d\0".as_ptr()) as *const u8), clk_indx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(soc_info)).optional_shared_clk_mask) & ((((((1 as i32)) << ((clk_indx) as u32))) as u32)))) != 0 {
        cam_soc_util_clk_wrapper_unregister_entry((*((((&raw mut (*(soc_info)).optional_clk_id)) as *mut u32)).wrapping_offset((clk_indx) as isize)), soc_info);
    }
    cam_wrapper_clk_put((*((((&raw mut (*(soc_info)).optional_clk)) as *mut *mut clk)).wrapping_offset((clk_indx) as isize)), (*((((&raw mut (*(soc_info)).optional_clk_name)) as *mut *const u8)).wrapping_offset((clk_indx) as isize)));
    (*((((&raw mut (*(soc_info)).optional_clk)) as *mut *mut clk)).wrapping_offset((clk_indx) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    return (0 as i32);
}

// source line 1954
unsafe extern "C" fn cam_soc_util_option_clk_get(mut np: *mut device_node, mut index: i32, mut clk_id: *mut u32, mut clk_name: *const u8) -> *mut clk {
    let mut clkspec: of_phandle_args = core::mem::zeroed::<of_phandle_args>();
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut rc: i32 = 0 as i32;
    if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_option_clk_get\0".as_ptr()) as *const u8), (1962 as i32), ((b"Bypass option clk get\0".as_ptr()) as *const u8));
 };
        return (((3735928559 as u32)) as *mut clk);
    }
    if ((index) < ((0 as i32))) {
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut clk);
    }
    rc = of_parse_phandle_with_args(((np) as *const device_node), ((b"clocks-option\0".as_ptr()) as *const u8), ((b"#clock-cells\0".as_ptr()) as *const u8), index, (((&raw mut (clkspec))) as *mut of_phandle_args));
    if (rc) != 0 {
        return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut clk);
    }
    clk = cam_wrapper_of_clk_get_from_provider((((&raw mut (clkspec))) as *mut of_phandle_args), clk_name);
    (*(clk_id)) = (*((((&raw mut (clkspec).args)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    of_node_put((clkspec).np);
    return clk;
}

// source line 1982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_option_clk_by_name(mut soc_info: *mut cam_hw_soc_info, mut clk_name: *const u8, mut clk_index: *mut i32) -> i32 {
    let mut index: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut shared_clk_val: u32 = 0 as u32;
    '__lbl_error: {
        index = (0 as i32);
        rc = (0 as i32);
        of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        if cam_vmrm_proxy_clk_rgl_voting_enable() {
            return (0 as i32);
        }
        if (((((!(!(soc_info).is_null()))) || ((!(!(clk_name).is_null()))))) || ((!(!(clk_index).is_null())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (1996 as i32), ((b"Invalid params soc_info %pK clk_name %s clk_index %pK\0".as_ptr()) as *const u8), soc_info, clk_name, clk_index);
 };
            return ((22 as i32)).wrapping_neg();
        }
        of_node = (*((*(soc_info)).dev)).of_node;
        index = of_property_match_string(((of_node) as *const device_node), ((b"clock-names-option\0".as_ptr()) as *const u8), clk_name);
        if ((index) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2005 as i32), ((b"No clk data for %s\0".as_ptr()) as *const u8), clk_name);
 };
}
 };
            (*(clk_index)) = ((1 as i32)).wrapping_neg();
            return ((22 as i32)).wrapping_neg();
        }
        if ((index) >= ((7 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2012 as i32), ((b"Insufficient optional clk entries %d %d\0".as_ptr()) as *const u8), index, (7 as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        of_property_read_string_index(((of_node) as *const device_node), ((b"clock-names-option\0".as_ptr()) as *const u8), index, (((((((&raw mut (*(soc_info)).optional_clk_name)) as *mut *const u8)).wrapping_offset((index) as isize))) as *mut *const u8));
        (*((((&raw mut (*(soc_info)).optional_clk)) as *mut *mut clk)).wrapping_offset((index) as isize)) = cam_soc_util_option_clk_get(of_node, index, (((((((&raw mut (*(soc_info)).optional_clk_id)) as *mut u32)).wrapping_offset((index) as isize))) as *mut u32), (*((((&raw mut (*(soc_info)).optional_clk_name)) as *mut *const u8)).wrapping_offset((index) as isize)));
        if __kforge_is_err((((*((((&raw mut (*(soc_info)).optional_clk)) as *mut *mut clk)).wrapping_offset((index) as isize))) as *const core::ffi::c_void)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2024 as i32), ((b"No clk named %s found. Dev %s\0".as_ptr()) as *const u8), clk_name, (*(soc_info)).dev_name);
 };
            (*(clk_index)) = ((1 as i32)).wrapping_neg();
            return ((14 as i32)).wrapping_neg();
        }
        (*(clk_index)) = index;
        rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"clock-rates-option\0".as_ptr()) as *const u8), ((index) as u32), (((((((((&raw mut (*(soc_info)).optional_clk_rate)) as *mut i32)).wrapping_offset((index) as isize))) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2035 as i32), ((b"Error reading clock-rates clk_name %s index %d\0".as_ptr()) as *const u8), clk_name, index);
 };
            break '__lbl_error;
        }
        (*((((&raw mut (*(soc_info)).optional_clk_rate)) as *mut i32)).wrapping_offset((index) as isize)) = (if (((*((((&raw mut (*(soc_info)).optional_clk_rate)) as *mut i32)).wrapping_offset((index) as isize))) == ((0 as i32))) { ((2 as i32)).wrapping_neg() } else { (*((((&raw mut (*(soc_info)).optional_clk_rate)) as *mut i32)).wrapping_offset((index) as isize)) });
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2048 as i32), ((b"clk_name %s index %d clk_rate %d\0".as_ptr()) as *const u8), clk_name, (*(clk_index)), (*((((&raw mut (*(soc_info)).optional_clk_rate)) as *mut i32)).wrapping_offset((index) as isize)));
 };
}
 };
        rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"shared-clks-option\0".as_ptr()) as *const u8), ((index) as u32), (((&raw mut (shared_clk_val))) as *mut u32));
        if (rc) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2054 as i32), ((b"Not shared clk  %s index %d\0".as_ptr()) as *const u8), clk_name, index);
 };
}
 };
        } else {
            if ((shared_clk_val) > ((((1 as i32)) as u32))) {
                { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2056 as i32), ((b"Invalid shared clk val %d\0".as_ptr()) as *const u8), shared_clk_val);
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2061 as i32), ((b"Dev %s shared clk  %s index %d, clk id %d, shared_clk_val %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_name, index, (*((((&raw mut (*(soc_info)).optional_clk_id)) as *mut u32)).wrapping_offset((index) as isize)), shared_clk_val);
 };
}
 };
                if (shared_clk_val) != 0 {
                    { let __lp = ((&raw mut (*(soc_info)).optional_shared_clk_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((index) as u32))) as u32))); *__lp = __nv; __nv };
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2071 as i32), ((b"Dev %s, clk %s, id %d register wrapper entry for shared clk\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*((((&raw mut (*(soc_info)).optional_clk_name)) as *mut *const u8)).wrapping_offset((index) as isize)), (*((((&raw mut (*(soc_info)).optional_clk_id)) as *mut u32)).wrapping_offset((index) as isize)));
 };
}
 };
                    rc = cam_soc_util_clk_wrapper_register_entry((*((((&raw mut (*(soc_info)).optional_clk_id)) as *mut u32)).wrapping_offset((index) as isize)), (*((((&raw mut (*(soc_info)).optional_clk)) as *mut *mut clk)).wrapping_offset((index) as isize)), ((0 as i32)) != 0, soc_info, (((*((((&raw mut (*(soc_info)).optional_clk_rate)) as *mut i32)).wrapping_offset((index) as isize))) as i64), (*((((&raw mut (*(soc_info)).optional_clk_name)) as *mut *const u8)).wrapping_offset((index) as isize)));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_option_clk_by_name\0".as_ptr()) as *const u8), (2083 as i32), ((b"Failed in registering shared clk Dev %s id %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*((((&raw mut (*(soc_info)).optional_clk_id)) as *mut u32)).wrapping_offset((index) as isize)));
 };
                        break '__lbl_error;
                    }
                }
            }
        }
        return (0 as i32);
    } // label: error
    cam_wrapper_clk_put((*((((&raw mut (*(soc_info)).optional_clk)) as *mut *mut clk)).wrapping_offset((index) as isize)), (*((((&raw mut (*(soc_info)).optional_clk_name)) as *mut *const u8)).wrapping_offset((index) as isize)));
    (*((((&raw mut (*(soc_info)).optional_clk_rate)) as *mut i32)).wrapping_offset((index) as isize)) = (0 as i32);
    (*((((&raw mut (*(soc_info)).optional_clk)) as *mut *mut clk)).wrapping_offset((index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    (*(clk_index)) = ((1 as i32)).wrapping_neg();
    return rc;
    0 as i32
}

// source line 2100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_reset_resource(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        rc = (0 as i32);
        if (((!(!(soc_info).is_null()))) || ((!(!((*(soc_info)).dev).is_null())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_reset_resource\0".as_ptr()) as *const u8), (2107 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        of_node = (*((*(soc_info)).dev)).of_node;
        count = of_property_count_strings(((of_node) as *const device_node), ((b"reset-names\0".as_ptr()) as *const u8));
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_reset_resource\0".as_ptr()) as *const u8), (2116 as i32), ((b"E: dev_name = %s count = %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, count);
 };
}
 };
        if ((count) > ((8 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_reset_resource\0".as_ptr()) as *const u8), (2118 as i32), ((b"invalid count of reset, count=%d\0".as_ptr()) as *const u8), count);
 };
            rc = ((22 as i32)).wrapping_neg();
            return rc;
        }
        if ((count) <= ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_reset_resource\0".as_ptr()) as *const u8), (2123 as i32), ((b"No reset found\0".as_ptr()) as *const u8));
 };
}
 };
            count = (0 as i32);
            (*(soc_info)).num_reset = ((count) as u32);
            return (0 as i32);
        }
        (*(soc_info)).num_reset = ((count) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                rc = of_property_read_string_index(((of_node) as *const device_node), ((b"reset-names\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(soc_info)).reset_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_reset_resource\0".as_ptr()) as *const u8), (2134 as i32), ((b"reset-names[%d] = %s\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(soc_info)).reset_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_reset_resource\0".as_ptr()) as *const u8), (2138 as i32), ((b"i= %d count= %d reading reset-names failed\0".as_ptr()) as *const u8), i, count);
 };
                    return rc;
                }
                (*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset((i) as isize)) = devm_reset_control_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).reset_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                if __kforge_is_err((((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err((((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32);
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_reset_resource\0".as_ptr()) as *const u8), (2148 as i32), ((b"i= %d count= %d reset= %s control get failed: %d\0".as_ptr()) as *const u8), i, count, (*((((&raw mut (*(soc_info)).reset_name)) as *mut *const u8)).wrapping_offset((i) as isize)), rc);
 };
                    break '__lbl_err;
                }
            }
        }
        return (0 as i32);
    } // label: err
    {
        j = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
            if !(((j) >= ((0 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_control);
        }
    }
    (*(soc_info)).num_reset = (0 as u32);
    return rc;
    0 as i32
}

// source line 2164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_put_reset_resource(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((*(soc_info)).num_reset) <= ((0 as u32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_put_reset_resource\0".as_ptr()) as *const u8), (2169 as i32), ((b"Invalid params reset %d\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_reset))) { break '__kf_loop_1; }
            (*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_control);
        }
    }
    (*(soc_info)).num_reset = (0 as u32);
    return (0 as i32);
}

// source line 2181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_clk_enable(mut soc_info: *mut cam_hw_soc_info, mut cesta_client_idx: i32, mut optional_clk: bool, mut clk_idx: i32, mut apply_level: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut clk_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut clk_rate: u64 = 0 as u64;
    let mut shared_clk_mask: u32 = 0 as u32;
    let mut clk_id: u32 = 0 as u32;
    let mut is_src_clk: bool = false;
    '__lbl_end: {
        rc = (0 as i32);
        is_src_clk = ((0 as i32)) != 0;
        if (((((!(!(soc_info).is_null()))) || (((clk_idx) < ((0 as i32)))))) || (((apply_level) >= ((9 as i32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_enable\0".as_ptr()) as *const u8), (2193 as i32), ((b"Invalid param %d %d\0".as_ptr()) as *const u8), clk_idx, apply_level);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if optional_clk {
            clk = (*((((&raw mut (*(soc_info)).optional_clk)) as *mut *mut clk)).wrapping_offset((clk_idx) as isize));
            clk_name = (*((((&raw mut (*(soc_info)).optional_clk_name)) as *mut *const u8)).wrapping_offset((clk_idx) as isize));
            clk_rate = (((if ((apply_level) == (((1 as i32)).wrapping_neg())) { (0 as i32) } else { (*((((&raw mut (*(soc_info)).optional_clk_rate)) as *mut i32)).wrapping_offset((clk_idx) as isize)) })) as u64);
            shared_clk_mask = (*(soc_info)).optional_shared_clk_mask;
            clk_id = (*((((&raw mut (*(soc_info)).optional_clk_id)) as *mut u32)).wrapping_offset((clk_idx) as isize));
        } else {
            clk = (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((clk_idx) as isize));
            clk_name = (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((clk_idx) as isize));
            clk_rate = (((if ((apply_level) == (((1 as i32)).wrapping_neg())) { (0 as i32) } else { (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((apply_level) as isize))) as *mut i32)).wrapping_offset((clk_idx) as isize)) })) as u64);
            shared_clk_mask = (*(soc_info)).shared_clk_mask;
            clk_id = (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((clk_idx) as isize));
            if ((clk_idx) == ((*(soc_info)).src_clk_idx)) {
                is_src_clk = ((1 as i32)) != 0;
            }
        }
        if (!(!(clk).is_null())) {
            return (0 as i32);
        }
        if (((((((is_src_clk) as i32)) != 0) && (((((*(soc_info)).is_clk_drv_en) as i32)) != 0))) && (((((cesta_client_idx) >= ((0 as i32)))) && (((cesta_client_idx) < ((3 as i32))))))) {
            rc = cam_soc_util_set_cesta_clk_rate(soc_info, ((cesta_client_idx) as u32), clk_rate, clk_rate, (((&raw mut ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((cesta_client_idx) as isize))).high)) as *mut u64), (((&raw mut ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((cesta_client_idx) as isize))).low)) as *mut u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_enable\0".as_ptr()) as *const u8), (2224 as i32), ((b"[%s] Failed in setting cesta clk rates[high low]:[%ld %ld] client_idx:%d rc:%d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_rate, clk_rate, cesta_client_idx, rc);
 };
                return rc;
            }
            rc = cam_soc_util_cesta_channel_switch(((cesta_client_idx) as u32), (*(soc_info)).dev_name);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_enable\0".as_ptr()) as *const u8), (2232 as i32), ((b"[%s] Failed to apply power states for cesta client:%d rc:%d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, cesta_client_idx, rc);
 };
                return rc;
            }
            if (!(clk_ops_profiling_hw_and_sw_voting)) {
                break '__lbl_end;
            }
        }
        rc = cam_soc_util_set_clk_rate(soc_info, clk, clk_name, ((clk_rate) as i64), (((shared_clk_mask) & ((((((1 as i32)) << ((clk_idx) as u32))) as u32)))) != 0, is_src_clk, clk_id, (((&raw mut ((*(soc_info)).applied_src_clk_rates).sw_client)) as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_enable\0".as_ptr()) as *const u8), (2244 as i32), ((b"[%s] Failed in setting clk rate %ld rc:%d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_rate, rc);
 };
            return rc;
        }
    } // label: end
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_enable\0".as_ptr()) as *const u8), (2250 as i32), ((b"[%s] : clk enable %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_name);
 };
}
 };
    rc = cam_wrapper_clk_prepare_enable(clk, clk_name);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_enable\0".as_ptr()) as *const u8), (2253 as i32), ((b"enable failed for %s: rc(%d)\0".as_ptr()) as *const u8), clk_name, rc);
 };
        return rc;
    }
    return rc;
    0 as i32
}

// source line 2260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_clk_disable(mut soc_info: *mut cam_hw_soc_info, mut cesta_client_idx: i32, mut optional_clk: bool, mut clk_idx: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut clk_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut shared_clk_mask: u32 = 0 as u32;
    let mut clk_id: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((!(!(soc_info).is_null()))) || (((clk_idx) < ((0 as i32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_disable\0".as_ptr()) as *const u8), (2270 as i32), ((b"Invalid param %d\0".as_ptr()) as *const u8), clk_idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if optional_clk {
            clk = (*((((&raw mut (*(soc_info)).optional_clk)) as *mut *mut clk)).wrapping_offset((clk_idx) as isize));
            clk_name = (*((((&raw mut (*(soc_info)).optional_clk_name)) as *mut *const u8)).wrapping_offset((clk_idx) as isize));
            shared_clk_mask = (*(soc_info)).optional_shared_clk_mask;
            clk_id = (*((((&raw mut (*(soc_info)).optional_clk_id)) as *mut u32)).wrapping_offset((clk_idx) as isize));
        } else {
            clk = (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((clk_idx) as isize));
            clk_name = (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((clk_idx) as isize));
            shared_clk_mask = (*(soc_info)).shared_clk_mask;
            clk_id = (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((clk_idx) as isize));
        }
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_disable\0".as_ptr()) as *const u8), (2286 as i32), ((b"disable %s\0".as_ptr()) as *const u8), clk_name);
 };
}
 };
        if (!(!(clk).is_null())) {
            return (0 as i32);
        }
        cam_wrapper_clk_disable_unprepare(clk, clk_name);
        if ((((((clk_idx) == ((*(soc_info)).src_clk_idx))) && (((((*(soc_info)).is_clk_drv_en) as i32)) != 0))) && (((((cesta_client_idx) >= ((0 as i32)))) && (((cesta_client_idx) < ((3 as i32))))))) {
            rc = cam_soc_util_set_cesta_clk_rate(soc_info, ((cesta_client_idx) as u32), (0 as u64), (0 as u64), (((&raw mut ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((cesta_client_idx) as isize))).high)) as *mut u64), (((&raw mut ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((cesta_client_idx) as isize))).low)) as *mut u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_disable\0".as_ptr()) as *const u8), (2300 as i32), ((b"Failed in setting cesta clk rates[high low]:[0 0] client_idx:%d rc:%d\0".as_ptr()) as *const u8), cesta_client_idx, rc);
 };
                return rc;
            }
            rc = cam_soc_util_cesta_channel_switch(((cesta_client_idx) as u32), (*(soc_info)).dev_name);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_soc_util_clk_disable\0".as_ptr()) as *const u8), (2308 as i32), ((b"Failed to apply power states for cesta_client_idx:%d rc:%d\0".as_ptr()) as *const u8), cesta_client_idx, rc);
 };
                return rc;
            }
            if (!(clk_ops_profiling_hw_and_sw_voting)) {
                break '__lbl_end;
            }
        }
        if (((shared_clk_mask) & ((((((1 as i32)) << ((clk_idx) as u32))) as u32)))) != 0 {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_disable\0".as_ptr()) as *const u8), (2318 as i32), ((b"Dev %s clk %s Disabling Shared clk, set 0 rate\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_name);
 };
}
 };
            cam_soc_util_clk_wrapper_set_clk_rate(clk_id, soc_info, clk, (0 as i64));
        } else {
            if ((((!((*(soc_info)).mmrm_handle).is_null()) && ((!((skip_mmrm_set_rate) != 0))))) && ((((*(soc_info)).src_clk_idx) == (clk_idx)))) {
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_disable\0".as_ptr()) as *const u8), (2323 as i32), ((b"Dev %s Disabling %s clk, set 0 rate\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_name);
 };
}
 };
                cam_soc_util_set_sw_client_rate_through_mmrm((*(soc_info)).mmrm_handle, (*(soc_info)).is_nrt_dev, (0 as i64), (0 as i64), (((1 as i32)) as u32));
            }
        }
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 2347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_clk_enable_default(mut soc_info: *mut cam_hw_soc_info, mut cesta_client_idx: i32, mut clk_level: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut apply_level: u32 = 0 as u32;
    let mut clk_level_override_high: u32 = 0 as u32;
    let mut clk_rate_high: u64 = 0 as u64;
    let mut src_clk_idx: i32 = 0 as i32;
    let mut temp_apply_level: i32 = 0 as i32;
    '__lbl_clk_disable: {
        rc = (0 as i32);
        clk_level_override_high = (0 as u32);
        clk_rate_high = (0 as u64);
        if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_clk_enable_default\0".as_ptr()) as *const u8), (2358 as i32), ((b"Bypass clk enable default\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        if (((((*(soc_info)).num_clk) == ((0 as u32)))) || ((((*(soc_info)).num_clk) >= ((((32 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_enable_default\0".as_ptr()) as *const u8), (2365 as i32), ((b"Invalid number of clock %d\0".as_ptr()) as *const u8), (*(soc_info)).num_clk);
 };
            return ((22 as i32)).wrapping_neg();
        }
        src_clk_idx = (*(soc_info)).src_clk_idx;
        clk_level_override_high = (*(soc_info)).clk_level_override_high;
        if (((((((*(soc_info)).src_clk_idx) >= ((0 as i32)))) && ((((*(soc_info)).src_clk_idx) < ((32 as i32)))))) && ((clk_level_override_high) != 0)) {
            clk_rate_high = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((clk_level_override_high) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) as u64);
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_enable_default\0".as_ptr()) as *const u8), (2377 as i32), ((b"src_clk_idx: %d, override_high: %d, clk_rate_high: %lld\0".as_ptr()) as *const u8), src_clk_idx, clk_level_override_high, clk_rate_high);
 };
}
 };
            rc = cam_soc_util_get_clk_level(soc_info, ((clk_rate_high) as i64), src_clk_idx, (((&raw mut (temp_apply_level))) as *mut i32));
            if (((((rc) != 0) || (((temp_apply_level) < ((0 as i32)))))) || (((temp_apply_level) >= ((9 as i32))))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_enable_default\0".as_ptr()) as *const u8), (2385 as i32), ((b"set %s, rate %lld dev_name = %s apply level = %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((src_clk_idx) as isize)), clk_rate_high, (*(soc_info)).dev_name, temp_apply_level);
 };
            }
            if ((((temp_apply_level) as u32)) > (clk_level)) {
                clk_level = ((temp_apply_level) as u32);
            }
        }
        rc = cam_soc_util_get_clk_level_to_apply(soc_info, clk_level, (((&raw mut (apply_level))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_enable_default\0".as_ptr()) as *const u8), (2396 as i32), ((b"[%s] : failed to get level clk_level=%d, rc=%d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_level, rc);
 };
            return rc;
        }
        if (*(soc_info)).cam_cx_ipeak_enable {
            cam_cx_ipeak_update_vote_cx_ipeak(soc_info, ((apply_level) as i32));
        }
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_enable_default\0".as_ptr()) as *const u8), (2406 as i32), ((b"Dev[%s] : cesta client %d, request level %s, apply level %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, cesta_client_idx, cam_soc_util_get_string_from_level(clk_level), cam_soc_util_get_string_from_level(apply_level));
 };
}
 };
        memset((((((&raw mut (*(soc_info)).applied_src_clk_rates)) as *mut cam_soc_util_clk_rates)) as *mut core::ffi::c_void), (0 as i32), (56u64));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_1; }
                rc = cam_soc_util_clk_enable(soc_info, cesta_client_idx, ((0 as i32)) != 0, i, ((apply_level) as i32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_clk_enable_default\0".as_ptr()) as *const u8), (2415 as i32), ((b"[%s] : failed to enable clk apply_level=%d, rc=%d, cesta_client_idx=%d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, apply_level, rc, cesta_client_idx);
 };
                    break '__lbl_clk_disable;
                }
                if (*(soc_info)).cam_cx_ipeak_enable {
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_clk_enable_default\0".as_ptr()) as *const u8), (2422 as i32), ((b"dev name = %s clk name = %s idx = %d apply_level = %d clc idx = %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), i, apply_level, i);
 };
}
 };
                }
            }
        }
        return rc;
    } // label: clk_disable
    if (*(soc_info)).cam_cx_ipeak_enable {
        cam_cx_ipeak_update_vote_cx_ipeak(soc_info, (0 as i32));
    }
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            cam_soc_util_clk_disable(soc_info, cesta_client_idx, ((0 as i32)) != 0, i);
        }
    }
    return rc;
    0 as i32
}

// source line 2448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_clk_disable_default(mut soc_info: *mut cam_hw_soc_info, mut cesta_client_idx: i32) {
    let mut i: i32 = 0 as i32;
    if (((*(soc_info)).num_clk) == ((0 as u32))) {
        return;
    }
    if (*(soc_info)).cam_cx_ipeak_enable {
        cam_cx_ipeak_unvote_cx_ipeak(soc_info);
    }
    {
        i = (((((*(soc_info)).num_clk).wrapping_sub((((1 as i32)) as u32)))) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            cam_soc_util_clk_disable(soc_info, cesta_client_idx, ((0 as i32)) != 0, i);
        }
    }
}

// source line 2472
unsafe extern "C" fn cam_soc_util_get_dt_clk_info(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut count: i32 = 0 as i32;
    let mut num_clk_rates: i32 = 0 as i32;
    let mut num_clk_levels: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut num_clk_level_strings: i32 = 0 as i32;
    let mut src_clk_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut scl_clk_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut clk_control_debugfs: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut clk_cntl_lvl_string: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut level: u32 = 0 as u32;
    let mut shared_clk_cnt: i32 = 0 as i32;
    let mut clk_args: of_phandle_args = core::mem::zeroed::<of_phandle_args>();
    let mut shared_clk_val: u32 = 0 as u32;
    '__lbl_end: {
        of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        src_clk_str = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        scl_clk_str = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        clk_control_debugfs = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        clk_cntl_lvl_string = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        clk_args = { let mut __init: of_phandle_args = core::mem::zeroed();
__init.np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
__init };
        if (((!(!(soc_info).is_null()))) || ((!(!((*(soc_info)).dev).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        of_node = (*((*(soc_info)).dev)).of_node;
        if (!(of_property_read_bool(((of_node) as *const device_node), ((b"use-shared-clk\0".as_ptr()) as *const u8)))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2493 as i32), ((b"No shared clk parameter defined\0".as_ptr()) as *const u8));
 };
}
 };
            (*(soc_info)).use_shared_clk = (0 as u32);
        } else {
            (*(soc_info)).use_shared_clk = (((1 as i32)) as u32);
        }
        count = of_property_count_strings(((of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8));
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2502 as i32), ((b"E: dev_name = %s count = %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, count);
 };
}
 };
        if ((count) > ((32 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2504 as i32), ((b"invalid count of clocks, count=%d\0".as_ptr()) as *const u8), count);
 };
            rc = ((22 as i32)).wrapping_neg();
            return rc;
        }
        if ((count) <= ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2509 as i32), ((b"No clock-names found\0".as_ptr()) as *const u8));
 };
}
 };
            count = (0 as i32);
            (*(soc_info)).num_clk = ((count) as u32);
            return (0 as i32);
        }
        (*(soc_info)).num_clk = ((count) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                rc = of_property_read_string_index(((of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2520 as i32), ((b"clock-names[%d] = %s\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2524 as i32), ((b"i= %d count= %d reading clock-names failed\0".as_ptr()) as *const u8), i, count);
 };
                    return rc;
                }
            }
        }
        num_clk_rates = of_property_count_u32_elems(((of_node) as *const device_node), ((b"clock-rates\0".as_ptr()) as *const u8));
        if ((num_clk_rates) <= ((0 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2531 as i32), ((b"reading clock-rates count failed\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (({ let __a: u32 = ((num_clk_rates) as u32); let __b: u32 = (*(soc_info)).num_clk; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2538 as i32), ((b"mismatch clk/rates, No of clocks=%d, No of rates=%d\0".as_ptr()) as *const u8), (*(soc_info)).num_clk, num_clk_rates);
 };
            return ((22 as i32)).wrapping_neg();
        }
        num_clk_levels = (({ let __a: u32 = ((num_clk_rates) as u32); let __b: u32 = (*(soc_info)).num_clk; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        num_clk_level_strings = of_property_count_strings(((of_node) as *const device_node), ((b"clock-cntl-level\0".as_ptr()) as *const u8));
        if ((num_clk_level_strings) != (num_clk_levels)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2549 as i32), ((b"Mismatch No of levels=%d, No of level string=%d\0".as_ptr()) as *const u8), num_clk_levels, num_clk_level_strings);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(soc_info)).lowest_clk_level = (((8 as i32)) as u32);
        (*(soc_info)).highest_clk_level = (0 as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_clk_levels))) { break '__kf_loop_2; }
                rc = of_property_read_string_index(((of_node) as *const device_node), ((b"clock-cntl-level\0".as_ptr()) as *const u8), i, (((&raw mut (clk_cntl_lvl_string))) as *mut *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2561 as i32), ((b"Error reading clock-cntl-level, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    return rc;
                }
                rc = cam_soc_util_get_level_from_string(clk_cntl_lvl_string, (((&raw mut (level))) as *mut u32));
                if (rc) != 0 {
                    return rc;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2571 as i32), ((b"[%d] : %s %d\0".as_ptr()) as *const u8), i, clk_cntl_lvl_string, level);
 };
}
 };
                (*((((&raw mut (*(soc_info)).clk_level_valid)) as *mut bool)).wrapping_offset((level) as isize)) = ((1 as i32)) != 0;
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_3; }
                        rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"clock-rates\0".as_ptr()) as *const u8), ((((((i) as u32)).wrapping_mul((*(soc_info)).num_clk))).wrapping_add(((j) as u32))), (((((((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((level) as isize))) as *mut i32)).wrapping_offset((j) as isize))) as *mut i32)) as *mut u32));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2580 as i32), ((b"Error reading clock-rates, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                            return rc;
                        }
                        (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((level) as isize))) as *mut i32)).wrapping_offset((j) as isize)) = (if (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((level) as isize))) as *mut i32)).wrapping_offset((j) as isize))) == ((0 as i32))) { ((1 as i32)).wrapping_neg() } else { (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((level) as isize))) as *mut i32)).wrapping_offset((j) as isize)) });
                        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2591 as i32), ((b"soc_info->clk_rate[%d][%d] = %d\0".as_ptr()) as *const u8), level, j, (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((level) as isize))) as *mut i32)).wrapping_offset((j) as isize)));
 };
}
 };
                    }
                }
                if ((((level) > ((((1 as i32)) as u32)))) && (((level) < ((*(soc_info)).lowest_clk_level)))) {
                    (*(soc_info)).lowest_clk_level = level;
                }
                if ((((level) < ((((9 as i32)) as u32)))) && (((level) > ((*(soc_info)).highest_clk_level)))) {
                    (*(soc_info)).highest_clk_level = level;
                }
            }
        }
        (*(soc_info)).src_clk_idx = ((1 as i32)).wrapping_neg();
        rc = of_property_read_string_index(((of_node) as *const device_node), ((b"src-clock-name\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (src_clk_str))) as *mut *const u8));
        if (((rc) != 0) || ((!(!(src_clk_str).is_null())))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2607 as i32), ((b"No src_clk_str found\0".as_ptr()) as *const u8));
 };
}
 };
            rc = (0 as i32);
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_4; }
                if ((strcmp((*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), src_clk_str)) == ((0 as i32))) {
                    (*(soc_info)).src_clk_idx = i;
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2616 as i32), ((b"src clock = %s, index = %d\0".as_ptr()) as *const u8), src_clk_str, i);
 };
}
 };
                }
                rc = of_parse_phandle_with_args(((of_node) as *const device_node), ((b"clocks\0".as_ptr()) as *const u8), ((b"#clock-cells\0".as_ptr()) as *const u8), i, (((&raw mut (clk_args))) as *mut of_phandle_args));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2623 as i32), ((b"failed to clock info rc=%d\0".as_ptr()) as *const u8), rc);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (clk_args).args)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                of_node_put((clk_args).np);
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2633 as i32), ((b"Dev %s clk %s id %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2638 as i32), ((b"Dev %s src_clk_idx %d, lowest_clk_level %d highest_clk_level: %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*(soc_info)).src_clk_idx, (*(soc_info)).lowest_clk_level, (*(soc_info)).highest_clk_level);
 };
}
 };
        (*(soc_info)).shared_clk_mask = (0 as u32);
        shared_clk_cnt = of_property_count_u32_elems(((of_node) as *const device_node), ((b"shared-clks\0".as_ptr()) as *const u8));
        if ((shared_clk_cnt) <= ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2643 as i32), ((b"Dev %s, no shared clks\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
}
 };
        } else {
            if ((shared_clk_cnt) != (count)) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2646 as i32), ((b"Dev %s, incorrect shared clock count %d %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, shared_clk_cnt, count);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            } else {
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (shared_clk_cnt))) { break '__kf_loop_5; }
                        rc = of_property_read_u32_index(((of_node) as *const device_node), ((b"shared-clks\0".as_ptr()) as *const u8), ((i) as u32), (((&raw mut (shared_clk_val))) as *mut u32));
                        if (((rc) != 0) || (((shared_clk_val) > ((((1 as i32)) as u32))))) {
                            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2658 as i32), ((b"Incorrect shared clk info at %d, val=%d, count=%d\0".as_ptr()) as *const u8), i, shared_clk_val, shared_clk_cnt);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                        if (shared_clk_val) != 0 {
                            { let __lp = ((&raw mut (*(soc_info)).shared_clk_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((i) as u32))) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2668 as i32), ((b"Dev %s shared clk mask 0x%x\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*(soc_info)).shared_clk_mask);
 };
}
 };
            }
        }
        (*(soc_info)).scl_clk_count = (0 as i32);
        (*(soc_info)).scl_clk_count = of_property_count_strings(((of_node) as *const device_node), ((b"scl-clk-names\0".as_ptr()) as *const u8));
        if (((((*(soc_info)).scl_clk_count) <= ((0 as i32)))) || ((((*(soc_info)).scl_clk_count) > ((32 as i32))))) {
            if (((*(soc_info)).scl_clk_count) == (((22 as i32)).wrapping_neg())) {
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2678 as i32), ((b"scl_clk_name prop not avialable\0".as_ptr()) as *const u8));
 };
}
 };
            } else {
                if (((((*(soc_info)).scl_clk_count) == (((61 as i32)).wrapping_neg()))) || ((((*(soc_info)).scl_clk_count) > ((32 as i32))))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2682 as i32), ((b"Invalid scl_clk_count: %d\0".as_ptr()) as *const u8), (*(soc_info)).scl_clk_count);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2686 as i32), ((b"Invalid scl_clk count: %d\0".as_ptr()) as *const u8), (*(soc_info)).scl_clk_count);
 };
}
 };
            (*(soc_info)).scl_clk_count = ((1 as i32)).wrapping_neg();
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2690 as i32), ((b"No of scalable clocks: %d\0".as_ptr()) as *const u8), (*(soc_info)).scl_clk_count);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(soc_info)).scl_clk_count))) { break '__kf_loop_6; }
                    rc = of_property_read_string_index(((of_node) as *const device_node), ((b"scl-clk-names\0".as_ptr()) as *const u8), i, (((&raw mut (scl_clk_str))) as *mut *const u8));
                    if (((rc) != 0) || ((!(!(scl_clk_str).is_null())))) {
                        { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2696 as i32), ((b"scl_clk_str is NULL\0".as_ptr()) as *const u8));
 };
                        (*((((&raw mut (*(soc_info)).scl_clk_idx)) as *mut i32)).wrapping_offset((i) as isize)) = ((1 as i32)).wrapping_neg();
                        continue '__kf_loop_6;
                    }
                    {
                        j = (0 as i32);
                        let mut __kf_first_7: bool = true;
                        '__kf_loop_7: loop {
                            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_7; }
                            if !(strnstr(scl_clk_str, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((j) as isize)), strlen(scl_clk_str))).is_null() {
                                (*((((&raw mut (*(soc_info)).scl_clk_idx)) as *mut i32)).wrapping_offset((i) as isize)) = j;
                                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2706 as i32), ((b"scl clock = %s, index = %d\0".as_ptr()) as *const u8), scl_clk_str, j);
 };
}
 };
                                break '__kf_loop_7;
                            }
                        }
                    }
                }
            }
        }
        rc = of_property_read_string_index(((of_node) as *const device_node), ((b"clock-control-debugfs\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (clk_control_debugfs))) as *mut *const u8));
        if (((rc) != 0) || ((!(!(clk_control_debugfs).is_null())))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2716 as i32), ((b"No clock_control_debugfs property found\0".as_ptr()) as *const u8));
 };
}
 };
            rc = (0 as i32);
            break '__lbl_end;
        }
        if ((strcmp(((b"true\0".as_ptr()) as *const u8), clk_control_debugfs)) == ((0 as i32))) {
            (*(soc_info)).clk_control_enable = ((1 as i32)) != 0;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_clk_info\0".as_ptr()) as *const u8), (2725 as i32), ((b"X: dev_name = %s count = %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, count);
 };
}
 };
    } // label: end
    return rc;
    0 as i32
}

// source line 2730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_set_clk_rate_level(mut soc_info: *mut cam_hw_soc_info, mut cesta_client_idx: i32, mut clk_level_high: u32, mut clk_level_low: u32, mut do_not_set_src_clk: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut apply_level_high: u32 = 0 as u32;
    let mut apply_level_low: u32 = 0 as u32;
    let mut applied_clk_rate: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        apply_level_low = (*(soc_info)).lowest_clk_level;
        if (((debug_bypass_drivers) & ((((4 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_set_clk_rate_level\0".as_ptr()) as *const u8), (2740 as i32), ((b"Bypass clk set rate\0".as_ptr()) as *const u8));
 };
            return (0 as i32);
        }
        if cam_vmrm_proxy_clk_rgl_voting_enable() {
            rc = cam_vmrm_set_clk_rate_level((*(soc_info)).hw_id, ((1 as i32)).wrapping_neg(), clk_level_high, clk_level_low, do_not_set_src_clk, (0 as u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate_level\0".as_ptr()) as *const u8), (2748 as i32), ((b"vmrm set clk rate level failed %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
            break '__lbl_end;
        }
        if (((((*(soc_info)).num_clk) == ((0 as u32)))) || ((((*(soc_info)).num_clk) >= ((((32 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate_level\0".as_ptr()) as *const u8), (2756 as i32), ((b"Invalid number of clock %d\0".as_ptr()) as *const u8), (*(soc_info)).num_clk);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_soc_util_get_clk_level_to_apply(soc_info, clk_level_high, (((&raw mut (apply_level_high))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate_level\0".as_ptr()) as *const u8), (2764 as i32), ((b"[%s] : failed to get level clk_level_high=%d, rc=%d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_level_high, rc);
 };
            return rc;
        }
        if ((((((*(soc_info)).is_clk_drv_en) as i32)) != 0) && (((((cesta_client_idx) >= ((0 as i32)))) && (((cesta_client_idx) < ((3 as i32))))))) {
            rc = cam_soc_util_get_clk_level_to_apply(soc_info, clk_level_low, (((&raw mut (apply_level_low))) as *mut u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate_level\0".as_ptr()) as *const u8), (2773 as i32), ((b"[%s] : failed to get level clk_level_low=%d, rc=%d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, clk_level_low, rc);
 };
                return rc;
            }
        }
        if (*(soc_info)).cam_cx_ipeak_enable {
            cam_cx_ipeak_update_vote_cx_ipeak(soc_info, ((apply_level_high) as i32));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_1; }
                if (((((do_not_set_src_clk) as i32)) != 0) && (((i) == ((*(soc_info)).src_clk_idx)))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_clk_rate_level\0".as_ptr()) as *const u8), (2784 as i32), ((b"Skipping set rate for src clk %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                    continue '__kf_loop_1;
                }
                if ((((((((*(soc_info)).is_clk_drv_en) as i32)) != 0) && (((((cesta_client_idx) >= ((0 as i32)))) && (((cesta_client_idx) < ((3 as i32)))))))) && (((i) == ((*(soc_info)).src_clk_idx)))) {
                    rc = cam_soc_util_set_cesta_clk_rate(soc_info, ((cesta_client_idx) as u32), (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((apply_level_high) as isize))) as *mut i32)).wrapping_offset((i) as isize))) as u64), (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((apply_level_low) as isize))) as *mut i32)).wrapping_offset((i) as isize))) as u64), (((&raw mut ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((cesta_client_idx) as isize))).high)) as *mut u64), (((&raw mut ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset((cesta_client_idx) as isize))).low)) as *mut u64));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_set_clk_rate_level\0".as_ptr()) as *const u8), (2800 as i32), ((b"Failed to set the req clk level[high low]: [%s %s] cesta_client_idx: %d\0".as_ptr()) as *const u8), cam_soc_util_get_string_from_level(apply_level_high), cam_soc_util_get_string_from_level(apply_level_low), cesta_client_idx);
 };
                        break '__kf_loop_1;
                    }
                    if (!(clk_ops_profiling_hw_and_sw_voting)) {
                        continue '__kf_loop_1;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_clk_rate_level\0".as_ptr()) as *const u8), (2808 as i32), ((b"Set rate for clk %s rate %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((apply_level_high) as isize))) as *mut i32)).wrapping_offset((i) as isize)));
 };
}
 };
                rc = cam_soc_util_set_clk_rate(soc_info, (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((apply_level_high) as isize))) as *mut i32)).wrapping_offset((i) as isize))) as i64), ((((*(soc_info)).shared_clk_mask) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0, ((if ((i) == ((*(soc_info)).src_clk_idx)) { (1 as i32) } else { (0 as i32) })) != 0, (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)), (((&raw mut (applied_clk_rate))) as *mut u64));
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_set_clk_rate_level\0".as_ptr()) as *const u8), (2821 as i32), ((b"dev name = %s clk_name = %s idx = %d apply_level = %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), i, cam_soc_util_get_string_from_level(apply_level_high));
 };
}
 };
                    if (*(soc_info)).cam_cx_ipeak_enable {
                        cam_cx_ipeak_update_vote_cx_ipeak(soc_info, (0 as i32));
                    }
                    break '__kf_loop_1;
                }
                if ((i) == ((*(soc_info)).src_clk_idx)) {
                    ((*(soc_info)).applied_src_clk_rates).sw_client = applied_clk_rate;
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2835
unsafe extern "C" fn cam_soc_util_get_dt_gpio_req_tbl(mut of_node: *mut device_node, mut gconf: *mut cam_soc_gpio_data, mut gpio_array: *mut u16, mut gpio_array_size: u16) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut count: u32 = 0 as u32;
    let mut val_array: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_val_array: {
        '__lbl_free_gpio_req_tbl: {
            rc = (0 as i32);
            i = (0 as i32);
            count = (0 as u32);
            val_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            if (!(!(of_get_property(((of_node) as *const device_node), ((b"gpio-req-tbl-num\0".as_ptr()) as *const u8), (((((&raw mut (count))) as *mut u32)) as *mut i32))).is_null())) {
                return (0 as i32);
            }
            { let __old = count; let __nv = { let __b: u32 = (((4u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; count = __nv; __nv };
            if (!((count) != 0)) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2848 as i32), ((b"gpio-req-tbl-num 0\0".as_ptr()) as *const u8));
 };
                return (0 as i32);
            }
            val_array = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((count) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2852 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((count) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((count) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut u32);
            if (!(!(val_array).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(gconf)).cam_gpio_req_tbl = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((count) as u64)).wrapping_mul((24u64))), (3264 as u32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2857 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((24u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof(((((count) as u64)).wrapping_mul((24u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } }) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kvmalloc_array_node_noprof(((count) as u64), (24u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kvmalloc_array_node_noprof(((count) as u64), (24u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } } })) as *mut gpio);
            if (!(!((*(gconf)).cam_gpio_req_tbl).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_free_val_array;
            }
            (*(gconf)).cam_gpio_req_tbl_size = ((count) as u8);
            rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"gpio-req-tbl-num\0".as_ptr()) as *const u8), val_array, ((count) as u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2868 as i32), ((b"failed in reading gpio-req-tbl-num, rc = %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_req_tbl;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
                    if (((*(val_array).wrapping_offset((i) as isize))) >= (((gpio_array_size) as u32))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2875 as i32), ((b"gpio req tbl index %d invalid\0".as_ptr()) as *const u8), (*(val_array).wrapping_offset((i) as isize)));
 };
                        break '__lbl_free_gpio_req_tbl;
                    }
                    ((*((*(gconf)).cam_gpio_req_tbl).wrapping_offset((i) as isize))).gpio = (((*(gpio_array).wrapping_offset(((*(val_array).wrapping_offset((i) as isize))) as isize))) as u32);
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2880 as i32), ((b"cam_gpio_req_tbl[%d].gpio = %d\0".as_ptr()) as *const u8), i, ((*((*(gconf)).cam_gpio_req_tbl).wrapping_offset((i) as isize))).gpio);
 };
}
 };
                }
            }
            rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"gpio-req-tbl-flags\0".as_ptr()) as *const u8), val_array, ((count) as u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2886 as i32), ((b"Failed in gpio-req-tbl-flags, rc %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_free_gpio_req_tbl;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (count))) { break '__kf_loop_2; }
                    ((*((*(gconf)).cam_gpio_req_tbl).wrapping_offset((i) as isize))).flags = (((*(val_array).wrapping_offset((i) as isize))) as u64);
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2893 as i32), ((b"cam_gpio_req_tbl[%d].flags = %ld\0".as_ptr()) as *const u8), i, ((*((*(gconf)).cam_gpio_req_tbl).wrapping_offset((i) as isize))).flags);
 };
}
 };
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (count))) { break '__kf_loop_3; }
                    rc = of_property_read_string_index(((of_node) as *const device_node), ((b"gpio-req-tbl-label\0".as_ptr()) as *const u8), i, (((&raw mut ((*((*(gconf)).cam_gpio_req_tbl).wrapping_offset((i) as isize))).label)) as *mut *const u8));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2901 as i32), ((b"Failed rc %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_free_gpio_req_tbl;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8), (2905 as i32), ((b"cam_gpio_req_tbl[%d].label = %s\0".as_ptr()) as *const u8), i, ((*((*(gconf)).cam_gpio_req_tbl).wrapping_offset((i) as isize))).label);
 };
}
 };
                }
            }
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((val_array) as *const core::ffi::c_void)); } } else { { kvfree(((val_array) as *const core::ffi::c_void)); } });
            return rc;
        } // label: free_gpio_req_tbl
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(gconf)).cam_gpio_req_tbl) as *const core::ffi::c_void)); } } else { { kvfree((((*(gconf)).cam_gpio_req_tbl) as *const core::ffi::c_void)); } });
    } // label: free_val_array
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((val_array) as *const core::ffi::c_void)); } } else { { kvfree(((val_array) as *const core::ffi::c_void)); } });
    (*(gconf)).cam_gpio_req_tbl_size = (0 as u8);
    return rc;
    0 as i32
}

// source line 2921
unsafe extern "C" fn cam_soc_util_get_gpio_info(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut gpio_array: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut gpio_array_size: i16 = 0 as i16;
    let mut gconf: *mut cam_soc_gpio_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_gpio_data);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        '__lbl_free_gpio_array: {
            '__lbl_free_gpio_conf: {
                rc = (0 as i32);
                i = (0 as i32);
                gpio_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
                gpio_array_size = (0 as i16);
                gconf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_gpio_data);
                of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
                if (((!(!(soc_info).is_null()))) || ((!(!((*(soc_info)).dev).is_null())))) {
                    return ((22 as i32)).wrapping_neg();
                }
                of_node = (*((*(soc_info)).dev)).of_node;
                if (!(!(of_node).is_null())) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_gpio_info\0".as_ptr()) as *const u8), (2936 as i32), ((b"Invalid param of_node\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                gpio_array_size = cam_get_gpio_counts(soc_info);
                if ((((gpio_array_size) as i32)) <= ((0 as i32))) {
                    return (0 as i32);
                }
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_gpio_info\0".as_ptr()) as *const u8), (2945 as i32), ((b"gpio count %d\0".as_ptr()) as *const u8), ((gpio_array_size) as i32));
 };
}
 };
                gpio_array = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((gpio_array_size) as u64)).wrapping_mul((2u64))), (3264 as u32), ((b"cam_soc_util_get_gpio_info\0".as_ptr()) as *const u8), (2947 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((gpio_array_size) as u64)).wrapping_mul((2u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((gpio_array_size) as u64)).wrapping_mul((2u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof(((gpio_array_size) as u64), (2u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof(((gpio_array_size) as u64), (2u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut u16);
                if (!(!(gpio_array).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((gpio_array_size) as i32)))) { break '__kf_loop_1; }
                        (*(gpio_array).wrapping_offset((i) as isize)) = cam_get_named_gpio(soc_info, i);
                        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_gpio_info\0".as_ptr()) as *const u8), (2955 as i32), ((b"gpio_array[%d] = %d\0".as_ptr()) as *const u8), i, (((*(gpio_array).wrapping_offset((i) as isize))) as i32));
 };
}
 };
                    }
                }
                gconf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (3264 as u32), ((b"cam_soc_util_get_gpio_info\0".as_ptr()) as *const u8), (2958 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_soc_gpio_data);
                if (!(!(gconf).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_array;
                }
                rc = cam_soc_util_get_dt_gpio_req_tbl(of_node, gconf, gpio_array, ((gpio_array_size) as u16));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_gpio_info\0".as_ptr()) as *const u8), (2967 as i32), ((b"failed in msm_camera_get_dt_gpio_req_tbl\0".as_ptr()) as *const u8));
 };
                    break '__lbl_free_gpio_conf;
                }
                (*(gconf)).cam_gpio_common_tbl = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((gpio_array_size) as u64)).wrapping_mul((24u64))), (3264 as u32), ((b"cam_soc_util_get_gpio_info\0".as_ptr()) as *const u8), (2972 as i32)) } else { { { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = __kvmalloc_node_noprof(((((gpio_array_size) as u64)).wrapping_mul((24u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__5 = __kvmalloc_node_noprof(((((gpio_array_size) as u64)).wrapping_mul((24u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__5 } } }) } else { { { let mut _res__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__8: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__7 = _kvmalloc_array_node_noprof(((gpio_array_size) as u64), (24u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__7 = _kvmalloc_array_node_noprof(((gpio_array_size) as u64), (24u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__7 } } })) as *mut gpio);
                if (!(!((*(gconf)).cam_gpio_common_tbl).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_free_gpio_conf;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((gpio_array_size) as i32)))) { break '__kf_loop_2; }
                        ((*((*(gconf)).cam_gpio_common_tbl).wrapping_offset((i) as isize))).gpio = (((*(gpio_array).wrapping_offset((i) as isize))) as u32);
                    }
                }
                (*(gconf)).cam_gpio_common_tbl_size = ((gpio_array_size) as u8);
                (*(soc_info)).gpio_data = gconf;
                (*((*(soc_info)).gpio_data)).gpio_for_vmrm_purpose = of_property_read_bool(((of_node) as *const device_node), ((b"gpio_for_vmrm_purpose\0".as_ptr()) as *const u8));
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_gpio_info\0".as_ptr()) as *const u8), (2987 as i32), ((b"dev name %s gpio_for_vmrm_purpose %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (((*((*(soc_info)).gpio_data)).gpio_for_vmrm_purpose) as i32));
 };
}
 };
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((gpio_array) as *const core::ffi::c_void)); } } else { { kvfree(((gpio_array) as *const core::ffi::c_void)); } });
                return rc;
            } // label: free_gpio_conf
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((gconf) as *const core::ffi::c_void)); } } else { { kvfree(((gconf) as *const core::ffi::c_void)); } });
        } // label: free_gpio_array
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((gpio_array) as *const core::ffi::c_void)); } } else { { kvfree(((gpio_array) as *const core::ffi::c_void)); } });
    } // label: err
    (*(soc_info)).gpio_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_soc_gpio_data);
    return rc;
    0 as i32
}

// source line 3003
unsafe extern "C" fn cam_soc_util_request_gpio_table(mut soc_info: *mut cam_hw_soc_info, mut gpio_en: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut size: u8 = (0 as u8);
    let mut gpio_conf: *mut cam_soc_gpio_data = (*(soc_info)).gpio_data;
    let mut gpio_tbl: *mut gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gpio);
    if (!(!(gpio_conf).is_null())) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_request_gpio_table\0".as_ptr()) as *const u8), (3014 as i32), ((b"No GPIO entry\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    if (((((*(gpio_conf)).cam_gpio_common_tbl_size) as i32)) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_gpio_table\0".as_ptr()) as *const u8), (3018 as i32), ((b"GPIO table size is invalid\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    size = (*(gpio_conf)).cam_gpio_req_tbl_size;
    gpio_tbl = (*(gpio_conf)).cam_gpio_req_tbl;
    if (*((*(soc_info)).gpio_data)).gpio_for_vmrm_purpose {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_request_gpio_table\0".as_ptr()) as *const u8), (3026 as i32), ((b"dev name %s does not have valid request gpio table\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
}
 };
        return (0 as i32);
    }
    if (((!(!(gpio_tbl).is_null()))) || ((!((size) != 0)))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_gpio_table\0".as_ptr()) as *const u8), (3032 as i32), ((b"Invalid gpio_tbl %pK / size %d\0".as_ptr()) as *const u8), gpio_tbl, ((size) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((size) as i32)))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_request_gpio_table\0".as_ptr()) as *const u8), (3037 as i32), ((b"i=%d, gpio=%d dir=%ld\0".as_ptr()) as *const u8), i, ((*(gpio_tbl).wrapping_offset((i) as isize))).gpio, ((*(gpio_tbl).wrapping_offset((i) as isize))).flags);
 };
}
 };
        }
    }
    if gpio_en {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((size) as i32)))) { break '__kf_loop_2; }
                rc = gpio_request_one(((*(gpio_tbl).wrapping_offset((i) as isize))).gpio, ((*(gpio_tbl).wrapping_offset((i) as isize))).flags, ((*(gpio_tbl).wrapping_offset((i) as isize))).label);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_gpio_table\0".as_ptr()) as *const u8), (3050 as i32), ((b"gpio %d:%s request fails\0".as_ptr()) as *const u8), ((*(gpio_tbl).wrapping_offset((i) as isize))).gpio, ((*(gpio_tbl).wrapping_offset((i) as isize))).label);
 };
                }
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((size) as i32)))) { break '__kf_loop_3; }
                gpio_free(((*(gpio_tbl).wrapping_offset((i) as isize))).gpio);
            }
        }
    }
    return rc;
}

// source line 3061
unsafe extern "C" fn cam_soc_util_get_dt_regulator_info(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (((!(!(soc_info).is_null()))) || ((!(!((*(soc_info)).dev).is_null())))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3068 as i32), ((b"Invalid parameters\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    of_node = (*((*(soc_info)).dev)).of_node;
    (*(soc_info)).num_rgltr = (0 as u32);
    count = of_property_count_strings(((of_node) as *const device_node), ((b"regulator-names\0".as_ptr()) as *const u8));
    if ((count) != (((22 as i32)).wrapping_neg())) {
        if ((count) <= ((0 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3078 as i32), ((b"no regulators found\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(soc_info)).num_rgltr = ((count) as u32);
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3085 as i32), ((b"No regulators node found\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    if (((*(soc_info)).num_rgltr) > ((((10 as i32)) as u32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3091 as i32), ((b"Invalid regulator count:%d\0".as_ptr()) as *const u8), (*(soc_info)).num_rgltr);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_1; }
            rc = of_property_read_string_index(((of_node) as *const device_node), ((b"regulator-names\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3099 as i32), ((b"rgltr_name[%d] = %s\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3101 as i32), ((b"no regulator resource at cnt=%d\0".as_ptr()) as *const u8), i);
 };
                return ((19 as i32)).wrapping_neg();
            }
        }
    }
    if (!(of_property_read_bool(((of_node) as *const device_node), ((b"rgltr-cntrl-support\0".as_ptr()) as *const u8)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3107 as i32), ((b"No regulator control parameter defined\0".as_ptr()) as *const u8));
 };
}
 };
        (*(soc_info)).rgltr_ctrl_support = (0 as u32);
        return (0 as i32);
    }
    (*(soc_info)).rgltr_ctrl_support = (((1 as i32)) as u32);
    rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"rgltr-min-voltage\0".as_ptr()) as *const u8), (((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32), (((*(soc_info)).num_rgltr) as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3117 as i32), ((b"No minimum volatage value found, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"rgltr-max-voltage\0".as_ptr()) as *const u8), (((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32), (((*(soc_info)).num_rgltr) as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3124 as i32), ((b"No maximum volatage value found, rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"rgltr-load-current\0".as_ptr()) as *const u8), (((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32), (((*(soc_info)).num_rgltr) as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_regulator_info\0".as_ptr()) as *const u8), (3131 as i32), ((b"No Load curent found rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 3143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_dt_properties(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut count: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (((!(!(soc_info).is_null()))) || ((!(!((*(soc_info)).dev).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    of_node = (*((*(soc_info)).dev)).of_node;
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(soc_info)).index)) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3159 as i32), ((b"device %s failed to read cell-index\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
        return rc;
    }
    count = of_property_count_strings(((of_node) as *const device_node), ((b"reg-names\0".as_ptr()) as *const u8));
    if ((count) <= ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3166 as i32), ((b"no reg-names found for: %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
}
 };
        count = (0 as i32);
    }
    (*(soc_info)).num_mem_block = ((count) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_mem_block))) { break '__kf_loop_1; }
            rc = of_property_read_string_index(((of_node) as *const device_node), ((b"reg-names\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3175 as i32), ((b"failed to read reg-names at %d\0".as_ptr()) as *const u8), i);
 };
                return rc;
            }
            (*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset((i) as isize)) = platform_get_resource_byname((*(soc_info)).pdev, (((512 as i32)) as u32), (*((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            if (!(!((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset((i) as isize))).is_null())) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3184 as i32), ((b"no mem resource by name %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                rc = ((19 as i32)).wrapping_neg();
                return rc;
            }
        }
    }
    rc = of_property_read_string(((of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (((&raw mut (*(soc_info)).label_name)) as *mut *const u8));
    if (rc) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3192 as i32), ((b"Label is not available in the node: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
    }
    if (((*(soc_info)).num_mem_block) > ((0 as u32))) {
        rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"reg-cam-base\0".as_ptr()) as *const u8), (((&raw mut (*(soc_info)).mem_block_cam_base)) as *mut u32), (((*(soc_info)).num_mem_block) as u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3198 as i32), ((b"Error reading register offsets\0".as_ptr()) as *const u8));
 };
            return rc;
        }
    }
    count = of_property_count_strings(((of_node) as *const device_node), ((b"interrupt-names\0".as_ptr()) as *const u8));
    if ((count) <= ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3205 as i32), ((b"No interrupt line present for: %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
}
 };
        (*(soc_info)).irq_count = (0 as u32);
    } else {
        if ((count) > ((2 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3211 as i32), ((b"Number of interrupt: %d exceeds maximum allowable interrupts: %d\0".as_ptr()) as *const u8), count, (2 as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(soc_info)).irq_count = ((count) as u32);
        rc = cam_compat_util_get_irq(soc_info);
        if ((rc) == ((22 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3219 as i32), ((b"failed to read interrupt name at %d\0".as_ptr()) as *const u8), i);
 };
            return rc;
        }
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3224 as i32), ((b"get irq resource failed: %d for: %s\0".as_ptr()) as *const u8), rc, (*(soc_info)).dev_name);
 };
            return rc;
        }
    }
    rc = of_property_read_string_index(((of_node) as *const device_node), ((b"compatible\0".as_ptr()) as *const u8), (0 as i32), (((&raw mut (*(soc_info)).compatible)) as *mut *const u8));
    if (rc) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3245 as i32), ((b"No compatible string present for: %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
}
 };
    }
    (*(soc_info)).is_nrt_dev = ((0 as i32)) != 0;
    if of_property_read_bool(((of_node) as *const device_node), ((b"nrt-device\0".as_ptr()) as *const u8)) {
        (*(soc_info)).is_nrt_dev = ((1 as i32)) != 0;
    }
    (*(soc_info)).is_crmb_clk = ((0 as i32)) != 0;
    if of_property_read_bool(((of_node) as *const device_node), ((b"cam-crmb-clk\0".as_ptr()) as *const u8)) {
        (*(soc_info)).is_crmb_clk = ((1 as i32)) != 0;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_get_dt_properties\0".as_ptr()) as *const u8), (3256 as i32), ((b"Dev %s, nrt_dev: %d is_crmb_clk: %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (((*(soc_info)).is_nrt_dev) as i32), (((*(soc_info)).is_crmb_clk) as i32));
 };
}
 };
    rc = cam_soc_util_get_dt_regulator_info(soc_info);
    if (rc) != 0 {
        return rc;
    }
    rc = cam_soc_util_get_dt_clk_info(soc_info);
    if (rc) != 0 {
        return rc;
    }
    rc = cam_soc_util_get_gpio_info(soc_info);
    if (rc) != 0 {
        return rc;
    }
    if !(of_find_property(((of_node) as *const device_node), ((b"qcom,cam-cx-ipeak\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        rc = cam_cx_ipeak_register_cx_ipeak(soc_info);
    }
    return rc;
}

// source line 3305
unsafe extern "C" fn cam_soc_util_get_regulator(mut dev: *mut device, mut reg: *mut *mut regulator, mut rgltr_name: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    (*(reg)) = cam_wrapper_regulator_get(dev, rgltr_name);
    if IS_ERR_OR_NULL((((*(reg))) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err((((*(reg))) as *const core::ffi::c_void))) as i32);
        rc = (if (rc) != 0 { rc } else { ((22 as i32)).wrapping_neg() });
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_regulator\0".as_ptr()) as *const u8), (3313 as i32), ((b"Regulator %s get failed %d\0".as_ptr()) as *const u8), rgltr_name, rc);
 };
        (*(reg)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    }
    return rc;
}

// source line 3319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_regulator_disable(mut rgltr: *mut regulator, mut rgltr_name: *const u8, mut rgltr_min_volt: u32, mut rgltr_max_volt: u32, mut rgltr_op_mode: u32, mut rgltr_delay_ms: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(rgltr).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulator_disable\0".as_ptr()) as *const u8), (3327 as i32), ((b"Invalid NULL parameter\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_wrapper_regulator_is_enabled(rgltr, rgltr_name);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulator_disable\0".as_ptr()) as *const u8), (3333 as i32), ((b"%s regulator_is_enabled failed\0".as_ptr()) as *const u8), rgltr_name);
 };
        return rc;
    } else {
        if ((rc) == ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_regulator_disable\0".as_ptr()) as *const u8), (3336 as i32), ((b"%s regulator already disabled\0".as_ptr()) as *const u8), rgltr_name);
 };
}
 };
            return rc;
        }
    }
    rc = cam_wrapper_regulator_disable(rgltr, rgltr_name);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulator_disable\0".as_ptr()) as *const u8), (3342 as i32), ((b"%s regulator disable failed\0".as_ptr()) as *const u8), rgltr_name);
 };
        return rc;
    }
    if ((rgltr_delay_ms) > ((((20 as i32)) as u32))) {
        msleep(rgltr_delay_ms);
    } else {
        if (rgltr_delay_ms) != 0 {
            usleep_range(((((rgltr_delay_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((rgltr_delay_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((1000 as i32)) as u32)))) as u64));
        }
    }
    if ((cam_wrapper_regulator_count_voltages(rgltr, rgltr_name)) > ((0 as i32))) {
        cam_wrapper_regulator_set_load(rgltr, (0 as i32), rgltr_name);
        cam_wrapper_regulator_set_voltage(rgltr, (0 as i32), ((rgltr_max_volt) as i32), rgltr_name);
    }
    return rc;
}

// source line 3360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_regulator_enable(mut rgltr: *mut regulator, mut name: *const u8) -> i32 {
    return cam_wrapper_regulator_is_enabled(rgltr, name);
}

// source line 3365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_regulator_enable(mut rgltr: *mut regulator, mut rgltr_name: *const u8, mut rgltr_min_volt: u32, mut rgltr_max_volt: u32, mut rgltr_op_mode: u32, mut rgltr_delay: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(rgltr).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulator_enable\0".as_ptr()) as *const u8), (3373 as i32), ((b"Invalid NULL parameter\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((cam_wrapper_regulator_count_voltages(rgltr, rgltr_name)) > ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_regulator_enable\0".as_ptr()) as *const u8), (3379 as i32), ((b"[%s] voltage min=%d, max=%d\0".as_ptr()) as *const u8), rgltr_name, rgltr_min_volt, rgltr_max_volt);
 };
}
 };
        rc = cam_wrapper_regulator_set_voltage(rgltr, ((rgltr_min_volt) as i32), ((rgltr_max_volt) as i32), rgltr_name);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulator_enable\0".as_ptr()) as *const u8), (3384 as i32), ((b"%s set voltage failed\0".as_ptr()) as *const u8), rgltr_name);
 };
            return rc;
        }
        rc = cam_wrapper_regulator_set_load(rgltr, ((rgltr_op_mode) as i32), rgltr_name);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulator_enable\0".as_ptr()) as *const u8), (3391 as i32), ((b"%s set optimum mode failed\0".as_ptr()) as *const u8), rgltr_name);
 };
            return rc;
        }
    }
    rc = cam_wrapper_regulator_enable(rgltr, rgltr_name);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulator_enable\0".as_ptr()) as *const u8), (3398 as i32), ((b"%s regulator_enable failed\0".as_ptr()) as *const u8), rgltr_name);
 };
        return rc;
    }
    if ((rgltr_delay) > ((((20 as i32)) as u32))) {
        msleep(rgltr_delay);
    } else {
        if (rgltr_delay) != 0 {
            usleep_range(((((rgltr_delay).wrapping_mul((((1000 as i32)) as u32)))) as u64), ((((((rgltr_delay).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((1000 as i32)) as u32)))) as u64));
        }
    }
    return rc;
}

// source line 3411
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_select_pinctrl_state(mut soc_info: *mut cam_hw_soc_info, mut pctrl_idx: i32, mut active: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pctrl_info: *mut cam_soc_pinctrl_info = (((&raw mut (*(soc_info)).pinctrl_info)) as *mut cam_soc_pinctrl_info);
    if ((pctrl_idx) >= ((2 as i32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_select_pinctrl_state\0".as_ptr()) as *const u8), (3420 as i32), ((b"Invalid Map idx: %d max supported: %d\0".as_ptr()) as *const u8), pctrl_idx, (2 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((!(((*((((&raw mut (*(pctrl_info)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((pctrl_idx) as isize))).gpio_state_active).is_null()) && ((((active) as i32)) != 0))) && ((!(((*((((&raw mut (*(pctrl_info)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((pctrl_idx) as isize))).is_active)))) {
        rc = pinctrl_select_state((*(pctrl_info)).pinctrl, ((*((((&raw mut (*(pctrl_info)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((pctrl_idx) as isize))).gpio_state_active);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_select_pinctrl_state\0".as_ptr()) as *const u8), (3432 as i32), ((b"Pinctrl active state transition failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
        } else {
            ((*((((&raw mut (*(pctrl_info)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((pctrl_idx) as isize))).is_active = ((1 as i32)) != 0;
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_select_pinctrl_state\0".as_ptr()) as *const u8), (3436 as i32), ((b"Pctrl_idx: %d is in active state\0".as_ptr()) as *const u8), pctrl_idx);
 };
}
 };
        }
    }
    if ((((!(((*((((&raw mut (*(pctrl_info)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((pctrl_idx) as isize))).gpio_state_suspend).is_null()) && ((!(active))))) && ((((((*((((&raw mut (*(pctrl_info)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((pctrl_idx) as isize))).is_active) as i32)) != 0)) {
        rc = pinctrl_select_state((*(pctrl_info)).pinctrl, ((*((((&raw mut (*(pctrl_info)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((pctrl_idx) as isize))).gpio_state_suspend);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_select_pinctrl_state\0".as_ptr()) as *const u8), (3448 as i32), ((b"Pinctrl suspend state transition failed: rc: %d\0".as_ptr()) as *const u8), rc);
 };
        } else {
            ((*((((&raw mut (*(pctrl_info)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((pctrl_idx) as isize))).is_active = ((0 as i32)) != 0;
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_select_pinctrl_state\0".as_ptr()) as *const u8), (3452 as i32), ((b"Pctrl_idx: %d is in suspend state\0".as_ptr()) as *const u8), pctrl_idx);
 };
}
 };
        }
    }
    return rc;
}

// source line 3459
unsafe extern "C" fn cam_soc_util_request_pinctrl(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut device_pctrl: *mut cam_soc_pinctrl_info = (((&raw mut (*(soc_info)).pinctrl_info)) as *mut cam_soc_pinctrl_info);
    let mut dev: *mut device = (*(soc_info)).dev;
    let mut of_node: *mut device_node = (*(dev)).of_node;
    let mut i: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut idx: u32 = 0 as u32;
    let mut pctrl_active: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut pctrl_suspend: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut num_of_map_idx: i32 = (0 as i32);
    let mut num_of_string: i32 = (0 as i32);
    (*(device_pctrl)).pinctrl = devm_pinctrl_get(dev);
    if IS_ERR_OR_NULL((((*(device_pctrl)).pinctrl) as *const core::ffi::c_void)) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3476 as i32), ((b"Pinctrl not available\0".as_ptr()) as *const u8));
 };
}
 };
        (*(device_pctrl)).pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
        return (0 as i32);
    }
    num_of_map_idx = of_property_count_u32_elems(((of_node) as *const device_node), ((b"pctrl-idx-mapping\0".as_ptr()) as *const u8));
    if ((num_of_map_idx) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3485 as i32), ((b"Reading pctrl-idx-mapping failed\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    num_of_string = of_property_count_strings(((of_node) as *const device_node), ((b"pctrl-map-names\0".as_ptr()) as *const u8));
    if ((num_of_string) <= ((0 as i32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3493 as i32), ((b"no pinctrl-mapping found for: %s\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
 };
        (*(device_pctrl)).pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
        return ((22 as i32)).wrapping_neg();
    }
    if ((num_of_map_idx) != (num_of_string)) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3501 as i32), ((b"Incorrect inputs mapping-idx count: %d mapping-names: %d\0".as_ptr()) as *const u8), num_of_map_idx, num_of_string);
 };
        (*(device_pctrl)).pinctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl);
        return ((22 as i32)).wrapping_neg();
    }
    if ((num_of_map_idx) > ((2 as i32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3508 as i32), ((b"Invalid mapping %u max supported: %d\0".as_ptr()) as *const u8), num_of_map_idx, (2 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_of_map_idx) as u32)))) { break '__kf_loop_1; }
            of_property_read_u32_index(((of_node) as *const device_node), ((b"pctrl-idx-mapping\0".as_ptr()) as *const u8), i, (((&raw mut (idx))) as *mut u32));
            if ((idx) >= ((((2 as i32)) as u32))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3518 as i32), ((b"Invalid Index: %d max supported: %d\0".as_ptr()) as *const u8), idx, (2 as i32));
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = of_property_read_string_index(((of_node) as *const device_node), ((b"pctrl-map-names\0".as_ptr()) as *const u8), ((i) as i32), (((&raw mut (name))) as *mut *const u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3526 as i32), ((b"failed to read pinctrl-mapping at %d\0".as_ptr()) as *const u8), i);
 };
                return rc;
            }
            snprintf((((&raw mut (pctrl_active))) as *mut u8), (50u64), ((b"%s%s\0".as_ptr()) as *const u8), name, ((b"_active\0".as_ptr()) as *mut u8));
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3533 as i32), ((b"pctrl_active at index: %d name: %s\0".as_ptr()) as *const u8), i, (((&raw mut (pctrl_active))) as *mut u8));
 };
}
 };
            snprintf((((&raw mut (pctrl_suspend))) as *mut u8), (50u64), ((b"%s%s\0".as_ptr()) as *const u8), name, ((b"_suspend\0".as_ptr()) as *mut u8));
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3537 as i32), ((b"pctrl_suspend at index: %d name: %s\0".as_ptr()) as *const u8), i, (((&raw mut (pctrl_suspend))) as *mut u8));
 };
}
 };
            ((*((((&raw mut (*(device_pctrl)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((idx) as isize))).gpio_state_active = pinctrl_lookup_state((*(device_pctrl)).pinctrl, (((((&raw mut (pctrl_active))) as *mut u8)) as *const u8));
            if IS_ERR_OR_NULL(((((*((((&raw mut (*(device_pctrl)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((idx) as isize))).gpio_state_active) as *const core::ffi::c_void)) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3545 as i32), ((b"Failed to get the active state pinctrl handle\0".as_ptr()) as *const u8));
 };
                ((*((((&raw mut (*(device_pctrl)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((idx) as isize))).gpio_state_active = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
                return ((22 as i32)).wrapping_neg();
            }
            ((*((((&raw mut (*(device_pctrl)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((idx) as isize))).gpio_state_suspend = pinctrl_lookup_state((*(device_pctrl)).pinctrl, (((((&raw mut (pctrl_suspend))) as *mut u8)) as *const u8));
            if IS_ERR_OR_NULL(((((*((((&raw mut (*(device_pctrl)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((idx) as isize))).gpio_state_suspend) as *const core::ffi::c_void)) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_pinctrl\0".as_ptr()) as *const u8), (3556 as i32), ((b"Failed to get the active state pinctrl handle\0".as_ptr()) as *const u8));
 };
                ((*((((&raw mut (*(device_pctrl)).pctrl_state)) as *mut cam_soc_pinctrl_state)).wrapping_offset((idx) as isize))).gpio_state_suspend = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pinctrl_state);
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 3565
unsafe extern "C" fn cam_soc_util_release_pinctrl(mut soc_info: *mut cam_hw_soc_info) {
    if !(((*(soc_info)).pinctrl_info).pinctrl).is_null() {
        devm_pinctrl_put(((*(soc_info)).pinctrl_info).pinctrl);
    }
}

// source line 3571
unsafe extern "C" fn cam_soc_util_regulator_disable_default(mut soc_info: *mut cam_hw_soc_info) {
    let mut j: i32 = (0 as i32);
    let mut num_rgltr: u32 = (*(soc_info)).num_rgltr;
    {
        j = ((((num_rgltr).wrapping_sub((((1 as i32)) as u32)))) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
            if !(((j) >= ((0 as i32)))) { break '__kf_loop_1; }
            if (((*(soc_info)).rgltr_ctrl_support) == ((((1 as i32)) as u32))) {
                cam_soc_util_regulator_disable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_delay)) as *mut u32)).wrapping_offset((j) as isize)));
            } else {
                if !((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize))).is_null() {
                    cam_wrapper_regulator_disable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)));
                }
            }
        }
    }
}

// source line 3593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_reset_control(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut num_reset: u32 = (*(soc_info)).num_reset;
    if ((num_reset) <= ((0 as u32))) {
        return (0 as i32);
    }
    if ((num_reset) > ((((8 as i32)) as u32))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reset_control\0".as_ptr()) as *const u8), (3605 as i32), ((b"%s has invalid reset resource number %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, num_reset);
 };
        return ((22 as i32)).wrapping_neg();
    }
    reset_control_assert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((0 as i32)) as isize)));
    reset_control_assert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((1 as i32)) as isize)));
    reset_control_assert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((2 as i32)) as isize)));
    reset_control_assert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((3 as i32)) as isize)));
    usleep_range((((1 as i32)) as u64), (((2 as i32)) as u64));
    reset_control_deassert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((0 as i32)) as isize)));
    reset_control_deassert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((1 as i32)) as isize)));
    reset_control_assert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((4 as i32)) as isize)));
    reset_control_assert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((5 as i32)) as isize)));
    usleep_range((((1 as i32)) as u64), (((2 as i32)) as u64));
    reset_control_deassert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((1 as i32)) as isize)));
    reset_control_deassert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((5 as i32)) as isize)));
    reset_control_deassert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((4 as i32)) as isize)));
    reset_control_assert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((6 as i32)) as isize)));
    reset_control_assert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((7 as i32)) as isize)));
    usleep_range((((1 as i32)) as u64), (((2 as i32)) as u64));
    reset_control_deassert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((0 as i32)) as isize)));
    reset_control_deassert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((7 as i32)) as isize)));
    reset_control_deassert((*((((&raw mut (*(soc_info)).resets)) as *mut *mut reset_control)).wrapping_offset(((6 as i32)) as isize)));
    return rc;
}

// source line 3636
unsafe extern "C" fn cam_soc_util_regulator_enable_default(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut num_rgltr: u32 = 0 as u32;
    '__lbl_disable_rgltr: {
        j = (0 as i32);
        rc = (0 as i32);
        num_rgltr = (*(soc_info)).num_rgltr;
        if ((num_rgltr) > ((((10 as i32)) as u32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulator_enable_default\0".as_ptr()) as *const u8), (3645 as i32), ((b"%s has invalid regulator number %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, num_rgltr);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((((j) as u32)) < (num_rgltr))) { break '__kf_loop_1; }
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_regulator_enable_default\0".as_ptr()) as *const u8), (3651 as i32), ((b"[%s] : start regulator %s enable, rgltr_ctrl_support %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), (*(soc_info)).rgltr_ctrl_support);
 };
}
 };
                if (((*(soc_info)).rgltr_ctrl_support) == ((((1 as i32)) as u32))) {
                    rc = cam_soc_util_regulator_enable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_delay)) as *mut u32)).wrapping_offset((j) as isize)));
                } else {
                    if !((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize))).is_null() {
                        rc = cam_wrapper_regulator_enable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)));
                    }
                }
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulator_enable_default\0".as_ptr()) as *const u8), (3667 as i32), ((b"%s enable failed\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)));
 };
                    break '__lbl_disable_rgltr;
                }
            }
        }
        return rc;
    } // label: disable_rgltr
    {
        { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
            if !(((j) >= ((0 as i32)))) { break '__kf_loop_2; }
            if (((*(soc_info)).rgltr_ctrl_support) == ((((1 as i32)) as u32))) {
                cam_soc_util_regulator_disable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_min_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_max_volt)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_op_mode)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_delay)) as *mut u32)).wrapping_offset((j) as isize)));
            } else {
                if !((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize))).is_null() {
                    cam_wrapper_regulator_disable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)));
                }
            }
        }
    }
    return rc;
    0 as i32
}

// source line 3693
unsafe extern "C" fn cam_soc_util_is_presil_address_space(mut mem_block_start: u64) -> bool {
    if ((((mem_block_start) >= ((((134217728 as i32)) as u64)))) && (((mem_block_start) < ((((150994944 as i32)) as u64))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_mem_base(mut mem_block_start: u64, mut mem_block_size: u64, mut mem_block_name: *const u8, mut reserve_mem: u32) -> *mut core::ffi::c_void {
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (reserve_mem) != 0 {
        if (!(!(__request_region((((&raw mut (iomem_resource))) as *mut resource), mem_block_start, mem_block_size, mem_block_name, (0 as i32))).is_null())) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_mem_base\0".as_ptr()) as *const u8), (3716 as i32), ((b"Error Mem region request Failed:%s\0".as_ptr()) as *const u8), mem_block_name);
 };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    }
    mem_base = __ioremap_prot(mem_block_start, mem_block_size, { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
    if (!(!(mem_base).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_get_mem_base\0".as_ptr()) as *const u8), (3724 as i32), ((b"get mem base failed\0".as_ptr()) as *const u8));
 };
    }
    return mem_base;
}

// source line 3730
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_request_irq(mut dev: *mut device, mut irq_line_start: u32, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut irqflags: u64, mut irq_name: *const u8, mut irq_data: *mut core::ffi::c_void, mut mem_block_start: u64) -> i32 {
    let mut rc: i32 = devm_request_irq(dev, irq_line_start, handler, (((1 as i32)) as u64), irq_name, irq_data);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_irq\0".as_ptr()) as *const u8), (3747 as i32), ((b"irq request fail rc %d\0".as_ptr()) as *const u8), rc);
 };
        return ((16 as i32)).wrapping_neg();
    }
    disable_irq(irq_line_start);
    return rc;
}

// source line 3843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_request_platform_resource(mut soc_info: *mut cam_hw_soc_info, mut handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut irq_data: *mut *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut clk_regulator_needed: bool = false;
    let mut min_level: u32 = 0 as u32;
    '__lbl_unmap_base: {
        '__lbl_put_regulator: {
            '__lbl_put_irq: {
                '__lbl_put_clk: {
                    i = (0 as i32);
                    rc = (0 as i32);
                    clk_regulator_needed = ((1 as i32)) != 0;
                    if (((!(!(soc_info).is_null()))) || ((!(!((*(soc_info)).dev).is_null())))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3851 as i32), ((b"Invalid parameters\0".as_ptr()) as *const u8));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if core::hint::unlikely((((*(soc_info)).irq_count) > ((((2 as i32)) as u32)))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3857 as i32), ((b"Invalid irq count: %u Max IRQ per device: %d\0".as_ptr()) as *const u8), (*(soc_info)).irq_count, (2 as i32));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    if cam_vmrm_proxy_clk_rgl_voting_enable() {
                        clk_regulator_needed = ((0 as i32)) != 0;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(soc_info)).num_mem_block))) { break '__kf_loop_1; }
                            ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).mem_base = cam_soc_util_get_mem_base((*((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset((i) as isize)))).start, resource_size((((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset((i) as isize))) as *const resource)), (*((((&raw mut (*(soc_info)).mem_block_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*(soc_info)).reserve_mem);
                            if (!(!(((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).mem_base).is_null())) {
                                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3873 as i32), ((b"i= %d base NULL\0".as_ptr()) as *const u8), i);
 };
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_unmap_base;
                            }
                            ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).mem_cam_base = (*((((&raw mut (*(soc_info)).mem_block_cam_base)) as *mut u32)).wrapping_offset((i) as isize));
                            ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).size = resource_size((((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset((i) as isize))) as *const resource));
                            { let __lp = ((&raw mut (*(soc_info)).num_reg_map)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        }
                    }
                    if clk_regulator_needed {
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_2; }
                                if (((*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
                                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3889 as i32), ((b"can't find regulator name\0".as_ptr()) as *const u8));
 };
                                    break '__lbl_put_regulator;
                                }
                                rc = cam_soc_util_get_regulator((*(soc_info)).dev, (((((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *mut *mut regulator), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                                if (rc) != 0 {
                                    break '__lbl_put_regulator;
                                }
                            }
                        }
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_3; }
                            rc = cam_soc_util_request_irq((*(soc_info)).dev, (((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32), handler, (((1 as i32)) as u64), (*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*(irq_data).wrapping_offset((i) as isize)), (*((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset(((0 as i32)) as isize)))).start);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3907 as i32), ((b"irq request fail for irq name: %s dev: %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*(soc_info)).dev_name);
 };
                                rc = ((16 as i32)).wrapping_neg();
                                break '__lbl_put_irq;
                            }
                            (*((((&raw mut (*(soc_info)).irq_data)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = (*(irq_data).wrapping_offset((i) as isize));
                        }
                    }
                    if clk_regulator_needed {
                        {
                            i = (0 as i32);
                            let mut __kf_first_4: bool = true;
                            '__kf_loop_4: loop {
                                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_4; }
                                (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = cam_wrapper_clk_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                                if __kforge_is_err((((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3922 as i32), ((b"get failed for %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                                    rc = ((2 as i32)).wrapping_neg();
                                    break '__lbl_put_clk;
                                } else {
                                    if (!(!((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null())) {
                                        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3927 as i32), ((b"%s handle is NULL skip get\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                                        continue '__kf_loop_4;
                                    }
                                }
                                if ((((*(soc_info)).shared_clk_mask) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                                    min_level = (*(soc_info)).lowest_clk_level;
                                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3938 as i32), ((b"Dev %s, clk %s, id %d register wrapper entry for shared clk\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)));
 };
}
 };
                                    rc = cam_soc_util_clk_wrapper_register_entry((*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)), ((if ((i) == ((*(soc_info)).src_clk_idx)) { (1 as i32) } else { (0 as i32) })) != 0, soc_info, (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((min_level) as isize))) as *mut i32)).wrapping_offset((i) as isize))) as i64), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                                    if (rc) != 0 {
                                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3949 as i32), ((b"Failed in registering shared clk Dev %s id %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)));
 };
                                        cam_wrapper_clk_put((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                                        (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                        break '__lbl_put_clk;
                                    }
                                } else {
                                    if ((i) == ((*(soc_info)).src_clk_idx)) {
                                        rc = cam_soc_util_register_mmrm_client((*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)), (*(soc_info)).is_nrt_dev, soc_info, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (((&raw mut (*(soc_info)).mmrm_handle)) as *mut *mut core::ffi::c_void));
                                        if (rc) != 0 {
                                            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3965 as i32), ((b"Failed in register mmrm client Dev %s clk id %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)));
 };
                                            cam_wrapper_clk_put((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                                            (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                                            break '__lbl_put_clk;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    rc = cam_soc_util_request_pinctrl(soc_info);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3977 as i32), ((b"Failed in requesting Pinctrl, rc: %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_put_clk;
                    }
                    rc = cam_soc_util_request_gpio_table(soc_info, ((1 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_request_platform_resource\0".as_ptr()) as *const u8), (3983 as i32), ((b"Failed in request gpio table, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_put_clk;
                    }
                    if clk_regulator_needed {
                        if (*(soc_info)).clk_control_enable {
                            cam_soc_util_create_clk_lvl_debugfs(soc_info);
                        }
                    }
                    return rc;
                } // label: put_clk
                if clk_regulator_needed {
                    if !((*(soc_info)).mmrm_handle).is_null() {
                        cam_soc_util_unregister_mmrm_client((*(soc_info)).mmrm_handle);
                        (*(soc_info)).mmrm_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    }
                    {
                        i = ((i).wrapping_sub((1 as i32)));
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                            if !(((i) >= ((0 as i32)))) { break '__kf_loop_5; }
                            if !((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null() {
                                if ((((*(soc_info)).shared_clk_mask) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                                    cam_soc_util_clk_wrapper_unregister_entry((*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)), soc_info);
                                }
                                cam_wrapper_clk_put((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                                (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                            }
                        }
                    }
                }
            } // label: put_irq
            if ((i) == (((1 as i32)).wrapping_neg())) {
                i = (((*(soc_info)).irq_count) as i32);
            }
            {
                i = ((i).wrapping_sub((1 as i32)));
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_6; }
                    if (((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) > ((0 as i32))) {
                        disable_irq((((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
                    }
                }
            }
        } // label: put_regulator
        if clk_regulator_needed {
            if ((i) == (((1 as i32)).wrapping_neg())) {
                i = (((*(soc_info)).num_rgltr) as i32);
            }
            {
                i = ((i).wrapping_sub((1 as i32)));
                let mut __kf_first_7: bool = true;
                '__kf_loop_7: loop {
                    if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_7; }
                    if !((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))).is_null() {
                        cam_wrapper_regulator_disable((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                        cam_wrapper_regulator_put((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                        (*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                    }
                }
            }
        }
    } // label: unmap_base
    if ((i) == (((1 as i32)).wrapping_neg())) {
        i = (((*(soc_info)).num_reg_map) as i32);
    }
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_8; }
            if ((*(soc_info)).reserve_mem) != 0 {
                __release_region((((&raw mut (iomem_resource))) as *mut resource), (*((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset((i) as isize)))).start, resource_size((((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset((i) as isize))) as *const resource)));
            }
            iounmap(((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).mem_base) as *mut core::ffi::c_void));
            ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).mem_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).size = (0 as u64);
        }
    }
    return rc;
    0 as i32
}

// source line 4052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_release_platform_resource(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut b_ret: bool = ((0 as i32)) != 0;
    let mut clk_regulator_needed: bool = ((1 as i32)) != 0;
    if (((!(!(soc_info).is_null()))) || ((!(!((*(soc_info)).dev).is_null())))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_release_platform_resource\0".as_ptr()) as *const u8), (4059 as i32), ((b"Invalid parameter\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if cam_vmrm_proxy_clk_rgl_voting_enable() {
        clk_regulator_needed = ((0 as i32)) != 0;
    }
    if clk_regulator_needed {
        if !((*(soc_info)).mmrm_handle).is_null() {
            cam_soc_util_unregister_mmrm_client((*(soc_info)).mmrm_handle);
            (*(soc_info)).mmrm_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        {
            i = (((((*(soc_info)).num_clk).wrapping_sub((((1 as i32)) as u32)))) as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
                if ((((*(soc_info)).shared_clk_mask) & ((((((1 as i32)) << ((i) as u32))) as u32)))) != 0 {
                    cam_soc_util_clk_wrapper_unregister_entry((*((((&raw mut (*(soc_info)).clk_id)) as *mut u32)).wrapping_offset((i) as isize)), soc_info);
                }
                if (!(!((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_release_platform_resource\0".as_ptr()) as *const u8), (4078 as i32), ((b"%s handle is NULL skip put\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                    continue '__kf_loop_1;
                }
                cam_wrapper_clk_put((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            }
        }
        {
            i = (((((*(soc_info)).num_rgltr).wrapping_sub((((1 as i32)) as u32)))) as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                if !((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))).is_null() {
                    cam_wrapper_regulator_put((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
                    (*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                }
            }
        }
        {
            i = (((((*(soc_info)).num_reg_map).wrapping_sub((((1 as i32)) as u32)))) as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
                iounmap(((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).mem_base) as *mut core::ffi::c_void));
                ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).mem_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((i) as isize))).size = (0 as u64);
            }
        }
    }
    {
        i = (((((*(soc_info)).irq_count).wrapping_sub((((1 as i32)) as u32)))) as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_4; }
            if (((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) > ((0 as i32))) {
                if cam_presil_mode_enabled() {
                    if cam_soc_util_is_presil_address_space((*((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset(((0 as i32)) as isize)))).start) {
                        b_ret = cam_presil_unsubscribe_device_irq((((*((*((((&raw mut (*(soc_info)).irq_line)) as *mut *mut resource)).wrapping_offset((i) as isize)))).start) as i32));
                        { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_soc_util_release_platform_resource\0".as_ptr()) as *const u8), (4110 as i32), ((b"UnSubscribe IRQ: Ret=%d NUM=%d Name=%s\0".as_ptr()) as *const u8), ((b_ret) as i32), (*((*((((&raw mut (*(soc_info)).irq_line)) as *mut *mut resource)).wrapping_offset((i) as isize)))).start, (*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                    }
                }
                disable_irq((((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
            }
        }
    }
    cam_soc_util_release_pinctrl(soc_info);
    cam_soc_util_request_gpio_table(soc_info, ((0 as i32)) != 0);
    (*(soc_info)).dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    return (0 as i32);
}

// source line 4128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_enable_platform_resource(mut soc_info: *mut cam_hw_soc_info, mut cesta_client_idx: i32, mut enable_clocks: bool, mut clk_level: u32, mut irq_enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                if (!(!(soc_info).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                if cam_vmrm_proxy_clk_rgl_voting_enable() {
                    rc = cam_vmrm_soc_enable_disable_resources((*(soc_info)).hw_id, ((1 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_enable_platform_resource\0".as_ptr()) as *const u8), (4140 as i32), ((b"vmrm soc enable soc resources failed %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                } else {
                    rc = cam_soc_util_regulator_enable_default(soc_info);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_enable_platform_resource\0".as_ptr()) as *const u8), (4146 as i32), ((b"Regulators enable failed\0".as_ptr()) as *const u8));
 };
                        return rc;
                    }
                    rc = cam_soc_util_reset_control(soc_info);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_enable_platform_resource\0".as_ptr()) as *const u8), (4152 as i32), ((b"resource control assert/de-assert failed\0".as_ptr()) as *const u8));
 };
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    if enable_clocks {
                        rc = cam_soc_util_clk_enable_default(soc_info, cesta_client_idx, clk_level);
                        if (rc) != 0 {
                            __kforge_lbl = 3; continue '__kforge_sm;
                        }
                    }
                }
                if irq_enable {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
                            if (((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_enable_platform_resource\0".as_ptr()) as *const u8), (4167 as i32), ((b"No IRQ line available for irq: %s dev: %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*(soc_info)).dev_name);
 };
                                rc = ((19 as i32)).wrapping_neg();
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            enable_irq((((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
                        }
                    }
                }
                return rc;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: disable_irq
            1 => {
                if irq_enable {
                    {
                        i = ((i).wrapping_sub((1 as i32)));
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                            disable_irq((((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
                        }
                    }
                }
                if (!(cam_vmrm_proxy_clk_rgl_voting_enable())) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                {
                    rc = cam_vmrm_soc_enable_disable_resources((*(soc_info)).hw_id, ((0 as i32)) != 0);
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_enable_platform_resource\0".as_ptr()) as *const u8), (4187 as i32), ((b"vmrm soc disable soc resources failed %d\0".as_ptr()) as *const u8), rc);
 };
                        return rc;
                    }
                }
                __kforge_lbl = 4; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                if enable_clocks {
                    cam_soc_util_clk_disable_default(soc_info, cesta_client_idx);
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: disable_regulator
            3 => {
                cam_soc_util_regulator_disable_default(soc_info);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            4 => {
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 4201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_disable_platform_resource(mut soc_info: *mut cam_hw_soc_info, mut cesta_client_idx: i32, mut disable_clocks: bool, mut disable_irq: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(soc_info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if disable_irq {
        { let __old = rc; let __nv = (__old | (cam_soc_util_irq_disable(soc_info))); rc = __nv; __nv };
    }
    if cam_vmrm_proxy_clk_rgl_voting_enable() {
        rc = cam_vmrm_soc_enable_disable_resources((*(soc_info)).hw_id, ((0 as i32)) != 0);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_disable_platform_resource\0".as_ptr()) as *const u8), (4215 as i32), ((b"vmrm soc disable soc resources failed %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    } else {
        if disable_clocks {
            cam_soc_util_clk_disable_default(soc_info, cesta_client_idx);
        }
        cam_soc_util_regulator_disable_default(soc_info);
    }
    return rc;
}

// source line 4228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_reg_dump(mut soc_info: *mut cam_hw_soc_info, mut base_index: u32, mut offset: u32, mut size: i32) -> i32 {
    let mut base_addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_reg_dump\0".as_ptr()) as *const u8), (4233 as i32), ((b"base_idx %u size=%d\0".as_ptr()) as *const u8), base_index, size);
 };
}
 };
    if (((((((!(!(soc_info).is_null()))) || (((base_index) >= ((*(soc_info)).num_reg_map))))) || (((size) <= ((0 as i32)))))) || (((((((offset).wrapping_add(((size) as u32)))) as u64)) >= ((if (((!(!(soc_info).is_null()))) || (((base_index) >= ((*(soc_info)).num_reg_map)))) { (0 as u64) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((base_index) as isize))).size }))))) {
        return ((22 as i32)).wrapping_neg();
    }
    base_addr = (if (((!(!(soc_info).is_null()))) || (((base_index) >= ((*(soc_info)).num_reg_map)))) { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) } else { ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((base_index) as isize))).mem_base });
    cam_io_dump(base_addr, offset, size);
    return (0 as i32);
}

// source line 4251
#[inline(always)]
unsafe extern "C" fn cam_soc_util_reg_addr_validation(mut reg_map_size: u32, mut offset: u32, mut reg_unit: *mut u8) -> i32 {
    if (!(((((offset) & ((3 as u32)))) == ((0 as u32))))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_addr_validation\0".as_ptr()) as *const u8), (4256 as i32), ((b"Offset: 0x%X of %s is not memory aligned\0".as_ptr()) as *const u8), offset, reg_unit);
 };
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((offset) > (reg_map_size)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_addr_validation\0".as_ptr()) as *const u8), (4261 as i32), ((b"Reg offset: 0x%X of %s out of range, reg_map size: 0x%X\0".as_ptr()) as *const u8), offset, reg_unit, reg_map_size);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 4268
unsafe extern "C" fn cam_soc_util_dump_cont_reg_range(mut soc_info: *mut cam_hw_soc_info, mut reg_read: *mut cam_reg_range_read_desc, mut base_idx: u32, mut dump_out_buf: *mut cam_reg_dump_out_buffer, mut cmd_buf_end: u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut write_idx: u32 = 0 as u32;
    let mut reg_map_size: u32 = 0 as u32;
    '__lbl_end: {
        i = (0 as i32);
        rc = (0 as i32);
        write_idx = (0 as u32);
        if (((((((!(!(soc_info).is_null()))) || ((!(!(dump_out_buf).is_null()))))) || ((!(!(reg_read).is_null()))))) || ((!((cmd_buf_end) != 0)))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_cont_reg_range\0".as_ptr()) as *const u8), (4280 as i32), ((b"Invalid input args soc_info: %pK, dump_out_buffer: %pK reg_read: %pK cmd_buf_end: %pK\0".as_ptr()) as *const u8), soc_info, dump_out_buf, reg_read, cmd_buf_end);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((*(reg_read)).num_values) != 0) && ((((((*(reg_read)).num_values) > ((2147483647 as u32)))) || ((((4u64)) > ({ let __a: u64 = (((4294967279 as u64)).wrapping_sub((((*(dump_out_buf)).bytes_written) as u64))); let __b: u64 = (((((*(reg_read)).num_values).wrapping_mul((((2 as i32)) as u32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_cont_reg_range\0".as_ptr()) as *const u8), (4292 as i32), ((b"Integer Overflow bytes_written: [%u] num_values: [%u]\0".as_ptr()) as *const u8), (*(dump_out_buf)).bytes_written, (*(reg_read)).num_values);
 };
            rc = ((75 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((cmd_buf_end).wrapping_sub(((dump_out_buf) as u64)))) <= ((((((12 as u64)).wrapping_add((((*(dump_out_buf)).bytes_written) as u64)))).wrapping_add((((((((*(reg_read)).num_values).wrapping_mul((((2 as i32)) as u32)))) as u64)).wrapping_mul((4u64))))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_cont_reg_range\0".as_ptr()) as *const u8), (4304 as i32), ((b"Insufficient space in out buffer num_values: [%d] cmd_buf_end: %pK dump_out_buf: %pK\0".as_ptr()) as *const u8), (*(reg_read)).num_values, cmd_buf_end, ((dump_out_buf) as u64));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        write_idx = (({ let __a: u64 = (((*(dump_out_buf)).bytes_written) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        reg_map_size = ((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((base_idx) as isize))).size) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(reg_read)).num_values))) { break '__kf_loop_1; }
                rc = cam_soc_util_reg_addr_validation(reg_map_size, (((((((*(reg_read)).offset) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), ((b"cont_reg_range\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    continue '__kf_loop_1;
                }
                (*((((&raw mut (*(dump_out_buf)).dump_data_flex)) as *mut u32)).wrapping_offset(({ let __old = write_idx; let __nv = (__old).wrapping_add(1); write_idx = __nv; __old }) as isize)) = (((((((*(reg_read)).offset) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32);
                (*((((&raw mut (*(dump_out_buf)).dump_data_flex)) as *mut u32)).wrapping_offset(({ let __old = write_idx; let __nv = (__old).wrapping_add(1); write_idx = __nv; __old }) as isize)) = cam_soc_util_r(soc_info, base_idx, (((((((*(reg_read)).offset) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32));
                { let __lp = ((&raw mut (*(dump_out_buf)).bytes_written)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((8 as u64)) as u32)); *__lp = __nv; __nv };
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4330
unsafe extern "C" fn cam_soc_util_dump_dmi_ctxt_reg_range(mut soc_info: *mut cam_hw_soc_info, mut reg_read: *mut cam_dmi_read_desc, mut base_idx: u32, mut dump_out_buf: *mut cam_reg_dump_out_buffer, mut soc_skip_dump_args: *mut cam_hw_soc_skip_dump_args, mut cmd_buf_end: u64, mut r#type: u64) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut write_idx: u32 = 0 as u32;
    let mut reg_map_size: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut start_offset: u32 = 0 as u32;
    let mut end_offset: u32 = 0 as u32;
    let mut reg_base_type: u32 = 0 as u32;
    let mut skip_register_read: bool = false;
    '__lbl_end: {
        i = (0 as i32);
        rc = (0 as i32);
        write_idx = (0 as u32);
        skip_register_read = ((0 as i32)) != 0;
        if (((((((!(!(soc_info).is_null()))) || ((!(!(dump_out_buf).is_null()))))) || ((!(!(reg_read).is_null()))))) || ((!((cmd_buf_end) != 0)))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_dmi_ctxt_reg_range\0".as_ptr()) as *const u8), (4345 as i32), ((b"Invalid input args soc_info: %pK, dump_out_buffer: %pK\0".as_ptr()) as *const u8), soc_info, dump_out_buf);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((*(reg_read)).num_pre_writes) > ((((5 as i32)) as u32)))) || ((((*(reg_read)).num_post_writes) > ((((5 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_dmi_ctxt_reg_range\0".as_ptr()) as *const u8), (4354 as i32), ((b"Invalid number of requested writes, pre: %d post: %d\0".as_ptr()) as *const u8), (*(reg_read)).num_pre_writes, (*(reg_read)).num_post_writes);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((((*(reg_read)).num_pre_writes).wrapping_add(((*(reg_read)).dmi_data_read).num_values))) != 0) && ((((((((((*(reg_read)).num_pre_writes) > ((2147483647 as u32)))) || (((((*(reg_read)).dmi_data_read).num_values) > ((2147483647 as u32)))))) || ((((((*(reg_read)).num_pre_writes).wrapping_mul((((2 as i32)) as u32)))) > ((((!((0 as u32)))).wrapping_sub(((((*(reg_read)).dmi_data_read).num_values).wrapping_mul((((2 as i32)) as u32)))))))))) || ((((4u64)) > ({ let __a: u64 = (((4294967279 as u64)).wrapping_sub((((*(dump_out_buf)).bytes_written) as u64))); let __b: u64 = (((((((*(reg_read)).num_pre_writes).wrapping_add(((*(reg_read)).dmi_data_read).num_values))).wrapping_mul((((2 as i32)) as u32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_dmi_ctxt_reg_range\0".as_ptr()) as *const u8), (4371 as i32), ((b"Integer Overflow bytes_written: [%u] num_pre_writes: [%u] num_values: [%u]\0".as_ptr()) as *const u8), (*(dump_out_buf)).bytes_written, (*(reg_read)).num_pre_writes, ((*(reg_read)).dmi_data_read).num_values);
 };
            rc = ((75 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((cmd_buf_end).wrapping_sub(((dump_out_buf) as u64)))) <= ((((12 as u64)).wrapping_add((((((((*(dump_out_buf)).bytes_written) as u64)).wrapping_add((((((((*(reg_read)).num_pre_writes).wrapping_mul((((2 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))))).wrapping_add(((((((((*(reg_read)).dmi_data_read).num_values).wrapping_mul((((2 as i32)) as u32)))) as u64)).wrapping_mul((4u64))))))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_dmi_ctxt_reg_range\0".as_ptr()) as *const u8), (4387 as i32), ((b"Insufficient space in out buffer num_read_val: [%d] num_write_val: [%d] cmd_buf_end: %pK dump_out_buf: %pK\0".as_ptr()) as *const u8), ((*(reg_read)).dmi_data_read).num_values, (*(reg_read)).num_pre_writes, cmd_buf_end, ((dump_out_buf) as u64));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        write_idx = (({ let __a: u64 = (((*(dump_out_buf)).bytes_written) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        reg_map_size = ((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((base_idx) as isize))).size) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(reg_read)).num_pre_writes))) { break '__kf_loop_1; }
                rc = cam_soc_util_reg_addr_validation(reg_map_size, ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset, ((b"pre_read_config\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    continue '__kf_loop_1;
                }
                cam_soc_util_w_mb(soc_info, base_idx, ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).value);
                (*((((&raw mut (*(dump_out_buf)).dump_data_flex)) as *mut u32)).wrapping_offset(({ let __old = write_idx; let __nv = (__old).wrapping_add(1); write_idx = __nv; __old }) as isize)) = ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset;
                (*((((&raw mut (*(dump_out_buf)).dump_data_flex)) as *mut u32)).wrapping_offset(({ let __old = write_idx; let __nv = (__old).wrapping_add(1); write_idx = __nv; __old }) as isize)) = ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).value;
                { let __lp = ((&raw mut (*(dump_out_buf)).bytes_written)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((8 as u64)) as u32)); *__lp = __nv; __nv };
            }
        }
        rc = cam_soc_util_reg_addr_validation(reg_map_size, ((*(reg_read)).dmi_data_read).offset, ((b"dmi_data_read\0".as_ptr()) as *mut u8));
        if (!((rc) != 0)) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (((*(reg_read)).dmi_data_read).num_values))) { break '__kf_loop_2; }
                    if ((r#type) == ((((2 as i32)) as u64))) {
                        offset = ((*(reg_read)).dmi_data_read).offset;
                    } else {
                        offset = ((((((((*(reg_read)).dmi_data_read).offset) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32);
                        rc = cam_soc_util_reg_addr_validation(reg_map_size, offset, ((b"mc_reg_read\0".as_ptr()) as *mut u8));
                        if (rc) != 0 {
                            continue '__kf_loop_2;
                        }
                    }
                    if (*(soc_skip_dump_args)).skip_regdump {
                        reg_base_type = (*(soc_skip_dump_args)).reg_base_type;
                        if ((((reg_base_type) == ((((1 as i32)) as u32)))) || (((reg_base_type) == ((((2 as i32)) as u32))))) {
                            start_offset = (*(soc_skip_dump_args)).start_offset;
                            end_offset = (*(soc_skip_dump_args)).stop_offset;
                            if ((((offset) >= (start_offset))) && (((offset) <= (end_offset)))) {
                                skip_register_read = ((1 as i32)) != 0;
                            }
                        }
                    }
                    (*((((&raw mut (*(dump_out_buf)).dump_data_flex)) as *mut u32)).wrapping_offset(({ let __old = write_idx; let __nv = (__old).wrapping_add(1); write_idx = __nv; __old }) as isize)) = offset;
                    if skip_register_read {
                        (*((((&raw mut (*(dump_out_buf)).dump_data_flex)) as *mut u32)).wrapping_offset(({ let __old = write_idx; let __nv = (__old).wrapping_add(1); write_idx = __nv; __old }) as isize)) = (((4660 as i32)) as u32);
                    } else {
                        (*((((&raw mut (*(dump_out_buf)).dump_data_flex)) as *mut u32)).wrapping_offset(({ let __old = write_idx; let __nv = (__old).wrapping_add(1); write_idx = __nv; __old }) as isize)) = cam_soc_util_r_mb(soc_info, base_idx, offset);
                    }
                    { let __lp = ((&raw mut (*(dump_out_buf)).bytes_written)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((8 as u64)) as u32)); *__lp = __nv; __nv };
                    skip_register_read = ((0 as i32)) != 0;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(reg_read)).num_post_writes))) { break '__kf_loop_3; }
                rc = cam_soc_util_reg_addr_validation(reg_map_size, ((*((((&raw mut (*(reg_read)).post_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset, ((b"post_read_config\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    continue '__kf_loop_3;
                }
                cam_soc_util_w_mb(soc_info, base_idx, ((*((((&raw mut (*(reg_read)).post_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(reg_read)).post_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).value);
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4464
unsafe extern "C" fn cam_soc_util_dump_dmi_ctxt_reg_range_user_buf(mut soc_info: *mut cam_hw_soc_info, mut reg_read: *mut cam_dmi_read_desc, mut base_idx: u32, mut soc_skip_dump_args: *mut cam_hw_soc_skip_dump_args, mut dump_args: *mut cam_hw_soc_dump_args, mut r#type: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut buf_len: u64 = 0 as u64;
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut remain_len: u64 = 0 as u64;
    let mut min_len: u32 = 0 as u32;
    let mut reg_map_size: u32 = 0 as u32;
    let mut waddr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cpu_addr: u64 = 0 as u64;
    let mut hdr: *mut cam_hw_soc_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_dump_header);
    let mut offset: u32 = 0 as u32;
    let mut start_offset: u32 = 0 as u32;
    let mut end_offset: u32 = 0 as u32;
    let mut reg_base_type: u32 = 0 as u32;
    let mut skip_register_read: bool = false;
    '__lbl_end: {
        buf_len = (0 as u64);
        reg_map_size = (0 as u32);
        skip_register_read = ((0 as i32)) != 0;
        if (((((!(!(soc_info).is_null()))) || ((!(!(dump_args).is_null()))))) || ((!(!(reg_read).is_null())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_dmi_ctxt_reg_range_user_buf\0".as_ptr()) as *const u8), (4485 as i32), ((b"Invalid input args soc_info: %pK, dump_args: %pK\0".as_ptr()) as *const u8), soc_info, dump_args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(reg_read)).num_pre_writes) > ((((5 as i32)) as u32)))) || ((((*(reg_read)).num_post_writes) > ((((5 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_dmi_ctxt_reg_range_user_buf\0".as_ptr()) as *const u8), (4493 as i32), ((b"Invalid number of requested writes, pre: %d post: %d\0".as_ptr()) as *const u8), (*(reg_read)).num_pre_writes, (*(reg_read)).num_post_writes);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_mem_get_cpu_buf((((*(dump_args)).buf_handle) as i32), (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (buf_len))) as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_dmi_ctxt_reg_range_user_buf\0".as_ptr()) as *const u8), (4500 as i32), ((b"Invalid handle %u rc %d\0".as_ptr()) as *const u8), (*(dump_args)).buf_handle, rc);
 };
            return rc;
        }
        if ((buf_len) <= ((*(dump_args)).offset)) {
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_dump_dmi_ctxt_reg_range_user_buf\0".as_ptr()) as *const u8), (4506 as i32), ((b"Dump offset overshoot offset %zu len %zu\0".as_ptr()) as *const u8), (*(dump_args)).offset, buf_len);
 };
            rc = ((28 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        remain_len = ((buf_len).wrapping_sub((*(dump_args)).offset));
        min_len = (((((((((144u64)).wrapping_add((((((((*(reg_read)).num_pre_writes).wrapping_mul((((2 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))))).wrapping_add(((((((((*(reg_read)).dmi_data_read).num_values).wrapping_mul((((2 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))))).wrapping_add((4u64)))) as u32);
        if ((remain_len) < (((min_len) as u64))) {
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_dump_dmi_ctxt_reg_range_user_buf\0".as_ptr()) as *const u8), (4520 as i32), ((b"Dump Buffer exhaust read %d write %d remain %zu min %u\0".as_ptr()) as *const u8), ((*(reg_read)).dmi_data_read).num_values, (*(reg_read)).num_pre_writes, remain_len, min_len);
 };
            rc = ((28 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        dst = (((cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
        hdr = ((dst) as *mut cam_hw_soc_dump_header);
        memset(((hdr) as *mut core::ffi::c_void), (0 as i32), (144u64));
        scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"DMI_DUMP:\0".as_ptr()) as *const u8));
        waddr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u32);
        start = waddr;
        (*(hdr)).word_size = (((4u64)) as u32);
        (*(waddr)) = (*(soc_info)).index;
        { let __old = waddr; let __nv = (__old).wrapping_offset(1); waddr = __nv; __old };
        reg_map_size = ((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((base_idx) as isize))).size) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(reg_read)).num_pre_writes))) { break '__kf_loop_1; }
                rc = cam_soc_util_reg_addr_validation(reg_map_size, ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset, ((b"pre_read_config\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    continue '__kf_loop_1;
                }
                cam_soc_util_w_mb(soc_info, base_idx, ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).value);
                (*({ let __old = waddr; let __nv = (__old).wrapping_offset(1); waddr = __nv; __old })) = ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset;
                (*({ let __old = waddr; let __nv = (__old).wrapping_offset(1); waddr = __nv; __old })) = ((*((((&raw mut (*(reg_read)).pre_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).value;
            }
        }
        rc = cam_soc_util_reg_addr_validation(reg_map_size, ((*(reg_read)).dmi_data_read).offset, ((b"dmi_data_read\0".as_ptr()) as *mut u8));
        if (!((rc) != 0)) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (((*(reg_read)).dmi_data_read).num_values))) { break '__kf_loop_2; }
                    if ((r#type) == ((((2 as i32)) as u32))) {
                        offset = ((*(reg_read)).dmi_data_read).offset;
                    } else {
                        offset = ((((((((*(reg_read)).dmi_data_read).offset) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32);
                        rc = cam_soc_util_reg_addr_validation(reg_map_size, offset, ((b"mc_reg_read\0".as_ptr()) as *mut u8));
                        if (rc) != 0 {
                            continue '__kf_loop_2;
                        }
                    }
                    if (*(soc_skip_dump_args)).skip_regdump {
                        reg_base_type = (*(soc_skip_dump_args)).reg_base_type;
                        if ((((reg_base_type) == ((((1 as i32)) as u32)))) || (((reg_base_type) == ((((2 as i32)) as u32))))) {
                            offset = ((*(reg_read)).dmi_data_read).offset;
                            start_offset = (*(soc_skip_dump_args)).start_offset;
                            end_offset = (*(soc_skip_dump_args)).stop_offset;
                            if ((((offset) >= (start_offset))) && (((offset) <= (end_offset)))) {
                                skip_register_read = ((1 as i32)) != 0;
                            }
                        }
                    }
                    (*({ let __old = waddr; let __nv = (__old).wrapping_offset(1); waddr = __nv; __old })) = offset;
                    if skip_register_read {
                        (*({ let __old = waddr; let __nv = (__old).wrapping_offset(1); waddr = __nv; __old })) = (((4660 as i32)) as u32);
                    } else {
                        (*({ let __old = waddr; let __nv = (__old).wrapping_offset(1); waddr = __nv; __old })) = cam_soc_util_r_mb(soc_info, base_idx, offset);
                    }
                    skip_register_read = ((0 as i32)) != 0;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(reg_read)).num_post_writes))) { break '__kf_loop_3; }
                rc = cam_soc_util_reg_addr_validation(reg_map_size, ((*((((&raw mut (*(reg_read)).post_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset, ((b"post_read_config\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    continue '__kf_loop_3;
                }
                cam_soc_util_w_mb(soc_info, base_idx, ((*((((&raw mut (*(reg_read)).post_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).offset, ((*((((&raw mut (*(reg_read)).post_read_config)) as *mut cam_reg_write_desc)).wrapping_offset((i) as isize))).value);
            }
        }
        (*(hdr)).size = ((((((((((waddr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)).wrapping_mul((((*(hdr)).word_size) as i64)))) as u64);
        { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
    } // label: end
    cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
    return rc;
    0 as i32
}

// source line 4610
unsafe extern "C" fn cam_soc_util_dump_cont_reg_range_user_buf(mut soc_info: *mut cam_hw_soc_info, mut reg_read: *mut cam_reg_range_read_desc, mut base_idx: u32, mut dump_args: *mut cam_hw_soc_dump_args) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut buf_len: u64 = 0 as u64;
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut remain_len: u64 = 0 as u64;
    let mut min_len: u64 = 0 as u64;
    let mut reg_map_size: u32 = 0 as u32;
    let mut waddr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cpu_addr: u64 = 0 as u64;
    let mut hdr: *mut cam_hw_soc_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_dump_header);
    '__lbl_end: {
        rc = (0 as i32);
        reg_map_size = (0 as u32);
        if (((((!(!(soc_info).is_null()))) || ((!(!(dump_args).is_null()))))) || ((!(!(reg_read).is_null())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_cont_reg_range_user_buf\0".as_ptr()) as *const u8), (4629 as i32), ((b"Invalid input args soc_info: %pK, dump_out_buffer: %pK reg_read: %pK\0".as_ptr()) as *const u8), soc_info, dump_args, reg_read);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(reg_read)).num_values) as u64)) > ((2305843009213693933 as u64))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_cont_reg_range_user_buf\0".as_ptr()) as *const u8), (4637 as i32), ((b"num_values too large: %u\0".as_ptr()) as *const u8), (*(reg_read)).num_values);
 };
            return ((75 as i32)).wrapping_neg();
        }
        rc = cam_mem_get_cpu_buf((((*(dump_args)).buf_handle) as i32), (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (buf_len))) as *mut u64));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_dump_cont_reg_range_user_buf\0".as_ptr()) as *const u8), (4644 as i32), ((b"Invalid handle %u rc %d\0".as_ptr()) as *const u8), (*(dump_args)).buf_handle, rc);
 };
            return rc;
        }
        if ((buf_len) <= ((*(dump_args)).offset)) {
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_dump_cont_reg_range_user_buf\0".as_ptr()) as *const u8), (4649 as i32), ((b"Dump offset overshoot %zu %zu\0".as_ptr()) as *const u8), (*(dump_args)).offset, buf_len);
 };
            rc = ((28 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        remain_len = ((buf_len).wrapping_sub((*(dump_args)).offset));
        min_len = (((((((((((*(reg_read)).num_values).wrapping_mul((((2 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))).wrapping_add((144u64)))).wrapping_add((4u64)));
        if ((remain_len) < (min_len)) {
            { cam_print_log((3 as i32), (17 as i32), (2 as i32), ((b"cam_soc_util_dump_cont_reg_range_user_buf\0".as_ptr()) as *const u8), (4661 as i32), ((b"Dump Buffer exhaust read_values %d remain %zu min %u\0".as_ptr()) as *const u8), (*(reg_read)).num_values, remain_len, min_len);
 };
            rc = ((28 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        dst = (((cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
        hdr = ((dst) as *mut cam_hw_soc_dump_header);
        memset(((hdr) as *mut core::ffi::c_void), (0 as i32), (144u64));
        scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"%s_REG:\0".as_ptr()) as *const u8), (*(soc_info)).dev_name);
        waddr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u32);
        start = waddr;
        (*(hdr)).word_size = (((4u64)) as u32);
        (*(waddr)) = (*(soc_info)).index;
        { let __old = waddr; let __nv = (__old).wrapping_offset(1); waddr = __nv; __old };
        reg_map_size = ((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset((base_idx) as isize))).size) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(reg_read)).num_values))) { break '__kf_loop_1; }
                rc = cam_soc_util_reg_addr_validation(reg_map_size, (((((((*(reg_read)).offset) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32), ((b"cont_reg_range_user_buf\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    continue '__kf_loop_1;
                }
                (*(waddr).wrapping_offset(((0 as i32)) as isize)) = (((((((*(reg_read)).offset) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32);
                (*(waddr).wrapping_offset(((1 as i32)) as isize)) = cam_soc_util_r(soc_info, base_idx, (((((((*(reg_read)).offset) as u64)).wrapping_add(((((i) as u64)).wrapping_mul((4u64)))))) as u32));
                { let __old = waddr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); waddr = __nv; __nv };
            }
        }
        (*(hdr)).size = ((((((((((waddr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)).wrapping_mul((((*(hdr)).word_size) as i64)))) as u64);
        { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
    } // label: end
    cam_mem_put_cpu_buf((((*(dump_args)).buf_handle) as i32));
    return rc;
    0 as i32
}

// source line 4697
unsafe extern "C" fn cam_soc_util_user_reg_dump(mut reg_dump_desc: *mut cam_reg_dump_desc, mut dump_args: *mut cam_hw_soc_dump_args, mut soc_info: *mut cam_hw_soc_info, mut soc_skip_dump_args: *mut cam_hw_soc_skip_dump_args, mut reg_base_idx: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut reg_read_info: *mut cam_reg_read_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_read_info);
    '__lbl_end: {
        rc = (0 as i32);
        reg_read_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_read_info);
        if (((((!(!(dump_args).is_null()))) || ((!(!(reg_dump_desc).is_null()))))) || ((!(!(soc_info).is_null())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_user_reg_dump\0".as_ptr()) as *const u8), (4711 as i32), ((b"Invalid input parameters %pK %pK %pK\0".as_ptr()) as *const u8), dump_args, reg_dump_desc, soc_info);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(reg_dump_desc)).num_read_range))) { break '__kf_loop_1; }
                reg_read_info = (((((((&raw mut (*(reg_dump_desc)).read_range_flex)) as *mut cam_reg_read_info)).wrapping_offset((i) as isize))) as *mut cam_reg_read_info);
                if (((*(reg_read_info)).r#type) == ((((1 as i32)) as u32))) {
                    rc = cam_soc_util_dump_cont_reg_range_user_buf(soc_info, (((&raw mut (*(reg_read_info)).reg_read)) as *mut cam_reg_range_read_desc), reg_base_idx, dump_args);
                } else {
                    if (((((*(reg_read_info)).r#type) == ((((2 as i32)) as u32)))) || ((((*(reg_read_info)).r#type) == ((((3 as i32)) as u32))))) {
                        rc = cam_soc_util_dump_dmi_ctxt_reg_range_user_buf(soc_info, ((cam_reg_read_info::__fld_ptr_dmi_read(((reg_read_info) as *mut cam_reg_read_info))) as *mut cam_dmi_read_desc), reg_base_idx, soc_skip_dump_args, dump_args, (*(reg_read_info)).r#type);
                    } else {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_user_reg_dump\0".as_ptr()) as *const u8), (4736 as i32), ((b"Invalid Reg dump read type: %d\0".as_ptr()) as *const u8), (*(reg_read_info)).r#type);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                }
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_user_reg_dump\0".as_ptr()) as *const u8), (4744 as i32), ((b"Reg range read failed rc: %d reg_base_idx: %d\0".as_ptr()) as *const u8), rc, reg_base_idx);
 };
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 4752
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_reg_dump_to_cmd_buf(mut ctx: *mut core::ffi::c_void, mut cmd_desc: *mut cam_cmd_buf_desc, mut req_id: u64, mut reg_data_cb: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut *mut cam_hw_soc_info, *mut u32) -> i32>, mut soc_dump_args: *mut cam_hw_soc_dump_args, mut soc_skip_dump_args: *mut cam_hw_soc_skip_dump_args, mut user_triggered_dump: bool, mut cpu_addr: u64, mut buf_size: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut cmd_buf_start: u64 = 0 as u64;
    let mut cmd_in_data_end: u64 = 0 as u64;
    let mut cmd_buf_end: u64 = 0 as u64;
    let mut reg_base_type: u32 = 0 as u32;
    let mut remain_len: u64 = 0 as u64;
    let mut reg_input_info: *mut cam_reg_dump_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_input_info);
    let mut reg_input_info_u: *mut cam_reg_dump_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_input_info);
    let mut reg_dump_desc: *mut cam_reg_dump_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_desc);
    let mut reg_dump_desc_u: *mut cam_reg_dump_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_desc);
    let mut dump_out_buf: *mut cam_reg_dump_out_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_out_buffer);
    let mut reg_read_info: *mut cam_reg_read_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_read_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut reg_base_idx: u32 = 0 as u32;
    let mut local_num_dump: u32 = 0 as u32;
    let mut local_num_read_range: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_free_desc: {
            rc = (0 as i32);
            cmd_buf_start = (0 as u64);
            cmd_in_data_end = (0 as u64);
            cmd_buf_end = (0 as u64);
            reg_base_type = (0 as u32);
            remain_len = (0 as u64);
            reg_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_input_info);
            reg_input_info_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_input_info);
            reg_dump_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_desc);
            reg_dump_desc_u = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_desc);
            dump_out_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_dump_out_buffer);
            reg_read_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_reg_read_info);
            reg_base_idx = (0 as u32);
            local_num_dump = (0 as u32);
            local_num_read_range = (0 as u32);
            if (((((!(!(ctx).is_null()))) || ((!(!(cmd_desc).is_null()))))) || ((!((reg_data_cb).is_some())))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4778 as i32), ((b"Invalid args to reg dump [%pK] [%pK]\0".as_ptr()) as *const u8), cmd_desc, reg_data_cb);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (((!(((*(cmd_desc)).length) != 0))) || ((!(((*(cmd_desc)).size) != 0)))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4784 as i32), ((b"Invalid cmd buf size %d %d\0".as_ptr()) as *const u8), (*(cmd_desc)).length, (*(cmd_desc)).size);
 };
                return ((22 as i32)).wrapping_neg();
            }
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4789 as i32), ((b" Get cpu buf success req_id: %llu buf_size: %zu\0".as_ptr()) as *const u8), req_id, buf_size);
 };
}
 };
            if ((((buf_size) < ((4u64)))) || ((((((*(cmd_desc)).offset) as u64)) > (((buf_size).wrapping_sub((4u64))))))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4794 as i32), ((b"Invalid offset for cmd buf: %zu\0".as_ptr()) as *const u8), (((*(cmd_desc)).offset) as u64));
 };
                return ((22 as i32)).wrapping_neg();
            }
            remain_len = ((buf_size).wrapping_sub((((*(cmd_desc)).offset) as u64)));
            if ((((remain_len) < ((((*(cmd_desc)).size) as u64)))) || ((((*(cmd_desc)).size) < ((*(cmd_desc)).length)))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4804 as i32), ((b"Invalid params for cmd buf len: %zu size: %zu remain_len: %zu\0".as_ptr()) as *const u8), (((*(cmd_desc)).length) as u64), (((*(cmd_desc)).length) as u64), remain_len);
 };
                return ((22 as i32)).wrapping_neg();
            }
            cmd_buf_start = ((cpu_addr).wrapping_add((((*(cmd_desc)).offset) as u64)));
            cmd_in_data_end = ((cmd_buf_start).wrapping_add((((*(cmd_desc)).length) as u64)));
            cmd_buf_end = ((cmd_buf_start).wrapping_add((((*(cmd_desc)).size) as u64)));
            if ((((cmd_buf_end) <= (cmd_buf_start))) || (((cmd_in_data_end) <= (cmd_buf_start)))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4815 as i32), ((b"Invalid length or size for cmd buf: [%zu] [%zu]\0".as_ptr()) as *const u8), (((*(cmd_desc)).length) as u64), (((*(cmd_desc)).size) as u64));
 };
                return ((22 as i32)).wrapping_neg();
            }
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4821 as i32), ((b"Buffer params start [%pK] input_end [%pK] buf_end [%pK]\0".as_ptr()) as *const u8), cmd_buf_start, cmd_in_data_end, cmd_buf_end);
 };
}
 };
            reg_input_info_u = ((cmd_buf_start) as *mut cam_reg_dump_input_info);
            local_num_dump = (*(reg_input_info_u)).num_dump_sets;
            if (!((local_num_dump) != 0)) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4826 as i32), ((b"Invalid number of dump sets 0, req_id: [%llu]\0".as_ptr()) as *const u8), req_id);
 };
                return ((22 as i32)).wrapping_neg();
            }
            rc = cam_common_mem_kdup((((((&raw mut (reg_input_info))) as *mut *mut cam_reg_dump_input_info)) as *mut *mut core::ffi::c_void), ((reg_input_info_u) as *mut core::ffi::c_void), (((8u64)).wrapping_add(((((((local_num_dump).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64))))));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4836 as i32), ((b"Alloc and copy req: %llu input info fail\0".as_ptr()) as *const u8), req_id);
 };
                return rc;
            }
            if ((local_num_dump) != ((*(reg_input_info)).num_dump_sets)) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4841 as i32), ((b"TOCTOU race with userland, error out\0".as_ptr()) as *const u8));
 };
                break '__lbl_end;
            }
            if (((((*(reg_input_info)).num_dump_sets) > ((((1 as i32)) as u32)))) && ((((4u64)) > ({ let __a: u64 = (4294967287 as u64); let __b: u64 = (((((*(reg_input_info)).num_dump_sets).wrapping_sub((((1 as i32)) as u32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4850 as i32), ((b"Integer Overflow req_id: [%llu] num_dump_sets: [%u]\0".as_ptr()) as *const u8), req_id, (*(reg_input_info)).num_dump_sets);
 };
                rc = ((75 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (((!(((*(reg_input_info)).num_dump_sets) != 0))) || (((((cmd_in_data_end).wrapping_sub(cmd_buf_start))) <= ((((8u64)).wrapping_add((((((((*(reg_input_info)).num_dump_sets).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64))))))))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4861 as i32), ((b"Invalid number of dump sets, req_id: [%llu] num_dump_sets: [%u]\0".as_ptr()) as *const u8), req_id, (*(reg_input_info)).num_dump_sets);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4868 as i32), ((b"reg_input_info req_id: %llu ctx %pK num_dump_sets: %d\0".as_ptr()) as *const u8), req_id, ctx, (*(reg_input_info)).num_dump_sets);
 };
}
 };
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(reg_input_info)).num_dump_sets))) { break '__kf_loop_1; }
                    if ((((cmd_in_data_end).wrapping_sub(cmd_buf_start))) <= ((((*((((&raw mut (*(reg_input_info)).dump_set_offsets_flex)) as *mut u32)).wrapping_offset((i) as isize))) as u64))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4875 as i32), ((b"Invalid dump set offset: [%pK], cmd_buf_start: [%pK] cmd_in_data_end: [%pK]\0".as_ptr()) as *const u8), (((*((((&raw mut (*(reg_input_info)).dump_set_offsets_flex)) as *mut u32)).wrapping_offset((i) as isize))) as u64), cmd_buf_start, cmd_in_data_end);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    reg_dump_desc_u = ((((cmd_buf_start).wrapping_add((((*((((&raw mut (*(reg_input_info)).dump_set_offsets_flex)) as *mut u32)).wrapping_offset((i) as isize))) as u64)))) as *mut cam_reg_dump_desc);
                    local_num_read_range = (*(reg_dump_desc_u)).num_read_range;
                    if (!((local_num_read_range) != 0)) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4886 as i32), ((b"Invalid number of read ranges 0, req_id: [%llu]\0".as_ptr()) as *const u8), req_id);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    rc = cam_common_mem_kdup((((((&raw mut (reg_dump_desc))) as *mut *mut cam_reg_dump_desc)) as *mut *mut core::ffi::c_void), ((reg_dump_desc_u) as *mut core::ffi::c_void), (((120u64)).wrapping_add(((((((local_num_read_range).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((104u64))))));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4895 as i32), ((b"Alloc and copy req: [%llu] desc fail\0".as_ptr()) as *const u8), req_id);
 };
                        break '__lbl_end;
                    }
                    if ((local_num_read_range) != ((*(reg_dump_desc)).num_read_range)) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4900 as i32), ((b"TOCTOU race with userland, error out\0".as_ptr()) as *const u8));
 };
                        break '__lbl_free_desc;
                    }
                    if (((((*(reg_dump_desc)).num_read_range) > ((((1 as i32)) as u32)))) && ((((104u64)) > ({ let __a: u64 = (4294967175 as u64); let __b: u64 = (((((*(reg_dump_desc)).num_read_range).wrapping_sub((((1 as i32)) as u32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4910 as i32), ((b"Integer Overflow req_id: [%llu] num_read_range: [%u]\0".as_ptr()) as *const u8), req_id, (*(reg_dump_desc)).num_read_range);
 };
                        rc = ((75 as i32)).wrapping_neg();
                        break '__lbl_free_desc;
                    }
                    if (((!(((*(reg_dump_desc)).num_read_range) != 0))) || (((((cmd_in_data_end).wrapping_sub(((reg_dump_desc) as u64)))) <= ((((120u64)).wrapping_add((((((((*(reg_dump_desc)).num_read_range).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((104u64))))))))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4922 as i32), ((b"Invalid number of read ranges, req_id: [%llu] num_read_range: [%d]\0".as_ptr()) as *const u8), req_id, (*(reg_dump_desc)).num_read_range);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_desc;
                    }
                    if ((((cmd_buf_end).wrapping_sub(cmd_buf_start))) <= ((((((*(reg_dump_desc)).dump_buffer_offset) as u64)).wrapping_add((16u64))))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4933 as i32), ((b"Invalid out buffer offset: [%pK],  cmd_buf_start: [%pK] cmd_buf_end: [%pK]\0".as_ptr()) as *const u8), (((*(reg_dump_desc)).dump_buffer_offset) as u64), cmd_buf_start, cmd_buf_end);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_desc;
                    }
                    reg_base_type = (*(reg_dump_desc)).reg_base_type;
                    if ((((reg_base_type) == ((0 as u32)))) || (((reg_base_type) > ((((8 as i32)) as u32))))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4943 as i32), ((b"Invalid Reg dump base type: %d\0".as_ptr()) as *const u8), reg_base_type);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_desc;
                    }
                    rc = ((reg_data_cb).unwrap_unchecked())(reg_base_type, ctx, (((&raw mut (soc_info))) as *mut *mut cam_hw_soc_info), (((&raw mut (reg_base_idx))) as *mut u32));
                    if (((rc) != 0) || ((!(!(soc_info).is_null())))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4952 as i32), ((b"Reg space data callback failed rc: %d soc_info: [%pK]\0".as_ptr()) as *const u8), rc, soc_info);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_desc;
                    }
                    if ((reg_base_idx) > ((*(soc_info)).num_reg_map)) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4960 as i32), ((b"Invalid reg base idx: %d num reg map: %d\0".as_ptr()) as *const u8), reg_base_idx, (*(soc_info)).num_reg_map);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_desc;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4968 as i32), ((b"Reg data callback success req_id: %llu base_type: %d base_idx: %d num_read_range: %d\0".as_ptr()) as *const u8), req_id, reg_base_type, reg_base_idx, (*(reg_dump_desc)).num_read_range);
 };
}
 };
                    if user_triggered_dump {
                        (*(soc_skip_dump_args)).reg_base_type = reg_base_type;
                        rc = cam_soc_util_user_reg_dump(reg_dump_desc, soc_dump_args, soc_info, soc_skip_dump_args, reg_base_idx);
                        { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4982 as i32), ((b"%s reg_base_idx %d dumped offset %u\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, reg_base_idx, (*(soc_dump_args)).offset);
 };
                        break '__lbl_free_desc;
                    }
                    dump_out_buf = ((((cmd_buf_start).wrapping_add((((*(reg_dump_desc)).dump_buffer_offset) as u64)))) as *mut cam_reg_dump_out_buffer);
                    (*(dump_out_buf)).req_id = req_id;
                    (*(dump_out_buf)).bytes_written = (0 as u32);
                    (*(soc_skip_dump_args)).reg_base_type = reg_base_type;
                    {
                        j = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*(reg_dump_desc)).num_read_range))) { break '__kf_loop_2; }
                            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (4999 as i32), ((b"Number of bytes written to cmd buffer: %u req_id: %llu\0".as_ptr()) as *const u8), (*(dump_out_buf)).bytes_written, req_id);
 };
}
 };
                            reg_read_info = (((((((&raw mut (*(reg_dump_desc)).read_range_flex)) as *mut cam_reg_read_info)).wrapping_offset((j) as isize))) as *mut cam_reg_read_info);
                            if (((*(reg_read_info)).r#type) == ((((1 as i32)) as u32))) {
                                rc = cam_soc_util_dump_cont_reg_range(soc_info, (((&raw mut (*(reg_read_info)).reg_read)) as *mut cam_reg_range_read_desc), reg_base_idx, dump_out_buf, cmd_buf_end);
                            } else {
                                if (((((*(reg_read_info)).r#type) == ((((2 as i32)) as u32)))) || ((((*(reg_read_info)).r#type) == ((((3 as i32)) as u32))))) {
                                    rc = cam_soc_util_dump_dmi_ctxt_reg_range(soc_info, ((cam_reg_read_info::__fld_ptr_dmi_read(((reg_read_info) as *mut cam_reg_read_info))) as *mut cam_dmi_read_desc), reg_base_idx, dump_out_buf, soc_skip_dump_args, cmd_buf_end, (((*(reg_read_info)).r#type) as u64));
                                } else {
                                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (5015 as i32), ((b"Invalid Reg dump read type: %d\0".as_ptr()) as *const u8), (*(reg_read_info)).r#type);
 };
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_free_desc;
                                }
                            }
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_reg_dump_to_cmd_buf\0".as_ptr()) as *const u8), (5023 as i32), ((b"Reg range read failed rc: %d reg_base_idx: %d dump_out_buf: %pK\0".as_ptr()) as *const u8), rc, reg_base_idx, dump_out_buf);
 };
                                break '__lbl_free_desc;
                            }
                        }
                    }
                    cam_common_mem_free(((reg_dump_desc) as *mut core::ffi::c_void));
                }
            }
            if (!((rc) != 0)) {
                break '__lbl_end;
            }
        } // label: free_desc
        cam_common_mem_free(((reg_dump_desc) as *mut core::ffi::c_void));
    } // label: end
    cam_common_mem_free(((reg_input_info) as *mut core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 5052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_print_clk_freq(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut clk_rate: u64 = (0 as u64);
    if (!(!(soc_info).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_print_clk_freq\0".as_ptr()) as *const u8), (5058 as i32), ((b"Invalid soc info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(soc_info)).num_clk) == ((0 as u32)))) || ((((*(soc_info)).num_clk) >= ((((32 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_print_clk_freq\0".as_ptr()) as *const u8), (5065 as i32), ((b"[%s] Invalid number of clock %d\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, (*(soc_info)).num_clk);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_1; }
            clk_rate = cam_wrapper_clk_get_rate((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_soc_util_print_clk_freq\0".as_ptr()) as *const u8), (5075 as i32), ((b"[%s] idx = %d clk name = %s clk_rate=%lld\0".as_ptr()) as *const u8), (*(soc_info)).dev_name, i, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)), clk_rate);
 };
        }
    }
    return (0 as i32);
}

// source line 5081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_get_applied_src_clk(mut soc_info: *mut cam_hw_soc_info, mut is_max: bool) -> u64 {
    let mut clk_rate: u64 = 0 as u64;
    if is_max {
        clk_rate = { let mut __UNIQUE_ID_x__976: u64 = ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((0 as i32)) as isize))).high;
let mut __UNIQUE_ID_y__977: u64 = ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((1 as i32)) as isize))).high;
{
    {
    }
}
(if ((__UNIQUE_ID_x__976) > (__UNIQUE_ID_y__977)) { __UNIQUE_ID_x__976 } else { __UNIQUE_ID_y__977 }) };
        clk_rate = { let mut __UNIQUE_ID_x__979: u64 = clk_rate;
let mut __UNIQUE_ID_y__980: u64 = ((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((2 as i32)) as isize))).high;
{
    {
    }
}
(if ((__UNIQUE_ID_x__979) > (__UNIQUE_ID_y__980)) { __UNIQUE_ID_x__979 } else { __UNIQUE_ID_y__980 }) };
        clk_rate = { let mut __UNIQUE_ID_x__982: u64 = clk_rate;
let mut __UNIQUE_ID_y__983: u64 = ((*(soc_info)).applied_src_clk_rates).sw_client;
{
    {
    }
}
(if ((__UNIQUE_ID_x__982) > (__UNIQUE_ID_y__983)) { __UNIQUE_ID_x__982 } else { __UNIQUE_ID_y__983 }) };
    } else {
        clk_rate = { let mut __UNIQUE_ID_x__985: u64 = ((((((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((0 as i32)) as isize))).high).wrapping_add(((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((1 as i32)) as isize))).high))).wrapping_add(((*((((&raw mut ((*(soc_info)).applied_src_clk_rates).hw_client)) as *mut cam_soc_util_hw_client_clk_rates)).wrapping_offset(((2 as i32)) as isize))).high));
let mut __UNIQUE_ID_y__986: u64 = ((*(soc_info)).applied_src_clk_rates).sw_client;
{
    {
    }
}
(if ((__UNIQUE_ID_x__985) > (__UNIQUE_ID_y__986)) { __UNIQUE_ID_x__985 } else { __UNIQUE_ID_y__986 }) };
    }
    return clk_rate;
}

// source line 5108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_regulators_enabled(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut j: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut enabled_cnt: i32 = (0 as i32);
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize))).is_null() {
                rc = cam_wrapper_regulator_is_enabled((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((j) as isize)), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_soc_util_regulators_enabled\0".as_ptr()) as *const u8), (5119 as i32), ((b"%s regulator_is_enabled failed\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)));
 };
                } else {
                    if ((rc) > ((0 as i32))) {
                        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_regulators_enabled\0".as_ptr()) as *const u8), (5122 as i32), ((b"%s regulator enabled\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)));
 };
}
 };
                        { let __old = enabled_cnt; let __nv = (__old).wrapping_add(1); enabled_cnt = __nv; __old };
                    } else {
                        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_soc_util_regulators_enabled\0".as_ptr()) as *const u8), (5126 as i32), ((b"%s regulator is disabled\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((j) as isize)));
 };
}
 };
                    }
                }
            }
        }
    }
    return enabled_cnt;
}

// source line 5134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_soc_util_create_debugfs() -> i32 {
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut rc: i32 = cam_debugfs_create_subdir(((b"soc_util\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_soc_util_create_debugfs\0".as_ptr()) as *const u8), (5141 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
        return ((2 as i32)).wrapping_neg();
    }
    debugfs_create_bool(((b"clk_rgltr_bus_ops_profiling\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr, (((&raw mut (clk_rgltr_bus_ops_profiling))) as *mut bool));
    debugfs_create_bool(((b"clk_ops_profiling_hw_and_sw_voting\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dbgfileptr, (((&raw mut (clk_ops_profiling_hw_and_sw_voting))) as *mut bool));
    return (0 as i32);
}

