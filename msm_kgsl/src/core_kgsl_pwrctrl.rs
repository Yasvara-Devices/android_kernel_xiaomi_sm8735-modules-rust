// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_pwrctrl
// Source: qcom/opensource/graphics-kernel/kgsl_pwrctrl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t8_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_gpu_frequency"]
    fn trace_gpu_frequency(state: u32, gpu_id: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_bus"]
    fn trace_kgsl_bus(device: *mut kgsl_device, on: bool);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_clk"]
    fn trace_kgsl_clk(device: *mut kgsl_device, on: bool, freq: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_constraint"]
    fn trace_kgsl_constraint(device: *mut kgsl_device, r#type: u32, value: u32, on: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_gpu_frequency"]
    fn trace_kgsl_gpu_frequency(gpu_freq: u32, gpu_id: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_gpubusy"]
    fn trace_kgsl_gpubusy(device: *mut kgsl_device, busy: u32, elapsed: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_irq"]
    fn trace_kgsl_irq(device: *mut kgsl_device, on: bool);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_pwr_request_state"]
    fn trace_kgsl_pwr_request_state(device: *mut kgsl_device, state: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_pwr_set_state"]
    fn trace_kgsl_pwr_set_state(device: *mut kgsl_device, state: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_rail"]
    fn trace_kgsl_rail(device: *mut kgsl_device, on: bool);
    #[link_name = "__kabi_wrap_msm_kgsl_t8_trace_kgsl_thermal_constraint"]
    fn trace_kgsl_thermal_constraint(max_freq: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut clocks: [*const u8; 20] = unsafe { { let mut __init: [*const u8; 20] = core::mem::zeroed();
__init[0] = ((b"src_clk\0".as_ptr()) as *const u8);
__init[1] = ((b"core_clk\0".as_ptr()) as *const u8);
__init[2] = ((b"iface_clk\0".as_ptr()) as *const u8);
__init[3] = ((b"mem_clk\0".as_ptr()) as *const u8);
__init[4] = ((b"mem_iface_clk\0".as_ptr()) as *const u8);
__init[5] = ((b"alt_mem_iface_clk\0".as_ptr()) as *const u8);
__init[6] = ((b"rbbmtimer_clk\0".as_ptr()) as *const u8);
__init[7] = ((b"gtcu_clk\0".as_ptr()) as *const u8);
__init[8] = ((b"gtbu_clk\0".as_ptr()) as *const u8);
__init[9] = ((b"gtcu_iface_clk\0".as_ptr()) as *const u8);
__init[10] = ((b"alwayson_clk\0".as_ptr()) as *const u8);
__init[11] = ((b"isense_clk\0".as_ptr()) as *const u8);
__init[12] = ((b"rbcpr_clk\0".as_ptr()) as *const u8);
__init[13] = ((b"iref_clk\0".as_ptr()) as *const u8);
__init[14] = ((b"gmu_clk\0".as_ptr()) as *const u8);
__init[15] = ((b"ahb_clk\0".as_ptr()) as *const u8);
__init[16] = ((b"smmu_vote\0".as_ptr()) as *const u8);
__init[17] = ((b"apb_pclk\0".as_ptr()) as *const u8);
__init[18] = ((b"hub_cx_int_clk\0".as_ptr()) as *const u8);
__init[19] = ((b"gpu_cc_memnoc_gfx_clk\0".as_ptr()) as *const u8);
__init } };
    pub static mut dev_attr_temp: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"temp\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(temp_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_gpuclk: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gpuclk\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(gpuclk_show);
__init.store = Some(gpuclk_store);
__init } };
    pub static mut dev_attr_max_gpuclk: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"max_gpuclk\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(max_gpuclk_show);
__init.store = Some(max_gpuclk_store);
__init } };
    pub static mut dev_attr_idle_timer: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"idle_timer\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(idle_timer_show);
__init.store = Some(idle_timer_store);
__init } };
    pub static mut dev_attr_minbw_timer: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"minbw_timer\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(minbw_timer_show);
__init.store = Some(minbw_timer_store);
__init } };
    pub static mut dev_attr_gpubusy: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gpubusy\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(gpubusy_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_gpu_available_frequencies: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gpu_available_frequencies\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(gpu_available_frequencies_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_gpu_clock_stats: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gpu_clock_stats\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(gpu_clock_stats_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_max_pwrlevel: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"max_pwrlevel\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(max_pwrlevel_show);
__init.store = Some(max_pwrlevel_store);
__init } };
    pub static mut dev_attr_min_pwrlevel: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"min_pwrlevel\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(min_pwrlevel_show);
__init.store = Some(min_pwrlevel_store);
__init } };
    pub static mut dev_attr_thermal_pwrlevel: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"thermal_pwrlevel\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(thermal_pwrlevel_show);
__init.store = Some(thermal_pwrlevel_store);
__init } };
    pub static mut dev_attr_thermal_time: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"thermal_time\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(thermal_time_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_num_pwrlevels: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"num_pwrlevels\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(num_pwrlevels_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_reset_count: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"reset_count\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(reset_count_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_force_clk_on: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"force_clk_on\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(force_clk_on_show);
__init.store = Some(force_clk_on_store);
__init } };
    pub static mut dev_attr_force_bus_on: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"force_bus_on\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(force_bus_on_show);
__init.store = Some(force_bus_on_store);
__init } };
    pub static mut dev_attr_force_rail_on: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"force_rail_on\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(force_rail_on_show);
__init.store = Some(force_rail_on_store);
__init } };
    pub static mut dev_attr_bus_split: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"bus_split\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(bus_split_show);
__init.store = Some(bus_split_store);
__init } };
    pub static mut dev_attr_default_pwrlevel: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"default_pwrlevel\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(default_pwrlevel_show);
__init.store = Some(default_pwrlevel_store);
__init } };
    pub static mut dev_attr_popp: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"popp\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(popp_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_force_no_nap: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"force_no_nap\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(force_no_nap_show);
__init.store = Some(force_no_nap_store);
__init } };
    pub static mut dev_attr_gpu_busy_percentage: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"gpu_busy_percentage\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(gpu_busy_percentage_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_min_clock_mhz: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"min_clock_mhz\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(min_clock_mhz_show);
__init.store = Some(min_clock_mhz_store);
__init } };
    pub static mut dev_attr_max_clock_mhz: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"max_clock_mhz\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(max_clock_mhz_show);
__init.store = Some(max_clock_mhz_store);
__init } };
    pub static mut dev_attr_clock_mhz: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"clock_mhz\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(clock_mhz_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_freq_table_mhz: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"freq_table_mhz\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(freq_table_mhz_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_pwrscale: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"pwrscale\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(pwrscale_show);
__init.store = Some(pwrscale_store);
__init } };
    pub static mut pwrctrl_attr_list: [*const attribute; 28] = unsafe { { let mut __init: [*const attribute; 28] = core::mem::zeroed();
__init[0] = (((((&raw mut (dev_attr_gpuclk).attr)) as *mut attribute)) as *const attribute);
__init[1] = (((((&raw mut (dev_attr_max_gpuclk).attr)) as *mut attribute)) as *const attribute);
__init[2] = (((((&raw mut (dev_attr_idle_timer).attr)) as *mut attribute)) as *const attribute);
__init[3] = (((((&raw mut (dev_attr_minbw_timer).attr)) as *mut attribute)) as *const attribute);
__init[4] = (((((&raw mut (dev_attr_gpubusy).attr)) as *mut attribute)) as *const attribute);
__init[5] = (((((&raw mut (dev_attr_gpu_available_frequencies).attr)) as *mut attribute)) as *const attribute);
__init[6] = (((((&raw mut (dev_attr_gpu_clock_stats).attr)) as *mut attribute)) as *const attribute);
__init[7] = (((((&raw mut (dev_attr_max_pwrlevel).attr)) as *mut attribute)) as *const attribute);
__init[8] = (((((&raw mut (dev_attr_min_pwrlevel).attr)) as *mut attribute)) as *const attribute);
__init[9] = (((((&raw mut (dev_attr_thermal_pwrlevel).attr)) as *mut attribute)) as *const attribute);
__init[10] = (((((&raw mut (dev_attr_thermal_time).attr)) as *mut attribute)) as *const attribute);
__init[11] = (((((&raw mut (dev_attr_num_pwrlevels).attr)) as *mut attribute)) as *const attribute);
__init[12] = (((((&raw mut (dev_attr_reset_count).attr)) as *mut attribute)) as *const attribute);
__init[13] = (((((&raw mut (dev_attr_force_clk_on).attr)) as *mut attribute)) as *const attribute);
__init[14] = (((((&raw mut (dev_attr_force_bus_on).attr)) as *mut attribute)) as *const attribute);
__init[15] = (((((&raw mut (dev_attr_force_rail_on).attr)) as *mut attribute)) as *const attribute);
__init[16] = (((((&raw mut (dev_attr_force_no_nap).attr)) as *mut attribute)) as *const attribute);
__init[17] = (((((&raw mut (dev_attr_bus_split).attr)) as *mut attribute)) as *const attribute);
__init[18] = (((((&raw mut (dev_attr_default_pwrlevel).attr)) as *mut attribute)) as *const attribute);
__init[19] = (((((&raw mut (dev_attr_popp).attr)) as *mut attribute)) as *const attribute);
__init[20] = (((((&raw mut (dev_attr_gpu_busy_percentage).attr)) as *mut attribute)) as *const attribute);
__init[21] = (((((&raw mut (dev_attr_min_clock_mhz).attr)) as *mut attribute)) as *const attribute);
__init[22] = (((((&raw mut (dev_attr_max_clock_mhz).attr)) as *mut attribute)) as *const attribute);
__init[23] = (((((&raw mut (dev_attr_clock_mhz).attr)) as *mut attribute)) as *const attribute);
__init[24] = (((((&raw mut (dev_attr_freq_table_mhz).attr)) as *mut attribute)) as *const attribute);
__init[25] = (((((&raw mut (dev_attr_temp).attr)) as *mut attribute)) as *const attribute);
__init[26] = (((((&raw mut (dev_attr_pwrscale).attr)) as *mut attribute)) as *const attribute);
__init[27] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute);
__init } };
    pub static gpu_sysfs_attr_gpu_busy: kgsl_gpu_sysfs_attr = unsafe { { let mut __init: kgsl_gpu_sysfs_attr = core::mem::zeroed();
__init.attr.name = ((b"gpu_busy\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(_gpu_busy_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kgsl_device, *const u8, u64) -> i64>::None);
__init } };
    pub static gpu_sysfs_attr_gpu_min_clock: kgsl_gpu_sysfs_attr = unsafe { { let mut __init: kgsl_gpu_sysfs_attr = core::mem::zeroed();
__init.attr.name = ((b"gpu_min_clock\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_min_clock_mhz_show);
__init.store = Some(_min_clock_mhz_store);
__init } };
    pub static gpu_sysfs_attr_gpu_max_clock: kgsl_gpu_sysfs_attr = unsafe { { let mut __init: kgsl_gpu_sysfs_attr = core::mem::zeroed();
__init.attr.name = ((b"gpu_max_clock\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(_max_clock_mhz_show);
__init.store = Some(_max_clock_mhz_store);
__init } };
    pub static gpu_sysfs_attr_gpu_clock: kgsl_gpu_sysfs_attr = unsafe { { let mut __init: kgsl_gpu_sysfs_attr = core::mem::zeroed();
__init.attr.name = ((b"gpu_clock\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(_clock_mhz_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kgsl_device, *const u8, u64) -> i64>::None);
__init } };
    pub static gpu_sysfs_attr_gpu_freq_table: kgsl_gpu_sysfs_attr = unsafe { { let mut __init: kgsl_gpu_sysfs_attr = core::mem::zeroed();
__init.attr.name = ((b"gpu_freq_table\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(_freq_table_mhz_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kgsl_device, *const u8, u64) -> i64>::None);
__init } };
    pub static gpu_sysfs_attr_gpu_tmu: kgsl_gpu_sysfs_attr = unsafe { { let mut __init: kgsl_gpu_sysfs_attr = core::mem::zeroed();
__init.attr.name = ((b"gpu_tmu\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(_gpu_tmu_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kgsl_device, *const u8, u64) -> i64>::None);
__init } };
    pub static mut gpu_sysfs_attr_list: [*const attribute; 7] = unsafe { { let mut __init: [*const attribute; 7] = core::mem::zeroed();
__init[0] = (((&raw const (gpu_sysfs_attr_gpu_busy).attr)) as *const attribute);
__init[1] = (((&raw const (gpu_sysfs_attr_gpu_min_clock).attr)) as *const attribute);
__init[2] = (((&raw const (gpu_sysfs_attr_gpu_max_clock).attr)) as *const attribute);
__init[3] = (((&raw const (gpu_sysfs_attr_gpu_clock).attr)) as *const attribute);
__init[4] = (((&raw const (gpu_sysfs_attr_gpu_freq_table).attr)) as *const attribute);
__init[5] = (((&raw const (gpu_sysfs_attr_gpu_tmu).attr)) as *const attribute);
__init[6] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute);
__init } };
    pub static kgsl_cooling_ops: thermal_cooling_device_ops = unsafe { { let mut __init: thermal_cooling_device_ops = core::mem::zeroed();
__init.get_max_state = Some(kgsl_cooling_get_max_state);
__init.get_cur_state = Some(kgsl_cooling_get_cur_state);
__init.set_cur_state = Some(kgsl_cooling_set_cur_state);
__init } };
}
use __globals::clocks;
use __globals::dev_attr_temp;
use __globals::dev_attr_gpuclk;
use __globals::dev_attr_max_gpuclk;
use __globals::dev_attr_idle_timer;
use __globals::dev_attr_minbw_timer;
use __globals::dev_attr_gpubusy;
use __globals::dev_attr_gpu_available_frequencies;
use __globals::dev_attr_gpu_clock_stats;
use __globals::dev_attr_max_pwrlevel;
use __globals::dev_attr_min_pwrlevel;
use __globals::dev_attr_thermal_pwrlevel;
use __globals::dev_attr_thermal_time;
use __globals::dev_attr_num_pwrlevels;
use __globals::dev_attr_reset_count;
use __globals::dev_attr_force_clk_on;
use __globals::dev_attr_force_bus_on;
use __globals::dev_attr_force_rail_on;
use __globals::dev_attr_bus_split;
use __globals::dev_attr_default_pwrlevel;
use __globals::dev_attr_popp;
use __globals::dev_attr_force_no_nap;
use __globals::dev_attr_gpu_busy_percentage;
use __globals::dev_attr_min_clock_mhz;
use __globals::dev_attr_max_clock_mhz;
use __globals::dev_attr_clock_mhz;
use __globals::dev_attr_freq_table_mhz;
use __globals::dev_attr_pwrscale;
use __globals::pwrctrl_attr_list;
use __globals::gpu_sysfs_attr_gpu_busy;
use __globals::gpu_sysfs_attr_gpu_min_clock;
use __globals::gpu_sysfs_attr_gpu_max_clock;
use __globals::gpu_sysfs_attr_gpu_clock;
use __globals::gpu_sysfs_attr_gpu_freq_table;
use __globals::gpu_sysfs_attr_gpu_tmu;
use __globals::gpu_sysfs_attr_list;
use __globals::kgsl_cooling_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_kgsl_gpu_num_freqs: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad kgsl_gpu_num_freqs ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_kgsl_gpu_stat: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad kgsl_gpu_stat ; .previous");

// source line 79
unsafe extern "C" fn _adjust_pwrlevel(mut pwr: *mut kgsl_pwrctrl, mut level: u32, mut pwrc: *mut kgsl_pwr_constraint) -> u32 {
    let mut thermal_pwrlevel: u32 = { let mut __UNIQUE_ID_x__855: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).thermal_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) };
let mut __UNIQUE_ID_y__856: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).pmqos_max_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) };
(if ((__UNIQUE_ID_x__855) > (__UNIQUE_ID_y__856)) { __UNIQUE_ID_x__855 } else { __UNIQUE_ID_y__856 }) };
    let mut max_pwrlevel: u32 = { let mut __UNIQUE_ID_x__857: u32 = (*(pwr)).max_pwrlevel;
let mut __UNIQUE_ID_y__858: u32 = thermal_pwrlevel;
(if ((__UNIQUE_ID_x__857) > (__UNIQUE_ID_y__858)) { __UNIQUE_ID_x__857 } else { __UNIQUE_ID_y__858 }) };
    let mut min_pwrlevel: u32 = { let mut __UNIQUE_ID_x__859: u32 = (*(pwr)).min_pwrlevel;
let mut __UNIQUE_ID_y__860: u32 = thermal_pwrlevel;
(if ((__UNIQUE_ID_x__859) > (__UNIQUE_ID_y__860)) { __UNIQUE_ID_x__859 } else { __UNIQUE_ID_y__860 }) };
    match (((*(pwrc)).r#type) as i128) {
        1 => '__kf_sw_1: {
            {
                match (((*(pwrc)).sub_type) as i128) {
                    1 => '__kf_sw_2: {
                        return max_pwrlevel;
                    },
                    0 => '__kf_sw_2: {
                        return min_pwrlevel;
                    },
                    _ => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                }
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    if ((level) < (max_pwrlevel)) {
        return max_pwrlevel;
    }
    if ((level) > (min_pwrlevel)) {
        return min_pwrlevel;
    }
    return level;
}

// source line 117
unsafe extern "C" fn kgsl_pwrctrl_pwrlevel_change_settings(mut device: *mut kgsl_device, mut post: bool) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut old: u32 = (*(pwr)).previous_pwrlevel;
    let mut new: u32 = (*(pwr)).active_pwrlevel;
    if (((*(device)).state) != ((((2 as i32)) as u32))) {
        return;
    }
    if ((old) == (new)) {
        return;
    }
    (((*((*(device)).ftbl)).pwrlevel_change_settings).unwrap_unchecked())(device, old, new, post);
}

// source line 138
unsafe extern "C" fn kgsl_pwrctrl_adjust_pwrlevel(mut device: *mut kgsl_device, mut new_level: u32) -> u32 {
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut old_level: u32 = 0 as u32;
    let mut reset: bool = false;
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    '__lbl_done: {
        pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
        old_level = (*(pwr)).active_pwrlevel;
        reset = ((0 as i32)) != 0;
        if ((((((*(pwr)).constraint).r#type) != ((0 as u32)))) && (((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((*(pwr)).constraint).expires).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64))))))) {
            context = kgsl_context_get(device, ((*(pwr)).constraint).owner_id);
            if (!(!(context).is_null())) {
                reset = ((1 as i32)) != 0;
                break '__lbl_done;
            }
            if kgsl_check_timestamp(device, context, ((*(pwr)).constraint).owner_timestamp) {
                reset = ((1 as i32)) != 0;
                kgsl_context_put(context);
                break '__lbl_done;
            }
            ((*(pwr)).constraint).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(((atomic64_read((((((&raw mut ((*(device)).pwrctrl).interval_timeout)) as *mut atomic64_t)) as *const atomic64_t))) as u32))));
            kgsl_context_put(context);
        }
    } // label: done
    if reset {
        trace_kgsl_constraint(device, ((*(pwr)).constraint).r#type, old_level, (0 as u32));
        ((*(pwr)).constraint).expires = (0 as u64);
        ((*(pwr)).constraint).r#type = (0 as u32);
    }
    return _adjust_pwrlevel(pwr, new_level, (((&raw mut (*(pwr)).constraint)) as *mut kgsl_pwr_constraint));
    0 as u32
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_pwrlevel_change(mut device: *mut kgsl_device, mut new_level: u32) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut pwrlevel: *mut kgsl_pwrlevel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrlevel);
    let mut old_level: u32 = (*(pwr)).active_pwrlevel;
    new_level = kgsl_pwrctrl_adjust_pwrlevel(device, new_level);
    if ((new_level) == (old_level)) {
        return;
    }
    kgsl_pwrscale_update_stats(device);
    (*(pwr)).active_pwrlevel = new_level;
    (*(pwr)).previous_pwrlevel = old_level;
    if (((((*(pwr)).bus_mod) < ((0 as i32)))) || (((new_level) < (old_level)))) {
        (*(pwr)).bus_mod = (0 as i32);
        (*(pwr)).bus_percent_ab = (0 as u32);
    }
    if ((new_level) < (old_level)) {
        kgsl_bus_update(device, (((1 as i32)) as u32));
    }
    pwrlevel = (((((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).active_pwrlevel) as isize))) as *mut kgsl_pwrlevel);
    kgsl_pwrctrl_pwrlevel_change_settings(device, ((0 as i32)) != 0);
    (((*((*(device)).ftbl)).gpu_clock_set).unwrap_unchecked())(device, (*(pwr)).active_pwrlevel);
    _isense_clk_set_rate(pwr, (((*(pwr)).active_pwrlevel) as i32));
    if ((new_level) > (old_level)) {
        kgsl_bus_update(device, (((1 as i32)) as u32));
    }
    if !((*(pwr)).gpu_bimc_int_clk).is_null() {
        if (((((*(pwr)).active_pwrlevel) == ((0 as u32)))) && ((!((*(pwr)).gpu_bimc_interface_enabled)))) {
            kgsl_pwrctrl_clk_set_rate((*(pwr)).gpu_bimc_int_clk, (*(pwr)).gpu_bimc_int_clk_freq, ((b"bimc_gpu_clk\0".as_ptr()) as *const u8));
            _bimc_clk_prepare_enable(device, (*(pwr)).gpu_bimc_int_clk, ((b"bimc_gpu_clk\0".as_ptr()) as *const u8));
            (*(pwr)).gpu_bimc_interface_enabled = ((1 as i32)) != 0;
        } else {
            if (((((*(pwr)).previous_pwrlevel) == ((0 as u32)))) && (((((*(pwr)).gpu_bimc_interface_enabled) as i32)) != 0)) {
                clk_disable_unprepare((*(pwr)).gpu_bimc_int_clk);
                (*(pwr)).gpu_bimc_interface_enabled = ((0 as i32)) != 0;
            }
        }
    }
    kgsl_pwrctrl_pwrlevel_change_settings(device, ((1 as i32)) != 0);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_set_constraint(mut device: *mut kgsl_device, mut pwrc: *mut kgsl_pwr_constraint, mut id: u32, mut ts: u32) {
    let mut constraint: u32 = 0 as u32;
    let mut pwrc_old: *mut kgsl_pwr_constraint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwr_constraint);
    if ((((device) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device)))) || (((pwrc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwr_constraint))))) {
        return;
    }
    constraint = _adjust_pwrlevel((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl), ((*(device)).pwrctrl).active_pwrlevel, pwrc);
    pwrc_old = (((&raw mut ((*(device)).pwrctrl).constraint)) as *mut kgsl_pwr_constraint);
    if (((((*(pwrc_old)).r#type) == ((0 as u32)))) || ((((((*(pwrc_old)).sub_type) == ((0 as u32)))) && ((((*(pwrc)).sub_type) == ((((1 as i32)) as u32))))))) {
        (*(pwrc_old)).r#type = (*(pwrc)).r#type;
        (*(pwrc_old)).sub_type = (*(pwrc)).sub_type;
        (*(pwrc_old)).owner_id = id;
        (*(pwrc_old)).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(((atomic64_read((((((&raw mut ((*(device)).pwrctrl).interval_timeout)) as *mut atomic64_t)) as *const atomic64_t))) as u32))));
        (*(pwrc_old)).owner_timestamp = ts;
        kgsl_pwrctrl_pwrlevel_change(device, constraint);
        trace_kgsl_constraint(device, (*(pwrc_old)).r#type, constraint, (((1 as i32)) as u32));
    } else {
        if (((((*(pwrc_old)).r#type) == ((*(pwrc)).r#type))) && ((((*(pwrc_old)).sub_type) == ((*(pwrc)).sub_type)))) {
            (*(pwrc_old)).owner_id = id;
            (*(pwrc_old)).owner_timestamp = ts;
            (*(pwrc_old)).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(((atomic64_read((((((&raw mut ((*(device)).pwrctrl).interval_timeout)) as *mut atomic64_t)) as *const atomic64_t))) as u32))));
        }
    }
}

// source line 318
unsafe extern "C" fn kgsl_pwrctrl_set_thermal_limit(mut device: *mut kgsl_device, mut level: u32) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    if ((level) >= ((*(pwr)).num_pwrlevels)) {
        level = (((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)));
    }
    if (dev_pm_qos_request_active((((&raw mut (*(pwr)).sysfs_thermal_req)) as *mut dev_pm_qos_request))) != 0 {
        ret = dev_pm_qos_update_request((((&raw mut (*(pwr)).sysfs_thermal_req)) as *mut dev_pm_qos_request), (({ let __a: u32 = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((level) as isize))).gpu_freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32));
    }
    return (if ((ret) < ((0 as i32))) { ret } else { (0 as i32) });
}

// source line 334
unsafe extern "C" fn thermal_pwrlevel_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    let mut level: u32 = 0 as u32;
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (level))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    ret = kgsl_pwrctrl_set_thermal_limit(device, level);
    if (ret) != 0 {
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 353
unsafe extern "C" fn thermal_pwrlevel_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut thermal_pwrlevel: u32 = { let mut __UNIQUE_ID_x__863: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).thermal_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) };
let mut __UNIQUE_ID_y__864: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).pmqos_max_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) };
(if ((__UNIQUE_ID_x__863) > (__UNIQUE_ID_y__864)) { __UNIQUE_ID_x__863 } else { __UNIQUE_ID_y__864 }) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), thermal_pwrlevel)) as i64);
}

// source line 365
unsafe extern "C" fn thermal_time_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return ((scnprintf(buf, (4096 as u64), ((b"%llu\n\0".as_ptr()) as *const u8), ((*(device)).pwrctrl).thermal_time)) as i64);
}

// source line 373
unsafe extern "C" fn max_pwrlevel_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = 0 as i32;
    let mut level: u32 = (0 as u32);
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (level))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if ((level) > ((*(pwr)).min_pwrlevel)) {
        level = (*(pwr)).min_pwrlevel;
    }
    (*(pwr)).max_pwrlevel = level;
    kgsl_pwrctrl_pwrlevel_change(device, (*(pwr)).active_pwrlevel);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 401
unsafe extern "C" fn max_pwrlevel_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    return ((scnprintf(buf, (4096 as u64), ((b"%u\n\0".as_ptr()) as *const u8), (*(pwr)).max_pwrlevel)) as i64);
}

// source line 411
unsafe extern "C" fn kgsl_pwrctrl_min_pwrlevel_set(mut device: *mut kgsl_device, mut level: i32) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if ((((level) as u32)) > ((*(pwr)).min_render_pwrlevel)) {
        level = (((*(pwr)).min_render_pwrlevel) as i32);
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if ((((level) as u32)) < ((*(pwr)).max_pwrlevel)) {
        level = (((*(pwr)).max_pwrlevel) as i32);
    }
    (*(pwr)).min_pwrlevel = ((level) as u32);
    kgsl_pwrctrl_pwrlevel_change(device, (*(pwr)).active_pwrlevel);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 433
unsafe extern "C" fn min_pwrlevel_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    let mut level: u32 = (0 as u32);
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (level))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    kgsl_pwrctrl_min_pwrlevel_set(device, ((level) as i32));
    return ((count) as i64);
}

// source line 450
unsafe extern "C" fn min_pwrlevel_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    return ((scnprintf(buf, (4096 as u64), ((b"%u\n\0".as_ptr()) as *const u8), (*(pwr)).min_pwrlevel)) as i64);
}

// source line 459
unsafe extern "C" fn num_pwrlevels_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (*(pwr)).num_pwrlevels)) as i64);
}

// source line 471
unsafe extern "C" fn _get_nearest_pwrlevel(mut pwr: *mut kgsl_pwrctrl, mut clock: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            if (({ let mut __x: i32 = ((((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq).wrapping_sub(clock))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) < ((5000000 as i32))) {
                return i;
            }
        }
    }
    return ((34 as i32)).wrapping_neg();
}

// source line 483
unsafe extern "C" fn max_gpuclk_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut freq: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut level: i32 = 0 as i32;
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (freq))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    level = _get_nearest_pwrlevel((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl), freq);
    if ((level) < ((0 as i32))) {
        return ((level) as i64);
    }
    ret = kgsl_pwrctrl_set_thermal_limit(device, ((level) as u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 511
unsafe extern "C" fn max_gpuclk_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut max_pwrlevel: u32 = { let mut __UNIQUE_ID_x__867: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).thermal_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) };
let mut __UNIQUE_ID_y__868: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).pmqos_max_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) };
(if ((__UNIQUE_ID_x__867) > (__UNIQUE_ID_y__868)) { __UNIQUE_ID_x__867 } else { __UNIQUE_ID_y__868 }) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(device)).pwrctrl).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((max_pwrlevel) as isize))).gpu_freq)) as i64);
}

// source line 523
unsafe extern "C" fn gpuclk_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut val: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    let mut level: i32 = 0 as i32;
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    level = _get_nearest_pwrlevel(pwr, val);
    if ((level) >= ((0 as i32))) {
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        kgsl_pwrctrl_pwrlevel_change(device, ((level) as u32));
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    }
    return ((count) as i64);
}

// source line 546
unsafe extern "C" fn gpuclk_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return ((scnprintf(buf, (4096 as u64), ((b"%ld\n\0".as_ptr()) as *const u8), kgsl_pwrctrl_active_freq((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl)))) as i64);
}

// source line 556
unsafe extern "C" fn idle_timer_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut val: u32 = (0 as u32);
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((val) > (jiffies_to_usecs((((4611686018427387902 as i64)) as u64)))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    atomic64_set((((&raw mut ((*(device)).pwrctrl).interval_timeout)) as *mut atomic64_t), ((val) as i64));
    return ((count) as i64);
}

// source line 581
unsafe extern "C" fn idle_timer_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return ((scnprintf(buf, (4096 as u64), ((b"%llu\n\0".as_ptr()) as *const u8), atomic64_read((((((&raw mut ((*(device)).pwrctrl).interval_timeout)) as *mut atomic64_t)) as *const atomic64_t)))) as i64);
}

// source line 590
unsafe extern "C" fn minbw_timer_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((((95 as i32)).wrapping_neg()) as i64);
}

// source line 597
unsafe extern "C" fn minbw_timer_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"0\n\0".as_ptr()) as *const u8))) as i64);
}

// source line 604
unsafe extern "C" fn gpubusy_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut stats: *mut kgsl_clk_stats = (((&raw mut ((*(device)).pwrctrl).clk_stats)) as *mut kgsl_clk_stats);
    ret = scnprintf(buf, (4096 as u64), ((b"%7d %7d\n\0".as_ptr()) as *const u8), (*(stats)).busy_old, (*(stats)).total_old);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).pwrctrl).power_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(device)).pwrctrl).power_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(device)).pwrctrl).power_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        (*(stats)).busy_old = (0 as u32);
        (*(stats)).total_old = (0 as u32);
    }
    return ((ret) as i64);
}

// source line 620
unsafe extern "C" fn gpu_available_frequencies_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut index: i32 = 0 as i32;
    let mut num_chars: i32 = (0 as i32);
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
            { let __old = num_chars; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(((num_chars) as u64)))).wrapping_sub((((1 as i32)) as u64))), ((b"%d \0".as_ptr()) as *const u8), ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((index) as isize))).gpu_freq)); num_chars = __nv; __nv };
            if ((((num_chars) as u64)) >= ((4094 as u64))) {
                break '__kf_loop_1;
            }
        }
    }
    (*(buf).wrapping_offset(({ let __old = num_chars; let __nv = (__old).wrapping_add(1); num_chars = __nv; __old }) as isize)) = (((10 as i32)) as u8);
    return ((num_chars) as i64);
}

// source line 640
unsafe extern "C" fn gpu_clock_stats_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut index: i32 = 0 as i32;
    let mut num_chars: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kgsl_pwrscale_update_stats(device);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
            { let __old = num_chars; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((num_chars) as isize), (((4096 as u64)).wrapping_sub(((num_chars) as u64))), ((b"%llu \0".as_ptr()) as *const u8), (*((((&raw mut (*(pwr)).clock_times)) as *mut u64)).wrapping_offset((index) as isize)))); num_chars = __nv; __nv };
        }
    }
    if ((((num_chars) as u64)) < ((4096 as u64))) {
        (*(buf).wrapping_offset(({ let __old = num_chars; let __nv = (__old).wrapping_add(1); num_chars = __nv; __old }) as isize)) = (((10 as i32)) as u8);
    }
    return ((num_chars) as i64);
}

// source line 660
unsafe extern "C" fn reset_count_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (*(device)).reset_counter)) as i64);
}

// source line 668
unsafe extern "C" fn __force_on(mut device: *mut kgsl_device, mut flag: i32, mut on: i32) {
    if (on) != 0 {
        match ((flag) as i128) {
            1 => '__kf_sw_1: {
                kgsl_pwrctrl_pwrrail(device, ((1 as i32)) != 0);
                kgsl_pwrctrl_clk(device, ((1 as i32)) != 0, (2 as i32));
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                kgsl_pwrctrl_axi(device, ((1 as i32)) != 0);
                break '__kf_sw_1;
            },
            0 => '__kf_sw_1: {
                kgsl_pwrctrl_pwrrail(device, ((1 as i32)) != 0);
                break '__kf_sw_1;
            },
            _ => {}
        }
        set_bit(((flag) as i64), (((((&raw mut ((*(device)).pwrctrl).ctrl_flags)) as *mut u64)) as *mut u64));
    } else {
        clear_bit(((flag) as i64), (((((&raw mut ((*(device)).pwrctrl).ctrl_flags)) as *mut u64)) as *mut u64));
    }
}

// source line 691
unsafe extern "C" fn __force_on_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8, mut flag: i32) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((generic_test_bit(((flag) as u64), (((((&raw mut ((*(device)).pwrctrl).ctrl_flags)) as *mut u64)) as *const u64))) as i32))) as i64);
}

// source line 701
unsafe extern "C" fn __force_on_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64, mut flag: i32) -> i64 {
    let mut val: u32 = (0 as u32);
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if gmu_core_gpmu_isenabled(device) {
        return ((((95 as i32)).wrapping_neg()) as i64);
    }
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    __force_on(device, flag, ((val) as i32));
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 724
unsafe extern "C" fn force_clk_on_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return __force_on_show(dev, attr, buf, (1 as i32));
}

// source line 730
unsafe extern "C" fn force_clk_on_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return __force_on_store(dev, attr, buf, count, (1 as i32));
}

// source line 737
unsafe extern "C" fn force_bus_on_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return __force_on_show(dev, attr, buf, (2 as i32));
}

// source line 743
unsafe extern "C" fn force_bus_on_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return __force_on_store(dev, attr, buf, count, (2 as i32));
}

// source line 750
unsafe extern "C" fn force_rail_on_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return __force_on_show(dev, attr, buf, (0 as i32));
}

// source line 756
unsafe extern "C" fn force_rail_on_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return __force_on_store(dev, attr, buf, count, (0 as i32));
}

// source line 763
unsafe extern "C" fn force_no_nap_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"0\n\0".as_ptr()) as *const u8))) as i64);
}

// source line 770
unsafe extern "C" fn force_no_nap_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((((95 as i32)).wrapping_neg()) as i64);
}

// source line 778
unsafe extern "C" fn bus_split_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((((*(device)).pwrctrl).bus_control) as i32))) as i64);
}

// source line 787
unsafe extern "C" fn bus_split_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut val: u32 = (0 as u32);
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut ret: i32 = kstrtou32(buf, (0 as u32), (((&raw mut (val))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    ((*(device)).pwrctrl).bus_control = ((if (val) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 806
unsafe extern "C" fn default_pwrlevel_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((*(device)).pwrctrl).default_pwrlevel)) as i64);
}

// source line 815
unsafe extern "C" fn default_pwrlevel_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut pwrscale: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    let mut ret: i32 = 0 as i32;
    let mut level: u32 = (0 as u32);
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (level))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((level) >= ((*(pwr)).num_pwrlevels)) {
        return ((count) as i64);
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    (*(pwr)).default_pwrlevel = level;
    (((*(pwrscale)).gpu_profile).profile).initial_freq = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((level) as isize))).gpu_freq) as u64);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 841
unsafe extern "C" fn popp_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"0\n\0".as_ptr()) as *const u8))) as i64);
}

// source line 849
unsafe extern "C" fn _gpu_busy_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut stats: *mut kgsl_clk_stats = (((&raw mut ((*(device)).pwrctrl).clk_stats)) as *mut kgsl_clk_stats);
    let mut busy_percent: u32 = (0 as u32);
    if (((*(stats)).total_old) != ((0 as u32))) {
        busy_percent = { let __a: u32 = (((*(stats)).busy_old).wrapping_mul((((100 as i32)) as u32))); let __b: u32 = (*(stats)).total_old; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    ret = scnprintf(buf, (4096 as u64), ((b"%d %%\n\0".as_ptr()) as *const u8), busy_percent);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).pwrctrl).power_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(device)).pwrctrl).power_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(device)).pwrctrl).power_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        (*(stats)).busy_old = (0 as u32);
        (*(stats)).total_old = (0 as u32);
    }
    return ((ret) as i64);
}

// source line 869
unsafe extern "C" fn gpu_busy_percentage_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return _gpu_busy_show(device, buf);
}

// source line 878
unsafe extern "C" fn _min_clock_mhz_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), { let __a: u32 = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).min_pwrlevel) as isize))).gpu_freq; let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) as i64);
}

// source line 888
unsafe extern "C" fn min_clock_mhz_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return _min_clock_mhz_show(device, buf);
}

// source line 897
unsafe extern "C" fn _min_clock_mhz_store(mut device: *mut kgsl_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut level: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut freq: u32 = 0 as u32;
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (freq))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    { let __old = freq; let __nv = __old.wrapping_mul((((1000000 as i32)) as u32)); freq = __nv; __nv };
    level = _get_nearest_pwrlevel(pwr, freq);
    if ((level) >= ((0 as i32))) {
        kgsl_pwrctrl_min_pwrlevel_set(device, level);
    }
    return ((count) as i64);
}

// source line 917
unsafe extern "C" fn min_clock_mhz_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return _min_clock_mhz_store(device, buf, count);
}

// source line 926
unsafe extern "C" fn _max_clock_mhz_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut max_pwrlevel: u32 = { let mut __UNIQUE_ID_x__871: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).thermal_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) };
let mut __UNIQUE_ID_y__872: u32 = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).pmqos_max_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) };
(if ((__UNIQUE_ID_x__871) > (__UNIQUE_ID_y__872)) { __UNIQUE_ID_x__871 } else { __UNIQUE_ID_y__872 }) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), { let __a: u32 = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((max_pwrlevel) as isize))).gpu_freq; let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) as i64);
}

// source line 936
unsafe extern "C" fn max_clock_mhz_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return _max_clock_mhz_show(device, buf);
}

// source line 944
unsafe extern "C" fn _max_clock_mhz_store(mut device: *mut kgsl_device, mut buf: *const u8, mut count: u64) -> i64 {
    let mut freq: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut level: i32 = 0 as i32;
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (freq))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    level = _get_nearest_pwrlevel((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl), ((freq).wrapping_mul((((1000000 as i32)) as u32))));
    if ((level) < ((0 as i32))) {
        return ((level) as i64);
    }
    ret = kgsl_pwrctrl_set_thermal_limit(device, ((level) as u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    return ((count) as i64);
}

// source line 970
unsafe extern "C" fn max_clock_mhz_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return _max_clock_mhz_store(device, buf, count);
}

// source line 979
unsafe extern "C" fn _clock_mhz_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%ld\n\0".as_ptr()) as *const u8), { let __a: u64 = kgsl_pwrctrl_active_freq((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl)); let __b: u64 = (((1000000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) as i64);
}

// source line 985
unsafe extern "C" fn clock_mhz_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return _clock_mhz_show(device, buf);
}

// source line 993
unsafe extern "C" fn _freq_table_mhz_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut index: i32 = 0 as i32;
    let mut num_chars: i32 = (0 as i32);
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((((index) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
            { let __old = num_chars; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(((num_chars) as u64)))).wrapping_sub((((1 as i32)) as u64))), ((b"%d \0".as_ptr()) as *const u8), { let __a: u32 = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((index) as isize))).gpu_freq; let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })); num_chars = __nv; __nv };
            if ((((num_chars) as u64)) >= ((4094 as u64))) {
                break '__kf_loop_1;
            }
        }
    }
    (*(buf).wrapping_offset(({ let __old = num_chars; let __nv = (__old).wrapping_add(1); num_chars = __nv; __old }) as isize)) = (((10 as i32)) as u8);
    return ((num_chars) as i64);
}

// source line 1013
unsafe extern "C" fn freq_table_mhz_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return _freq_table_mhz_show(device, buf);
}

// source line 1022
unsafe extern "C" fn _gpu_tmu_show(mut device: *mut kgsl_device, mut buf: *mut u8) -> i64 {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut thermal_dev: *mut thermal_zone_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut thermal_zone_device);
    let mut temperature: i32 = (0 as i32);
    let mut max_temp: i32 = (0 as i32);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    dev = (((&raw mut (*((*(device)).pdev)).dev)) as *mut device);
    {
        { { let __v: *mut property = of_find_property((((*(dev)).of_node) as *const device_node), ((b"qcom,tzone-names\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32)); prop = __v; __v }; { let __v: *const u8 = of_prop_next_string(((prop) as *const property), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)); name = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *const u8 = of_prop_next_string(((prop) as *const property), name); name = __v; __v }; }
            if !(!(name).is_null()) { break '__kf_loop_1; }
            thermal_dev = thermal_zone_get_zone_by_name(name);
            if __kforge_is_err(((thermal_dev) as *const core::ffi::c_void)) {
                continue '__kf_loop_1;
            }
            if (thermal_zone_get_temp(thermal_dev, (((&raw mut (temperature))) as *mut i32))) != 0 {
                continue '__kf_loop_1;
            }
            max_temp = { let mut __UNIQUE_ID_x__873: i32 = temperature;
let mut __UNIQUE_ID_y__874: i32 = max_temp;
{
    {
    }
}
(if ((__UNIQUE_ID_x__873) > (__UNIQUE_ID_y__874)) { __UNIQUE_ID_x__873 } else { __UNIQUE_ID_y__874 }) };
        }
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), max_temp)) as i64);
}

// source line 1048
unsafe extern "C" fn temp_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    return _gpu_tmu_show(device, buf);
}

// source line 1057
unsafe extern "C" fn pwrscale_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    let mut enable: u32 = (0 as u32);
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (enable))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (enable) != 0 {
        kgsl_pwrscale_enable(device);
    } else {
        kgsl_pwrscale_disable(device, ((0 as i32)) != 0);
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 1081
unsafe extern "C" fn pwrscale_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut psc: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    return ((scnprintf(buf, (4096 as u64), ((b"%u\n\0".as_ptr()) as *const u8), (((*(psc)).enabled) as i32))) as i64);
}

// source line 1168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_init_sysfs(mut device: *mut kgsl_device) -> i32 {
    let mut ret: i32 = sysfs_create_files((((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), (((((&raw mut (pwrctrl_attr_list))) as *mut *const attribute)) as *const *const attribute));
    if (ret) != 0 {
        return ret;
    }
    if (!((kobject::__bf_get_state_in_sysfs((((&raw mut (*(device)).gpu_sysfs_kobj)) as *const kobject))) != 0)) {
        return (0 as i32);
    }
    return sysfs_create_files((((&raw mut (*(device)).gpu_sysfs_kobj)) as *mut kobject), (((((&raw mut (gpu_sysfs_attr_list))) as *mut *const attribute)) as *const *const attribute));
}

// source line 1186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_busy_time(mut device: *mut kgsl_device, mut time: u64, mut busy: u64) {
    let mut stats: *mut kgsl_clk_stats = (((&raw mut ((*(device)).pwrctrl).clk_stats)) as *mut kgsl_clk_stats);
    { let __lp = ((&raw mut (*(stats)).total)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((time) as u32)); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(stats)).busy)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((busy) as u32)); *__lp = __nv; __nv };
    if (((*(stats)).total) < ((((1000000 as i32)) as u32))) {
        return;
    }
    (*(stats)).total_old = (*(stats)).total;
    (*(stats)).busy_old = (*(stats)).busy;
    (*(stats)).total = (0 as u32);
    (*(stats)).busy = (0 as u32);
    trace_kgsl_gpubusy(device, (*(stats)).busy_old, (*(stats)).total_old);
}

// source line 1205
unsafe extern "C" fn kgsl_pwrctrl_clk(mut device: *mut kgsl_device, mut state: bool, mut requested_state: i32) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut i: i32 = (0 as i32);
    if gmu_core_gpmu_isenabled(device) {
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    if (!(state)) {
        if test_and_clear_bit((((1 as i32)) as i64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *mut u64)) {
            trace_kgsl_clk(device, state, ((kgsl_pwrctrl_active_freq(pwr)) as u32));
            if ((!((*(pwr)).gpu_bimc_int_clk).is_null()) && (((((*(pwr)).gpu_bimc_interface_enabled) as i32)) != 0)) {
                clk_disable_unprepare((*(pwr)).gpu_bimc_int_clk);
                (*(pwr)).gpu_bimc_interface_enabled = ((0 as i32)) != 0;
            }
            {
                i = (19 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) > ((0 as i32)))) { break '__kf_loop_1; }
                    clk_disable((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset((i) as isize)));
                }
            }
            if ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((0 as i32)) as isize))).gpu_freq) > ((0 as u32))) {
                {
                    i = (19 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) > ((0 as i32)))) { break '__kf_loop_2; }
                        clk_unprepare((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset((i) as isize)));
                    }
                }
                (((*((*(device)).ftbl)).gpu_clock_set).unwrap_unchecked())(device, (((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32))));
                _isense_clk_set_rate(pwr, (((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as i32));
            }
            kgsl_mmu_disable_clk((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu));
        } else {
            if ((requested_state) == ((128 as i32))) {
                {
                    i = (19 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) > ((0 as i32)))) { break '__kf_loop_3; }
                        clk_unprepare((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset((i) as isize)));
                    }
                }
                if ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((0 as i32)) as isize))).gpu_freq) > ((0 as u32))) {
                    (((*((*(device)).ftbl)).gpu_clock_set).unwrap_unchecked())(device, (((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32))));
                    _isense_clk_set_rate(pwr, (((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as i32));
                }
            }
        }
    } else {
        if (!(test_and_set_bit((((1 as i32)) as i64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *mut u64)))) {
            trace_kgsl_clk(device, state, ((kgsl_pwrctrl_active_freq(pwr)) as u32));
            if ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((0 as i32)) as isize))).gpu_freq) > ((0 as u32))) {
                (((*((*(device)).ftbl)).gpu_clock_set).unwrap_unchecked())(device, (*(pwr)).active_pwrlevel);
                _isense_clk_set_rate(pwr, (((*(pwr)).active_pwrlevel) as i32));
            }
            {
                i = (19 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) > ((0 as i32)))) { break '__kf_loop_4; }
                    _gpu_clk_prepare_enable(device, (*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset((i) as isize)), (*((((&raw mut (clocks))) as *const *const u8)).wrapping_offset((i) as isize)));
                }
            }
            if !((*(pwr)).gpu_bimc_int_clk).is_null() {
                if (((((*(pwr)).active_pwrlevel) == ((0 as u32)))) && ((!((*(pwr)).gpu_bimc_interface_enabled)))) {
                    kgsl_pwrctrl_clk_set_rate((*(pwr)).gpu_bimc_int_clk, (*(pwr)).gpu_bimc_int_clk_freq, ((b"bimc_gpu_clk\0".as_ptr()) as *const u8));
                    _bimc_clk_prepare_enable(device, (*(pwr)).gpu_bimc_int_clk, ((b"bimc_gpu_clk\0".as_ptr()) as *const u8));
                    (*(pwr)).gpu_bimc_interface_enabled = ((1 as i32)) != 0;
                }
            }
            kgsl_mmu_enable_clk((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu));
        }
    }
}

// source line 1292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_axi(mut device: *mut kgsl_device, mut state: bool) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    if (!(state)) {
        if test_and_clear_bit((((2 as i32)) as i64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *mut u64)) {
            trace_kgsl_bus(device, state);
            return kgsl_bus_update(device, (0 as u32));
        }
    } else {
        if (!(test_and_set_bit((((2 as i32)) as i64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *mut u64)))) {
            trace_kgsl_bus(device, state);
            return kgsl_bus_update(device, (((1 as i32)) as u32));
        }
    }
    return (0 as i32);
}

// source line 1316
unsafe extern "C" fn kgsl_genpd_disable_wait(mut dev: *mut device, mut timeout: u32) -> i32 {
    let mut tout: i64 = ktime_add_us(ktime_get(), ((((((timeout) as i64)).wrapping_mul((1000 as i64)))) as u64));
    let mut ret: i32 = pm_runtime_put_sync(dev);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    {
        '__kf_loop_1: loop {
            if (!(kgsl_genpd_is_enabled(dev))) {
                return (0 as i32);
            }
            if ((ktime_compare(ktime_get(), tout)) > ((0 as i32))) {
                return (if (!(kgsl_genpd_is_enabled(dev))) { (0 as i32) } else { ((110 as i32)).wrapping_neg() });
            }
            usleep_range((((26 as i32)) as u64), (((100 as i32)) as u64));
        }
    }
    0 as i32
}

// source line 1336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regulator_disable_wait(mut reg: *mut regulator, mut timeout: u32) -> i32 {
    let mut tout: i64 = ktime_add_us(ktime_get(), ((((((timeout) as i64)).wrapping_mul((1000 as i64)))) as u64));
    let mut ret: i32 = regulator_disable(reg);
    if (ret) != 0 {
        return ret;
    }
    {
        '__kf_loop_1: loop {
            if (!((regulator_is_enabled(reg)) != 0)) {
                return (0 as i32);
            }
            if ((ktime_compare(ktime_get(), tout)) > ((0 as i32))) {
                return (if (!((regulator_is_enabled(reg)) != 0)) { (0 as i32) } else { ((110 as i32)).wrapping_neg() });
            }
            usleep_range((((26 as i32)) as u64), (((100 as i32)) as u64));
        }
    }
    0 as i32
}

// source line 1356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_enable_cx_gdsc(mut device: *mut kgsl_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = 0 as i32;
    if (((!(!((*(pwr)).cx_regulator).is_null()))) && ((!(!((*(pwr)).gmu_cx_pd).is_null())))) {
        return (0 as i32);
    }
    ret = ((wait_for_completion_timeout((((&raw mut (*(pwr)).cx_gdsc_gate)) as *mut completion), msecs_to_jiffies((((5000 as i32)) as u32)))) as i32);
    if (!((ret) != 0)) {
        if !((*(pwr)).cx_regulator).is_null() {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU CX wait timeout. Dumping CX votes:\n\0".as_ptr()) as *const u8));
 };
            qcom_clk_dump((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk), (*(pwr)).cx_regulator, ((0 as i32)) != 0);
        } else {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU CX wait timeout\n\0".as_ptr()) as *const u8));
 };
        }
    }
    if !((*(pwr)).cx_regulator).is_null() {
        ret = regulator_enable((*(pwr)).cx_regulator);
    } else {
        ret = pm_runtime_resume_and_get((*(pwr)).gmu_cx_pd);
    }
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to enable CX gdsc, error %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
    kgsl_mmu_send_tlb_hint((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), ((0 as i32)) != 0);
    (*(pwr)).cx_gdsc_wait = ((0 as i32)) != 0;
    return ret;
}

// source line 1388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_enable_gx_gdsc(mut device: *mut kgsl_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = 0 as i32;
    if (((!(!((*(pwr)).gx_regulator).is_null()))) && ((!(!((*(pwr)).gx_pd).is_null())))) {
        return (0 as i32);
    }
    if !((*(pwr)).gx_regulator).is_null() {
        ret = regulator_enable((*(pwr)).gx_regulator);
    } else {
        ret = pm_runtime_resume_and_get((*(pwr)).gx_pd);
    }
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to enable GX gdsc, error %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 1407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_disable_cx_gdsc(mut device: *mut kgsl_device) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if (((!(!((*(pwr)).cx_regulator).is_null()))) && ((!(!((*(pwr)).gmu_cx_pd).is_null())))) {
        return;
    }
    kgsl_mmu_send_tlb_hint((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), ((1 as i32)) != 0);
    reinit_completion((((&raw mut (*(pwr)).cx_gdsc_gate)) as *mut completion));
    (*(pwr)).cx_gdsc_wait = ((1 as i32)) != 0;
    if !((*(pwr)).cx_regulator).is_null() {
        regulator_disable((*(pwr)).cx_regulator);
    } else {
        pm_runtime_put_sync((*(pwr)).gmu_cx_pd);
    }
}

// source line 1424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_disable_gx_gdsc(mut device: *mut kgsl_device) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = 0 as i32;
    if (((!(!((*(pwr)).gx_regulator).is_null()))) && ((!(!((*(pwr)).gx_pd).is_null())))) {
        return;
    }
    if !((*(pwr)).gx_regulator).is_null() {
        ret = kgsl_regulator_disable_wait((*(pwr)).gx_regulator, (((200 as i32)) as u32));
    } else {
        ret = kgsl_genpd_disable_wait((*(pwr)).gx_pd, (((200 as i32)) as u32));
    }
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"vdd is stuck on, error %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
}

// source line 1441
unsafe extern "C" fn enable_gdscs(mut device: *mut kgsl_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = 0 as i32;
    if test_and_set_bit((0 as i64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *mut u64)) {
        return (0 as i32);
    }
    ret = kgsl_pwrctrl_enable_cx_gdsc(device);
    if (!((ret) != 0)) {
        ret = kgsl_regulator_set_voltage((*(device)).dev, (*(pwr)).gx_regulator_parent, (*(pwr)).gx_regulator_parent_min_corner);
        if (!((ret) != 0)) {
            ret = kgsl_pwrctrl_enable_gx_gdsc(device);
        }
    }
    if (ret) != 0 {
        clear_bit((0 as i64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *mut u64));
        return ret;
    }
    trace_kgsl_rail(device, ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 1468
unsafe extern "C" fn kgsl_pwrctrl_probe_cx_gdsc(mut device: *mut kgsl_device, mut pdev: *mut platform_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"power-domains\0".as_ptr()) as *const u8)) {
        let mut cx_pd: *mut device = dev_pm_domain_attach_by_name((((&raw mut (*(pdev)).dev)) as *mut device), ((b"cx\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((cx_pd) as *const core::ffi::c_void)) {
            dev_err_probe((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((__kforge_ptr_err(((cx_pd) as *const core::ffi::c_void))) as i32), ((b"Failed to attach cx power domain\n\0".as_ptr()) as *const u8));
            return (((if (((__kforge_is_err(((cx_pd) as *const core::ffi::c_void))) as i32)) != 0 { __kforge_ptr_err(((cx_pd) as *const core::ffi::c_void)) } else { ((((22 as i32)).wrapping_neg()) as i64) })) as i32);
        }
        (*(pwr)).cx_pd = cx_pd;
        (*(pwr)).gmu_cx_pd = dev_pm_domain_attach_by_name((((&raw mut (*(pdev)).dev)) as *mut device), ((b"gmu_cx\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((*(pwr)).gmu_cx_pd) as *const core::ffi::c_void)) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to attach GMU cx power domain, falling back to cx pd\n\0".as_ptr()) as *const u8));
 };
            (*(pwr)).gmu_cx_pd = cx_pd;
        }
    } else {
        let mut cx_regulator: *mut regulator = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"vddcx\0".as_ptr()) as *const u8));
        if __kforge_is_err(((cx_regulator) as *const core::ffi::c_void)) {
            dev_err_probe((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((__kforge_ptr_err(((cx_regulator) as *const core::ffi::c_void))) as i32), ((b"Couldn't get the vddcx\n\0".as_ptr()) as *const u8));
            return ((__kforge_ptr_err(((cx_regulator) as *const core::ffi::c_void))) as i32);
        }
        (*(pwr)).cx_regulator = cx_regulator;
    }
    return (0 as i32);
}

// source line 1504
unsafe extern "C" fn kgsl_pwrctrl_probe_gx_gdsc(mut device: *mut kgsl_device, mut pdev: *mut platform_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"power-domains\0".as_ptr()) as *const u8)) {
        let mut gx_pd: *mut device = dev_pm_domain_attach_by_name((((&raw mut (*(pdev)).dev)) as *mut device), ((b"gx\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((gx_pd) as *const core::ffi::c_void)) {
            dev_err_probe((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((__kforge_ptr_err(((gx_pd) as *const core::ffi::c_void))) as i32), ((b"Failed to attach gx power domain\n\0".as_ptr()) as *const u8));
            return (((if (((__kforge_is_err(((gx_pd) as *const core::ffi::c_void))) as i32)) != 0 { __kforge_ptr_err(((gx_pd) as *const core::ffi::c_void)) } else { ((((22 as i32)).wrapping_neg()) as i64) })) as i32);
        }
        (*(pwr)).gx_pd = gx_pd;
        dev_pm_syscore_device((*(pwr)).gx_pd, ((1 as i32)) != 0);
    } else {
        let mut gx_regulator: *mut regulator = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"vdd\0".as_ptr()) as *const u8));
        if __kforge_is_err(((gx_regulator) as *const core::ffi::c_void)) {
            dev_err_probe((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((__kforge_ptr_err(((gx_regulator) as *const core::ffi::c_void))) as i32), ((b"Couldn't get the vdd\n\0".as_ptr()) as *const u8));
            return ((__kforge_ptr_err(((gx_regulator) as *const core::ffi::c_void))) as i32);
        }
        (*(pwr)).gx_regulator = gx_regulator;
    }
    return (0 as i32);
}

// source line 1533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_probe_gdscs(mut device: *mut kgsl_device, mut pdev: *mut platform_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = kgsl_pwrctrl_probe_cx_gdsc(device, pdev);
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_pwrctrl_probe_gx_gdsc(device, pdev);
    if (!((ret) != 0)) {
        return ret;
    }
    if ((!((*(pwr)).gmu_cx_pd).is_null()) && ((((*(pwr)).gmu_cx_pd) != ((*(pwr)).cx_pd)))) {
        dev_pm_domain_detach((*(pwr)).gmu_cx_pd, ((0 as i32)) != 0);
    }
    if !((*(pwr)).cx_pd).is_null() {
        dev_pm_domain_detach((*(pwr)).cx_pd, ((0 as i32)) != 0);
    }
    (*(pwr)).gmu_cx_pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    (*(pwr)).cx_pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    return ret;
}

// source line 1559
unsafe extern "C" fn kgsl_cx_gdsc_event(mut nb: *mut notifier_block, mut event: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((232 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pwrctrl) };
    let mut device: *mut kgsl_device = { {
}
(((((((pwr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1680 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut val: u32 = (0 as u32);
    if (!((*(pwr)).cx_gdsc_wait)) {
        return (0 as i32);
    }
    if ((!((*(pwr)).cx_pd).is_null()) && (((event) != ((((1 as i32)) as u64))))) {
        return (0 as i32);
    }
    if ((!((*(pwr)).cx_regulator).is_null()) && ((!((((event) & ((((128 as i32)) as u64)))) != 0)))) {
        return (0 as i32);
    }
    if ((*(pwr)).cx_cfg_gdsc_offset) != 0 {
        if ({ let mut __ret: i32 = 0 as i32;
let mut __tmp: i32 = 0 as i32;
let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*(pwr)).cx_cfg_gdsc_offset);
if ((((!(region).is_null()) && (!((*(region)).ops).is_null()))) && (((*((*(region)).ops)).preaccess).is_some())) {
    (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
}
__tmp = { let mut __timeout_us: u64 = (((100000 as i32)) as u64);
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
    '__kf_loop_201: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        __ret = kgsl_regmap_poll_read(region, (*(pwr)).cx_cfg_gdsc_offset, (((&raw mut (val))) as *mut u32));
        if (((__ret) != 0) || ((((((val) as u64)) & ((32768 as u64)))) != 0)) {
            ___ret = (0 as i32);
            break '__kf_loop_201;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_201;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
{ let __kf_elvis = __ret; if (__kf_elvis) != 0 { __kf_elvis } else { __tmp } } }) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU CX wait timeout.\n\0".as_ptr()) as *const u8));
 };
        }
    }
    (*(pwr)).cx_gdsc_wait = ((0 as i32)) != 0;
    complete_all((((&raw mut (*(pwr)).cx_gdsc_gate)) as *mut completion));
    return (0 as i32);
}

// source line 1587
unsafe extern "C" fn kgsl_register_gdsc_notifier(mut device: *mut kgsl_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if (((!(!((*(pwr)).cx_regulator).is_null()))) && ((!(!((*(pwr)).cx_pd).is_null())))) {
        return (0 as i32);
    }
    ((*(pwr)).cx_gdsc_nb).notifier_call = Some(kgsl_cx_gdsc_event);
    if !((*(pwr)).cx_regulator).is_null() {
        return devm_regulator_register_notifier((*(pwr)).cx_regulator, (((&raw mut (*(pwr)).cx_gdsc_nb)) as *mut notifier_block));
    }
    return dev_pm_genpd_add_notifier((*(pwr)).cx_pd, (((&raw mut (*(pwr)).cx_gdsc_nb)) as *mut notifier_block));
}

// source line 1601
unsafe extern "C" fn kgsl_pwrctrl_pwrrail(mut device: *mut kgsl_device, mut state: bool) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut status: i32 = (0 as i32);
    if gmu_core_gpmu_isenabled(device) {
        return (0 as i32);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as *const u64))) as i32) })) != 0) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(pwr)).ctrl_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    if (!(state)) {
        if test_and_clear_bit((0 as i64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *mut u64)) {
            kgsl_mmu_send_tlb_hint((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), ((1 as i32)) != 0);
            trace_kgsl_rail(device, state);
            kgsl_regulator_set_voltage((*(device)).dev, (*(pwr)).gx_regulator_parent, (*(pwr)).gx_regulator_parent_min_corner);
            kgsl_pwrctrl_disable_gx_gdsc(device);
            kgsl_regulator_set_voltage((*(device)).dev, (*(pwr)).gx_regulator_parent, (0 as u32));
            kgsl_pwrctrl_disable_cx_gdsc(device);
        }
    } else {
        status = enable_gdscs(device);
        kgsl_mmu_send_tlb_hint((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu), ((0 as i32)) != 0);
    }
    return status;
}

// source line 1641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_irq(mut device: *mut kgsl_device, mut state: bool) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if (!(((((*(device)).freq_limiter_intr_num) != 0) || (((*(pwr)).interrupt_num) != 0)))) {
        return;
    }
    if state {
        if (!(test_and_set_bit((((3 as i32)) as i64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *mut u64)))) {
            trace_kgsl_irq(device, state);
            if (((*(pwr)).interrupt_num) > ((0 as i32))) {
                enable_irq((((*(pwr)).interrupt_num) as u32));
            }
            if (((*(device)).freq_limiter_intr_num) > ((0 as i32))) {
                enable_irq((((*(device)).freq_limiter_intr_num) as u32));
            }
        }
    } else {
        if test_and_clear_bit((((3 as i32)) as i64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *mut u64)) {
            trace_kgsl_irq(device, state);
            if (((*(device)).freq_limiter_intr_num) > ((0 as i32))) {
                disable_irq((((*(device)).freq_limiter_intr_num) as u32));
            }
            if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) && ((((*(pwr)).interrupt_num) > ((0 as i32))))) {
                disable_irq_nosync((((*(pwr)).interrupt_num) as u32));
            } else {
                if (((*(pwr)).interrupt_num) > ((0 as i32))) {
                    disable_irq((((*(pwr)).interrupt_num) as u32));
                }
            }
        }
    }
}

// source line 1671
unsafe extern "C" fn _get_clocks(mut device: *mut kgsl_device) -> i32 {
    let mut dev: *mut device = (((&raw mut (*((*(device)).pdev)).dev)) as *mut device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    (*(pwr)).isense_clk_indx = (0 as i32);
    {
        { { let __v: *mut property = of_find_property((((*(dev)).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32)); prop = __v; __v }; { let __v: *const u8 = of_prop_next_string(((prop) as *const property), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)); name = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *const u8 = of_prop_next_string(((prop) as *const property), name); name = __v; __v }; }
            if !(!(name).is_null()) { break '__kf_loop_1; }
            let mut i: i32 = 0 as i32;
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((20 as i32)))) { break '__kf_loop_2; }
                    if ((!((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null()) || ((strcmp((*((((&raw mut (clocks))) as *const *const u8)).wrapping_offset((i) as isize)), name)) != 0)) {
                        continue '__kf_loop_2;
                    }
                    if (((!((strcmp(name, ((b"apb_pclk\0".as_ptr()) as *const u8))) != 0))) && (true)) {
                        continue '__kf_loop_2;
                    }
                    (*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset((i) as isize)) = devm_clk_get(dev, name);
                    if __kforge_is_err((((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                        let mut ret: i32 = ((__kforge_ptr_err((((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32);
                        { {
}
_dev_err(((dev) as *const device), ((b"Couldn't get clock: %s (%d)\n\0".as_ptr()) as *const u8), name, ret);
 };
                        (*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                        return ret;
                    }
                    if (!((strcmp(name, ((b"isense_clk\0".as_ptr()) as *const u8))) != 0)) {
                        (*(pwr)).isense_clk_indx = i;
                    }
                    break '__kf_loop_2;
                }
            }
        }
    }
    if ((((*(pwr)).isense_clk_indx) != 0) && ((of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,isense-clk-on-level\0".as_ptr()) as *const u8), (((((&raw mut (*(pwr)).isense_clk_on_level)) as *mut i32)) as *mut u32))) != 0)) {
        { {
}
_dev_err(((dev) as *const device), ((b"Couldn't get isense clock on level\n\0".as_ptr()) as *const u8));
 };
        return ((6 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1714
unsafe extern "C" fn _isense_clk_set_rate(mut pwr: *mut kgsl_pwrctrl, mut level: i32) -> i32 {
    let mut rate: i32 = 0 as i32;
    if (!(((*(pwr)).isense_clk_indx) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    rate = ((clk_round_rate((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((*(pwr)).isense_clk_indx) as isize)), (((if ((level) > ((*(pwr)).isense_clk_on_level)) { (19200000 as i32) } else { (200000000 as i32) })) as u64))) as i32);
    return kgsl_pwrctrl_clk_set_rate((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((*(pwr)).isense_clk_indx) as isize)), ((rate) as u32), (*((((&raw mut (clocks))) as *const *const u8)).wrapping_offset(((*(pwr)).isense_clk_indx) as isize)));
}

// source line 1732
unsafe extern "C" fn _gpu_clk_prepare_enable(mut device: *mut kgsl_device, mut clk: *mut clk, mut name: *const u8) {
    let mut ret: i32 = clk_prepare_enable(clk);
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU Clock %s enable error:%d\n\0".as_ptr()) as *const u8), name, ret);
 };
    }
}

// source line 1745
unsafe extern "C" fn _bimc_clk_prepare_enable(mut device: *mut kgsl_device, mut clk: *mut clk, mut name: *const u8) {
    let mut ret: i32 = clk_prepare_enable(clk);
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU clock %s enable error:%d\n\0".as_ptr()) as *const u8), name, ret);
 };
    }
}

// source line 1755
unsafe extern "C" fn kgsl_pwrctrl_clk_set_rate(mut grp_clk: *mut clk, mut freq: u32, mut name: *const u8) -> i32 {
    let mut ret: i32 = clk_set_rate(grp_clk, ((freq) as u64));
    { let mut __ret_warn_on: i32 = (((!((!((ret) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s set freq %d failed:%d\n\0".as_ptr()) as *const u8), name, freq, ret);
    __kabi_asm_msm_kgsl_kgsl_pwrctrl_16();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return ret;
}

// source line 1773
unsafe extern "C" fn pmqos_max_notifier_call(mut nb: *mut notifier_block, mut val: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2072 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pwrctrl) };
    let mut device: *mut kgsl_device = { {
}
(((((((pwr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1680 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut max_freq: u32 = ((((val).wrapping_mul((((1000 as i32)) as u64)))) as u32);
    let mut level: i32 = 0 as i32;
    if (!(((*(device)).pwrscale).devfreq_enabled)) {
        return (0 as i32);
    }
    {
        level = (((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = level; let __nv = (__old).wrapping_sub(1); level = __nv; __old }; }
            if !(((level) >= ((0 as i32)))) { break '__kf_loop_1; }
            if (({ let mut __x: i32 = ((((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((level) as isize))).gpu_freq).wrapping_sub(max_freq))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) < ((5000000 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((level) < ((0 as i32))) {
        return (0 as i32);
    }
    if ((((level) as u32)) == ((*(pwr)).pmqos_max_pwrlevel)) {
        return (1 as i32);
    }
    (*(pwr)).pmqos_max_pwrlevel = ((level) as u32);
    trace_kgsl_thermal_constraint(((max_freq) as i32));
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kgsl_pwrctrl_pwrlevel_change(device, (*(pwr)).active_pwrlevel);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (1 as i32);
}

// source line 1808
unsafe extern "C" fn kgsl_cooling_get_max_state(mut cooling_dev: *mut thermal_cooling_device, mut state: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = (((*(cooling_dev)).devdata) as *mut kgsl_device);
    (*(state)) = ((((((*(device)).pwrctrl).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as u64);
    return (0 as i32);
}

// source line 1817
unsafe extern "C" fn kgsl_cooling_get_cur_state(mut cooling_dev: *mut thermal_cooling_device, mut state: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = (((*(cooling_dev)).devdata) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    (*(state)) = (({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).thermal_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) }) as u64);
    return (0 as i32);
}

// source line 1827
unsafe extern "C" fn kgsl_cooling_set_cur_state(mut cooling_dev: *mut thermal_cooling_device, mut state: u64) -> i32 {
    let mut device: *mut kgsl_device = (((*(cooling_dev)).devdata) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut freq: u32 = 0 as u32;
    if ((state) > ((((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((state) == ((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(pwr)).thermal_pwrlevel)) as *mut u32)) as *const u32)) as *const u32) }) as u64))) {
        return (0 as i32);
    }
    freq = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((state) as isize))).gpu_freq;
    trace_kgsl_thermal_constraint(((freq) as i32));
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((&raw mut (*(pwr)).thermal_pwrlevel)) as *mut u32)) as *mut u32)) as *mut u32, ((state) as u32));
        }
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kgsl_pwrctrl_pwrlevel_change(device, (*(pwr)).active_pwrlevel);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 1860
unsafe extern "C" fn register_thermal_cooling_device(mut device: *mut kgsl_device, mut np: *mut device_node) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
        name = ((b"kgsl\0".as_ptr()) as *const u8);
        ret = dev_pm_qos_add_request((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (((&raw mut (*(pwr)).pmqos_max_freq)) as *mut dev_pm_qos_request), (((4 as i32)) as u32), (((2147483647 as u32)) as i32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        (*(pwr)).cooling_dev = thermal_of_cooling_device_register(np, (0 as u32), name, ((device) as *mut core::ffi::c_void), (((&raw const (kgsl_cooling_ops))) as *const thermal_cooling_device_ops));
        if __kforge_is_err((((*(pwr)).cooling_dev) as *const core::ffi::c_void)) {
            dev_pm_qos_remove_request((((&raw mut (*(pwr)).pmqos_max_freq)) as *mut dev_pm_qos_request));
            ret = ((__kforge_ptr_err((((*(pwr)).cooling_dev) as *const core::ffi::c_void))) as i32);
            break '__lbl_err;
        }
        return (0 as i32);
    } // label: err
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unable to register thermal cooling device: %d\n\0".as_ptr()) as *const u8), ret);
 };
    return ret;
    0 as i32
}

// source line 1886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_init(mut device: *mut kgsl_device) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut freq: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        pdev = (*(device)).pdev;
        pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
        result = _get_clocks(device);
        if (result) != 0 {
            return result;
        }
        if (((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((0 as i32)) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            (*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((1 as i32)) as isize));
        }
        if (!((of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,gpu-bimc-interface-clk-freq\0".as_ptr()) as *const u8), (((&raw mut (*(pwr)).gpu_bimc_int_clk_freq)) as *mut u32))) != 0)) {
            (*(pwr)).gpu_bimc_int_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"bimc_gpu_clk\0".as_ptr()) as *const u8));
        }
        if (((*(pwr)).num_pwrlevels) == ((0 as u32))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"No power levels are defined\n\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            __init_waitqueue_head((((&raw mut (*(device)).active_cnt_wq)) as *mut wait_queue_head), ((b"&device->active_cnt_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
                freq = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq) as i32);
                if ((freq) > ((0 as i32))) {
                    freq = ((clk_round_rate((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((0 as i32)) as isize)), ((freq) as u64))) as i32);
                }
                if ((((freq) as u32)) >= (((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq)) {
                    ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq = ((freq) as u32);
                }
            }
        }
        clk_set_rate((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((0 as i32)) as isize)), ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as isize))).gpu_freq) as u64));
        freq = ((clk_round_rate((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((6 as i32)) as isize)), (((19200000 as i32)) as u64))) as i32);
        if ((freq) > ((0 as i32))) {
            kgsl_pwrctrl_clk_set_rate((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((6 as i32)) as isize)), ((freq) as u32), (*((((&raw mut (clocks))) as *const *const u8)).wrapping_offset(((6 as i32)) as isize)));
        }
        _isense_clk_set_rate(pwr, (((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as i32));
        if (((((of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"vddcx-supply\0".as_ptr()) as *const u8))) as i32)) != 0) || (((of_property_match_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"power-domain-names\0".as_ptr()) as *const u8), ((b"cx\0".as_ptr()) as *const u8))) >= ((0 as i32))))) {
            kgsl_pwrctrl_probe_cx_gdsc(device, pdev);
        }
        if (((((of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"vdd-supply\0".as_ptr()) as *const u8))) as i32)) != 0) || (((of_property_match_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"power-domain-names\0".as_ptr()) as *const u8), ((b"gx\0".as_ptr()) as *const u8))) >= ((0 as i32))))) {
            kgsl_pwrctrl_probe_gx_gdsc(device, pdev);
        }
        if of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"vdd-parent-supply\0".as_ptr()) as *const u8)) {
            (*(pwr)).gx_regulator_parent = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"vdd-parent\0".as_ptr()) as *const u8));
            if __kforge_is_err((((*(pwr)).gx_regulator_parent) as *const core::ffi::c_void)) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to get vdd-parent regulator:%ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(pwr)).gx_regulator_parent) as *const core::ffi::c_void)));
 };
                return ((19 as i32)).wrapping_neg();
            }
            if (of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"vdd-parent-min-corner\0".as_ptr()) as *const u8), (((&raw mut (*(pwr)).gx_regulator_parent_min_corner)) as *mut u32))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"vdd-parent-min-corner not found\n\0".as_ptr()) as *const u8));
 };
                return ((19 as i32)).wrapping_neg();
            }
        }
        init_completion((((&raw mut (*(pwr)).cx_gdsc_gate)) as *mut completion));
        complete_all((((&raw mut (*(pwr)).cx_gdsc_gate)) as *mut completion));
        result = kgsl_register_gdsc_notifier(device);
        if (result) != 0 {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Failed to register gdsc notifier: %d\n\0".as_ptr()) as *const u8), result);
 };
            break '__lbl_err;
        }
        (*(pwr)).thermal_pwrlevel = (0 as u32);
        result = dev_pm_qos_add_request((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*(pwr)).sysfs_thermal_req)) as *mut dev_pm_qos_request), (((4 as i32)) as u32), (((2147483647 as u32)) as i32));
        if ((result) < ((0 as i32))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"PM QoS sysfs thermal request failed:%d\n\0".as_ptr()) as *const u8), result);
 };
        }
        ((*(pwr)).nb_max).notifier_call = Some(pmqos_max_notifier_call);
        result = dev_pm_qos_add_notifier((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*(pwr)).nb_max)) as *mut notifier_block), (((4 as i32)) as u32));
        if (result) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unable to register notifier call for PMQOS updates: %d\n\0".as_ptr()) as *const u8), result);
 };
        }
        result = register_thermal_cooling_device(device, ((*(pdev)).dev).of_node);
        if (result) != 0 {
            dev_pm_qos_remove_notifier((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*(pwr)).nb_max)) as *mut notifier_block), (((4 as i32)) as u32));
            break '__lbl_err;
        }
        (*(pwr)).power_flags = (0 as u64);
        pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
        return (0 as i32);
    } // label: err
    if (dev_pm_qos_request_active((((&raw mut (*(pwr)).sysfs_thermal_req)) as *mut dev_pm_qos_request))) != 0 {
        dev_pm_qos_remove_request((((&raw mut (*(pwr)).sysfs_thermal_req)) as *mut dev_pm_qos_request));
    }
    return result;
    0 as i32
}

// source line 2008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_close(mut device: *mut kgsl_device) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    (*(pwr)).power_flags = (0 as u64);
    if (!(__kforge_is_err((((*(pwr)).cooling_dev) as *const core::ffi::c_void)))) {
        dev_pm_qos_remove_request((((&raw mut (*(pwr)).pmqos_max_freq)) as *mut dev_pm_qos_request));
        dev_pm_qos_remove_notifier((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (((&raw mut (*(pwr)).nb_max)) as *mut notifier_block), (((4 as i32)) as u32));
        thermal_cooling_device_unregister((*(pwr)).cooling_dev);
    }
    if (dev_pm_qos_request_active((((&raw mut (*(pwr)).sysfs_thermal_req)) as *mut dev_pm_qos_request))) != 0 {
        dev_pm_qos_remove_request((((&raw mut (*(pwr)).sysfs_thermal_req)) as *mut dev_pm_qos_request));
    }
    pm_runtime_disable((((&raw mut (*((*(device)).pdev)).dev)) as *mut device));
    if ((!((*(pwr)).gmu_cx_pd).is_null()) && ((((*(pwr)).gmu_cx_pd) != ((*(pwr)).cx_pd)))) {
        dev_pm_domain_detach((*(pwr)).gmu_cx_pd, ((0 as i32)) != 0);
    }
    if !((*(pwr)).cx_pd).is_null() {
        dev_pm_genpd_remove_notifier((*(pwr)).cx_pd);
        dev_pm_domain_detach((*(pwr)).cx_pd, ((0 as i32)) != 0);
    }
    if !((*(pwr)).gx_pd).is_null() {
        dev_pm_domain_detach((*(pwr)).gx_pd, ((0 as i32)) != 0);
    }
    (*(pwr)).gmu_cx_pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    (*(pwr)).cx_pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    (*(pwr)).gx_pd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
}

// source line 2042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_idle_check(mut work: *mut work_struct) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    let mut requested_state: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1608 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
                ret = (0 as i32);
                mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
                if (((*(device)).requested_state) == ((0 as u32))) {
                    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
                    return;
                }
                requested_state = (*(device)).requested_state;
                if (!((((*(device)).state) == ((((2 as i32)) as u32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                    spin_lock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
                    if ((*(device)).submit_now) != 0 {
                        spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    if ((requested_state) == ((((128 as i32)) as u32))) {
                        (*(device)).skip_inline_submit = ((1 as i32)) != 0;
                    }
                    spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
                    ret = kgsl_pwrctrl_change_state(device, (((*(device)).requested_state) as i32));
                    if ((ret) == (((16 as i32)).wrapping_neg())) {
                        if ((requested_state) == ((((128 as i32)) as u32))) {
                            spin_lock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
                            (*(device)).skip_inline_submit = ((0 as i32)) != 0;
                            spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
                        }
                        kgsl_pwrctrl_request_state(device, requested_state);
                        kgsl_schedule_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct));
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: done
            1 => {
                if (!((ret) != 0)) {
                    kgsl_pwrctrl_request_state(device, (0 as u32));
                }
                if (((*(device)).state) == ((((2 as i32)) as u32))) {
                    kgsl_start_idle_timer(device);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                kgsl_pwrscale_update(device);
                mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 2107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_timer(mut t: *mut timer_list) {
    let mut device: *mut kgsl_device = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1640 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    if (((*(device)).requested_state) != ((((16 as i32)) as u32))) {
        kgsl_pwrctrl_request_state(device, (((128 as i32)) as u32));
        kgsl_schedule_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct));
    }
}

// source line 2118
unsafe extern "C" fn kgsl_pwrctrl_isenabled(mut device: *mut kgsl_device) -> bool {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    return (((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *const u64))) as i32) })) != ((0 as i32)))) && ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(pwr)).power_flags)) as *mut u64)) as *const u64))) as i32) })) != ((0 as i32)))));
}

// source line 2136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pre_hwaccess(mut device: *mut kgsl_device) {
    { let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_pwrctrl_17();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (!(gmu_core_gpmu_isenabled(device))) {
        { let mut __ret_warn_on: i32 = (((!((!((!(kgsl_pwrctrl_isenabled(device)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_pwrctrl_18();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
}

// source line 2149
unsafe extern "C" fn kgsl_pwrctrl_enable(mut device: *mut kgsl_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut level: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    level = (((*(pwr)).default_pwrlevel) as i32);
    kgsl_pwrctrl_pwrlevel_change(device, ((level) as u32));
    status = kgsl_pwrctrl_pwrrail(device, ((1 as i32)) != 0);
    if (status) != 0 {
        return status;
    }
    kgsl_pwrctrl_clk(device, ((1 as i32)) != 0, (2 as i32));
    kgsl_pwrctrl_axi(device, ((1 as i32)) != 0);
    return (((*((*(device)).ftbl)).regulator_enable).unwrap_unchecked())(device);
}

// source line 2168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_clear_l3_vote(mut device: *mut kgsl_device) {
    let mut status: i32 = 0 as i32;
    let mut freq: dcvs_freq = { let mut __init: dcvs_freq = core::mem::zeroed();
__init.ib = (0 as u32);
__init };
    if (!(((*(device)).num_l3_pwrlevels) != 0)) {
        return;
    }
    (freq).hw_type = (((2 as i32)) as u32);
    status = qcom_dcvs_update_votes(((b"kgsl-l3\0".as_ptr()) as *const u8), (((&raw mut (freq))) as *mut dcvs_freq), (((1 as i32)) as u32), (0 as u32));
    if (!((status) != 0)) {
        (*(device)).cur_l3_pwrlevel = (0 as u32);
    } else {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Could not clear l3_vote: %d\n\0".as_ptr()) as *const u8), status);
 };
    }
}

// source line 2187
unsafe extern "C" fn kgsl_pwrctrl_disable(mut device: *mut kgsl_device) {
    kgsl_pwrctrl_clear_l3_vote(device);
    (((*((*(device)).ftbl)).regulator_disable).unwrap_unchecked())(device);
    kgsl_pwrctrl_axi(device, ((0 as i32)) != 0);
    kgsl_pwrctrl_clk(device, ((0 as i32)) != 0, (128 as i32));
    kgsl_pwrctrl_pwrrail(device, ((0 as i32)) != 0);
}

// source line 2202
unsafe extern "C" fn _init(mut device: *mut kgsl_device) -> i32 {
    let mut status: i32 = (0 as i32);
    let __kf_sw_s_1: usize = match (((*(device)).state) as i128) {
        2 => 0,
        32 => 1,
        128 => 2,
        0 => 3,
        _ => 4,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            kgsl_pwrctrl_irq(device, ((0 as i32)) != 0);
            timer_delete_sync((((&raw mut (*(device)).idle_timer)) as *mut timer_list));
            (((*((*(device)).ftbl)).stop).unwrap_unchecked())(device);
        }
        if __kf_sw_s_1 <= 1 {
            kgsl_pwrctrl_disable(device);
        }
        if __kf_sw_s_1 <= 3 {
            kgsl_pwrctrl_set_state(device, (((1 as i32)) as u32));
        }
    }
    return status;
}

// source line 2230
unsafe extern "C" fn _wake(mut device: *mut kgsl_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut status: i32 = (0 as i32);
    let __kf_sw_s_1: usize = match (((*(device)).state) as i128) {
        16 => 0,
        128 => 1,
        32 => 2,
        _ => 3,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            complete_all((((&raw mut (*(device)).hwaccess_gate)) as *mut completion));
            (((*((*(device)).ftbl)).resume).unwrap_unchecked())(device);
        }
        if __kf_sw_s_1 <= 1 {
            status = (((*((*(device)).ftbl)).start).unwrap_unchecked())(device, ((((*(device)).pwrctrl).superfast) as i32));
            ((*(device)).pwrctrl).superfast = ((0 as i32)) != 0;
            if (status) != 0 {
                kgsl_pwrctrl_request_state(device, (0 as u32));
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"start failed %d\n\0".as_ptr()) as *const u8), status);
 };
                break '__kf_sw_1;
            }
            kgsl_pwrctrl_axi(device, ((1 as i32)) != 0);
            kgsl_pwrscale_wake(device);
            kgsl_pwrctrl_irq(device, ((1 as i32)) != 0);
            {
                trace_gpu_frequency({ let __a: u32 = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).active_pwrlevel) as isize))).gpu_freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (0 as u32));
                trace_kgsl_gpu_frequency({ let __a: u32 = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).active_pwrlevel) as isize))).gpu_freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (0 as u32));
            }
            kgsl_bus_update(device, (((1 as i32)) as u32));
            kgsl_pwrctrl_clk(device, ((1 as i32)) != 0, (2 as i32));
            (((*((*(device)).ftbl)).deassert_gbif_halt).unwrap_unchecked())(device);
            (*(pwr)).last_stat_updated = ktime_get();
            kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
            (*(pwr)).previous_pwrlevel = (*(pwr)).active_pwrlevel;
            kgsl_start_idle_timer(device);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
            kgsl_pwrctrl_irq(device, ((1 as i32)) != 0);
            kgsl_start_idle_timer(device);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"unhandled state %s\n\0".as_ptr()) as *const u8), kgsl_pwrstate_to_str((*(device)).state));
 };
            kgsl_pwrctrl_request_state(device, (0 as u32));
            status = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        }
    }
    return status;
}

// source line 2301
unsafe extern "C" fn _aware(mut device: *mut kgsl_device) -> i32 {
    let mut status: i32 = (0 as i32);
    match (((*(device)).state) as i128) {
        1 => '__kf_sw_1: {
            status = kgsl_pwrctrl_enable(device);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            kgsl_pwrctrl_irq(device, ((0 as i32)) != 0);
            timer_delete_sync((((&raw mut (*(device)).idle_timer)) as *mut timer_list));
            break '__kf_sw_1;
        },
        128 => '__kf_sw_1: {
            status = kgsl_pwrctrl_enable(device);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((22 as i32)).wrapping_neg();
        },
    }
    if (!((status) != 0)) {
        kgsl_pwrctrl_set_state(device, (((32 as i32)) as u32));
    }
    return status;
}

// source line 2327
unsafe extern "C" fn _slumber(mut device: *mut kgsl_device) -> i32 {
    let mut status: i32 = (0 as i32);
    match (((*(device)).state) as i128) {
        2 => '__kf_sw_1: {
            if (!((((*((*(device)).ftbl)).is_hw_collapsible).unwrap_unchecked())(device))) {
                kgsl_pwrctrl_request_state(device, (0 as u32));
                return ((16 as i32)).wrapping_neg();
            }
            timer_delete_sync((((&raw mut (*(device)).idle_timer)) as *mut timer_list));
            kgsl_pwrctrl_irq(device, ((0 as i32)) != 0);
            status = kgsl_pwrctrl_enable(device);
            (((*((*(device)).ftbl)).suspend_context).unwrap_unchecked())(device);
            (((*((*(device)).ftbl)).stop).unwrap_unchecked())(device);
            kgsl_pwrctrl_disable(device);
            kgsl_pwrscale_sleep(device);
            {
                trace_gpu_frequency((0 as u32), (0 as u32));
                trace_kgsl_gpu_frequency((0 as u32), (0 as u32));
            }
            kgsl_pwrctrl_set_state(device, (((128 as i32)) as u32));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            complete_all((((&raw mut (*(device)).hwaccess_gate)) as *mut completion));
            (((*((*(device)).ftbl)).resume).unwrap_unchecked())(device);
            kgsl_pwrctrl_set_state(device, (((128 as i32)) as u32));
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            kgsl_pwrctrl_disable(device);
            {
                trace_gpu_frequency((0 as u32), (0 as u32));
                trace_kgsl_gpu_frequency((0 as u32), (0 as u32));
            }
            kgsl_pwrctrl_set_state(device, (((128 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            kgsl_pwrctrl_request_state(device, (0 as u32));
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 2372
unsafe extern "C" fn _suspend(mut device: *mut kgsl_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        ret = (0 as i32);
        if (((((((*(device)).state) == ((0 as u32)))) || ((((*(device)).state) == ((((1 as i32)) as u32)))))) || ((((*(device)).state) == ((((16 as i32)) as u32))))) {
            return ret;
        }
        ret = (((*((*(device)).ftbl)).drain_and_idle).unwrap_unchecked())(device);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = _slumber(device);
        if (ret) != 0 {
            break '__lbl_err;
        }
        kgsl_pwrctrl_set_state(device, (((16 as i32)) as u32));
        return ret;
    } // label: err
    (((*((*(device)).ftbl)).resume).unwrap_unchecked())(device);
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"device failed to SUSPEND %d\n\0".as_ptr()) as *const u8), ret);
 };
    return ret;
    0 as i32
}

// source line 2415
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_change_state(mut device: *mut kgsl_device, mut state: i32) -> i32 {
    let mut status: i32 = (0 as i32);
    if (((*(device)).state) == (((state) as u32))) {
        return status;
    }
    kgsl_pwrctrl_request_state(device, ((state) as u32));
    match ((state) as i128) {
        1 => '__kf_sw_1: {
            status = _init(device);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            status = _aware(device);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            status = _wake(device);
            break '__kf_sw_1;
        },
        128 => '__kf_sw_1: {
            status = _slumber(device);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            status = _suspend(device);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"bad state request 0x%x\n\0".as_ptr()) as *const u8), state);
 };
            kgsl_pwrctrl_request_state(device, (0 as u32));
            status = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 2450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_set_state(mut device: *mut kgsl_device, mut state: u32) {
    trace_kgsl_pwr_set_state(device, state);
    (*(device)).state = state;
    (*(device)).requested_state = (0 as u32);
    if ((state) == ((((128 as i32)) as u32))) {
        ((*(device)).pwrctrl).wake_on_touch = ((0 as i32)) != 0;
    }
    spin_lock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
    if ((state) == ((((2 as i32)) as u32))) {
        (*(device)).skip_inline_submit = ((0 as i32)) != 0;
    } else {
        (*(device)).skip_inline_submit = ((1 as i32)) != 0;
    }
    spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
}

// source line 2468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_request_state(mut device: *mut kgsl_device, mut state: u32) {
    if ((((state) != ((0 as u32)))) && (((state) != ((*(device)).requested_state)))) {
        trace_kgsl_pwr_request_state(device, state);
    }
    (*(device)).requested_state = state;
}

// source line 2476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrstate_to_str(mut state: u32) -> *const u8 {
    match ((state) as i128) {
        0 => '__kf_sw_1: {
            return ((b"NONE\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"INIT\0".as_ptr()) as *const u8);
        },
        32 => '__kf_sw_1: {
            return ((b"AWARE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"ACTIVE\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"SUSPEND\0".as_ptr()) as *const u8);
        },
        128 => '__kf_sw_1: {
            return ((b"SLUMBER\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((b"UNKNOWN\0".as_ptr()) as *const u8);
}

// source line 2497
unsafe extern "C" fn _check_active_count(mut device: *mut kgsl_device, mut count: i32) -> i32 {
    return (if ((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) > (count)) { (0 as i32) } else { (1 as i32) });
}

// source line 2503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_active_count_wait(mut device: *mut kgsl_device, mut count: i32, mut wait_jiffies: u64) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    let mut ret: i64 = 0 as i64;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                result = (0 as i32);
                if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_pwrctrl_19();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                    return ((22 as i32)).wrapping_neg();
                }
                '__kf_loop_1: while ((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) > (count)) {
                    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
                    ret = { let mut __ret: i64 = ((wait_jiffies) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (_check_active_count(device, count)) != 0;
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((wait_jiffies) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (*(device)).active_cnt_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = (_check_active_count(device, count)) != 0;
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (_check_active_count(device, count)) != 0;
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (*(device)).active_cnt_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret };
                    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
                    result = (if ((ret) == ((0 as i64))) { ((110 as i32)).wrapping_neg() } else { (0 as i32) });
                    if (!((result) != 0)) {
                        wait_jiffies = ((ret) as u64);
                    } else {
                        break '__kf_loop_1;
                    }
                }
                return result;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2532
unsafe extern "C" fn kgsl_pwrctrl_set_default_gpu_pwrlevel(mut device: *mut kgsl_device) -> i32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut new_level: u32 = (*(pwr)).default_pwrlevel;
    let mut old_level: u32 = (*(pwr)).active_pwrlevel;
    new_level = kgsl_pwrctrl_adjust_pwrlevel(device, new_level);
    (*(pwr)).active_pwrlevel = new_level;
    (*(pwr)).previous_pwrlevel = old_level;
    return (((*((*(device)).ftbl)).gpu_clock_set).unwrap_unchecked())(device, (*(pwr)).active_pwrlevel);
}

// source line 2551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_setup_default_votes(mut device: *mut kgsl_device) -> i32 {
    let mut ret: i32 = kgsl_pwrctrl_set_default_gpu_pwrlevel(device);
    if (ret) != 0 {
        return ret;
    }
    return kgsl_pwrctrl_axi(device, ((1 as i32)) != 0);
}

// source line 2564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrctrl_get_acv_perfmode_lvl(mut device: *mut kgsl_device, mut ddr_freq: u32) -> u32 {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut i: i32 = 0 as i32;
    if (!((ddr_freq) != 0)) {
        return (((((*(pwr)).ddr_table_count).wrapping_sub((1 as i32)))) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(pwr)).ddr_table_count))) { break '__kf_loop_1; }
            if (((*((*(pwr)).ddr_table).wrapping_offset((i) as isize))) >= (ddr_freq)) {
                return ((i) as u32);
            }
        }
    }
    return (((((*(pwr)).ddr_table_count).wrapping_sub((1 as i32)))) as u32);
}

// source line 2581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_gpu_num_freqs() -> i32 {
    let mut device: *mut kgsl_device = kgsl_get_device((0 as i32));
    if (!(!(device).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    return ((((*(device)).pwrctrl).num_pwrlevels) as i32);
}

// source line 2592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_gpu_stat(mut stats: *mut kgsl_gpu_freq_stat, mut numfreq: u32) -> i32 {
    let mut device: *mut kgsl_device = kgsl_get_device((0 as i32));
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut i: i32 = 0 as i32;
    if (!(!(device).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if (((!(!(stats).is_null()))) || (((numfreq) < ((*(pwr)).num_pwrlevels)))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kgsl_pwrscale_update_stats(device);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
            ((*(stats).wrapping_offset((i) as isize))).freq = ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq;
            ((*(stats).wrapping_offset((i) as isize))).active_time = (*((((&raw mut (*(pwr)).clock_times)) as *mut u64)).wrapping_offset((i) as isize));
            ((*(stats).wrapping_offset((i) as isize))).idle_time = (((*((((&raw mut (*(pwr)).time_in_pwrlevel)) as *mut u64)).wrapping_offset((i) as isize))).wrapping_sub((*((((&raw mut (*(pwr)).clock_times)) as *mut u64)).wrapping_offset((i) as isize))));
        }
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

