// ===========================================================================
// LAYER 1: Module Core Logic — adreno_gen7
// Source: qcom/opensource/graphics-kernel/adreno_gen7.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t41_trace_adreno_gpu_fault"]
    fn trace_adreno_gpu_fault(ctx: u32, ts: u32, status: u32, rptr: u32, wptr: u32, ib1base: u64, ib1size: u32, ib2base: u64, ib2size: u32, rb_id: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t41_trace_adreno_ifpc_count"]
    fn trace_adreno_ifpc_count(ifpc_count: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t41_trace_kgsl_bcl_clock_throttling"]
    fn trace_kgsl_bcl_clock_throttling(crc_25pct: i32, crc_58pct: i32, crc_75pct: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t41_trace_kgsl_gen7_irq_status"]
    fn trace_kgsl_gen7_irq_status(adreno_dev: *mut adreno_device, status: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static gen7_pwrup_reglist: [u32; 15] = unsafe { { let mut __init: [u32; 15] = core::mem::zeroed();
__init[0] = (((3593 as i32)) as u32);
__init[1] = (((3594 as i32)) as u32);
__init[2] = (((3591 as i32)) as u32);
__init[3] = (((3592 as i32)) as u32);
__init[4] = (((3595 as i32)) as u32);
__init[5] = (((3596 as i32)) as u32);
__init[6] = (((3597 as i32)) as u32);
__init[7] = (((3598 as i32)) as u32);
__init[8] = (((3607 as i32)) as u32);
__init[9] = (((3585 as i32)) as u32);
__init[10] = (((36360 as i32)) as u32);
__init[11] = (((36432 as i32)) as u32);
__init[12] = (((3642 as i32)) as u32);
__init[13] = (((3609 as i32)) as u32);
__init[14] = (((46594 as i32)) as u32);
__init } };
    pub static gen7_0_0_pwrup_reglist: [u32; 15] = unsafe { { let mut __init: [u32; 15] = core::mem::zeroed();
__init[0] = (((3593 as i32)) as u32);
__init[1] = (((3594 as i32)) as u32);
__init[2] = (((3591 as i32)) as u32);
__init[3] = (((3592 as i32)) as u32);
__init[4] = (((3595 as i32)) as u32);
__init[5] = (((3596 as i32)) as u32);
__init[6] = (((3597 as i32)) as u32);
__init[7] = (((3598 as i32)) as u32);
__init[8] = (((3607 as i32)) as u32);
__init[9] = (((3585 as i32)) as u32);
__init[10] = (((36360 as i32)) as u32);
__init[11] = (((44546 as i32)) as u32);
__init[12] = (((36432 as i32)) as u32);
__init[13] = (((3642 as i32)) as u32);
__init[14] = (((3609 as i32)) as u32);
__init } };
    pub static gen7_ifpc_pwrup_reglist: [u32; 53] = unsafe { { let mut __init: [u32; 53] = core::mem::zeroed();
__init[0] = (((46596 as i32)) as u32);
__init[1] = (((44546 as i32)) as u32);
__init[2] = (((2115 as i32)) as u32);
__init[3] = (((2127 as i32)) as u32);
__init[4] = (((2825 as i32)) as u32);
__init[5] = (((2128 as i32)) as u32);
__init[6] = (((2129 as i32)) as u32);
__init[7] = (((2130 as i32)) as u32);
__init[8] = (((2131 as i32)) as u32);
__init[9] = (((2132 as i32)) as u32);
__init[10] = (((2133 as i32)) as u32);
__init[11] = (((2134 as i32)) as u32);
__init[12] = (((2135 as i32)) as u32);
__init[13] = (((2136 as i32)) as u32);
__init[14] = (((2137 as i32)) as u32);
__init[15] = (((2138 as i32)) as u32);
__init[16] = (((2139 as i32)) as u32);
__init[17] = (((2140 as i32)) as u32);
__init[18] = (((2141 as i32)) as u32);
__init[19] = (((2142 as i32)) as u32);
__init[20] = (((2143 as i32)) as u32);
__init[21] = (((2144 as i32)) as u32);
__init[22] = (((2145 as i32)) as u32);
__init[23] = (((2146 as i32)) as u32);
__init[24] = (((2147 as i32)) as u32);
__init[25] = (((2148 as i32)) as u32);
__init[26] = (((2149 as i32)) as u32);
__init[27] = (((2150 as i32)) as u32);
__init[28] = (((2151 as i32)) as u32);
__init[29] = (((2152 as i32)) as u32);
__init[30] = (((2153 as i32)) as u32);
__init[31] = (((2154 as i32)) as u32);
__init[32] = (((2155 as i32)) as u32);
__init[33] = (((2156 as i32)) as u32);
__init[34] = (((2157 as i32)) as u32);
__init[35] = (((2158 as i32)) as u32);
__init[36] = (((2159 as i32)) as u32);
__init[37] = (((2160 as i32)) as u32);
__init[38] = (((2161 as i32)) as u32);
__init[39] = (((2162 as i32)) as u32);
__init[40] = (((2163 as i32)) as u32);
__init[41] = (((2164 as i32)) as u32);
__init[42] = (((2165 as i32)) as u32);
__init[43] = (((2166 as i32)) as u32);
__init[44] = (((2167 as i32)) as u32);
__init[45] = (((2168 as i32)) as u32);
__init[46] = (((2169 as i32)) as u32);
__init[47] = (((2170 as i32)) as u32);
__init[48] = (((2171 as i32)) as u32);
__init[49] = (((2172 as i32)) as u32);
__init[50] = (((2173 as i32)) as u32);
__init[51] = (((2174 as i32)) as u32);
__init[52] = (((2175 as i32)) as u32);
__init } };
    pub static gen7_0_0_ifpc_pwrup_reglist: [u32; 52] = unsafe { { let mut __init: [u32; 52] = core::mem::zeroed();
__init[0] = (((46596 as i32)) as u32);
__init[1] = (((2115 as i32)) as u32);
__init[2] = (((2127 as i32)) as u32);
__init[3] = (((2825 as i32)) as u32);
__init[4] = (((2128 as i32)) as u32);
__init[5] = (((2129 as i32)) as u32);
__init[6] = (((2130 as i32)) as u32);
__init[7] = (((2131 as i32)) as u32);
__init[8] = (((2132 as i32)) as u32);
__init[9] = (((2133 as i32)) as u32);
__init[10] = (((2134 as i32)) as u32);
__init[11] = (((2135 as i32)) as u32);
__init[12] = (((2136 as i32)) as u32);
__init[13] = (((2137 as i32)) as u32);
__init[14] = (((2138 as i32)) as u32);
__init[15] = (((2139 as i32)) as u32);
__init[16] = (((2140 as i32)) as u32);
__init[17] = (((2141 as i32)) as u32);
__init[18] = (((2142 as i32)) as u32);
__init[19] = (((2143 as i32)) as u32);
__init[20] = (((2144 as i32)) as u32);
__init[21] = (((2145 as i32)) as u32);
__init[22] = (((2146 as i32)) as u32);
__init[23] = (((2147 as i32)) as u32);
__init[24] = (((2148 as i32)) as u32);
__init[25] = (((2149 as i32)) as u32);
__init[26] = (((2150 as i32)) as u32);
__init[27] = (((2151 as i32)) as u32);
__init[28] = (((2152 as i32)) as u32);
__init[29] = (((2153 as i32)) as u32);
__init[30] = (((2154 as i32)) as u32);
__init[31] = (((2155 as i32)) as u32);
__init[32] = (((2156 as i32)) as u32);
__init[33] = (((2157 as i32)) as u32);
__init[34] = (((2158 as i32)) as u32);
__init[35] = (((2159 as i32)) as u32);
__init[36] = (((2160 as i32)) as u32);
__init[37] = (((2161 as i32)) as u32);
__init[38] = (((2162 as i32)) as u32);
__init[39] = (((2163 as i32)) as u32);
__init[40] = (((2164 as i32)) as u32);
__init[41] = (((2165 as i32)) as u32);
__init[42] = (((2166 as i32)) as u32);
__init[43] = (((2167 as i32)) as u32);
__init[44] = (((2168 as i32)) as u32);
__init[45] = (((2169 as i32)) as u32);
__init[46] = (((2170 as i32)) as u32);
__init[47] = (((2171 as i32)) as u32);
__init[48] = (((2172 as i32)) as u32);
__init[49] = (((2173 as i32)) as u32);
__init[50] = (((2174 as i32)) as u32);
__init[51] = (((2175 as i32)) as u32);
__init } };
    pub static gen7_9_x_ifpc_pwrup_reglist: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((46601 as i32)) as u32);
__init[1] = (((46602 as i32)) as u32);
__init[2] = (((46603 as i32)) as u32);
__init[3] = (((46604 as i32)) as u32);
__init } };
    pub static gen7_2_0_ifpc_pwrup_reglist: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((44553 as i32)) as u32);
__init[1] = (((44932 as i32)) as u32);
__init } };
    pub static gen7_pwrup_extlist_cb: [gen7_pwrup_extlist; 2] = unsafe { { let mut __init: [gen7_pwrup_extlist; 2] = core::mem::zeroed();
__init[0].offset = (((34306 as i32)) as u32);
__init[0].pipelines = (((6 as u64)) as u32);
__init[1].offset = (((36392 as i32)) as u32);
__init[1].pipelines = (((2 as u64)) as u32);
__init } };
    pub static gen7_pwrup_reglist_no_cb: [u32; 17] = unsafe { { let mut __init: [u32; 17] = core::mem::zeroed();
__init[0] = (((3593 as i32)) as u32);
__init[1] = (((3594 as i32)) as u32);
__init[2] = (((3591 as i32)) as u32);
__init[3] = (((3592 as i32)) as u32);
__init[4] = (((3595 as i32)) as u32);
__init[5] = (((3596 as i32)) as u32);
__init[6] = (((3597 as i32)) as u32);
__init[7] = (((3598 as i32)) as u32);
__init[8] = (((3607 as i32)) as u32);
__init[9] = (((3585 as i32)) as u32);
__init[10] = (((36360 as i32)) as u32);
__init[11] = (((36392 as i32)) as u32);
__init[12] = (((34306 as i32)) as u32);
__init[13] = (((44546 as i32)) as u32);
__init[14] = (((36432 as i32)) as u32);
__init[15] = (((3642 as i32)) as u32);
__init[16] = (((3609 as i32)) as u32);
__init } };
    pub static acd_cal_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(acd_cal_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static mut uche_client: [*const u8; 16] = unsafe { { let mut __init: [*const u8; 16] = core::mem::zeroed();
__init[0] = ((b"BR_VFD\0".as_ptr()) as *const u8);
__init[1] = ((b"BR_SP\0".as_ptr()) as *const u8);
__init[2] = ((b"BR_VSC\0".as_ptr()) as *const u8);
__init[3] = ((b"BR_VPC\0".as_ptr()) as *const u8);
__init[4] = ((b"BR_HLSQ\0".as_ptr()) as *const u8);
__init[5] = ((b"BR_PC\0".as_ptr()) as *const u8);
__init[6] = ((b"BR_LRZ\0".as_ptr()) as *const u8);
__init[7] = ((b"BR_TP\0".as_ptr()) as *const u8);
__init[8] = ((b"BV_VFD\0".as_ptr()) as *const u8);
__init[9] = ((b"BV_SP\0".as_ptr()) as *const u8);
__init[10] = ((b"BV_VSC\0".as_ptr()) as *const u8);
__init[11] = ((b"BV_VPC\0".as_ptr()) as *const u8);
__init[12] = ((b"BV_HLSQ\0".as_ptr()) as *const u8);
__init[13] = ((b"BV_PC\0".as_ptr()) as *const u8);
__init[14] = ((b"BV_LRZ\0".as_ptr()) as *const u8);
__init[15] = ((b"BV_TP\0".as_ptr()) as *const u8);
__init } };
    pub static mut uche_lpac_client: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"-\0".as_ptr()) as *const u8);
__init[1] = ((b"SP_LPAC\0".as_ptr()) as *const u8);
__init[2] = ((b"-\0".as_ptr()) as *const u8);
__init[3] = ((b"-\0".as_ptr()) as *const u8);
__init[4] = ((b"HLSQ_LPAC\0".as_ptr()) as *const u8);
__init[5] = ((b"-\0".as_ptr()) as *const u8);
__init[6] = ((b"-\0".as_ptr()) as *const u8);
__init[7] = ((b"TP_LPAC\0".as_ptr()) as *const u8);
__init } };
    pub static gen7_irq_funcs: [adreno_irq_funcs; 32] = unsafe { { let mut __init: [adreno_irq_funcs; 32] = core::mem::zeroed();
__init[0].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[1].func = Some(gen7_err_callback);
__init[2].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[3].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[4].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[5].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[6].func = Some(gen7_err_callback);
__init[7].func = Some(gen7_gpc_err_int_callback);
__init[8].func = Some(gen7_preemption_callback);
__init[9].func = Some(gen7_cp_hw_err_callback);
__init[10].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[11].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[12].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[13].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[14].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[15].func = Some(adreno_cp_callback);
__init[16].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[17].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[18].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[19].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[20].func = Some(gen7_cp_callback);
__init[21].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[22].func = Some(gen7_err_callback);
__init[23].func = Some(adreno_hang_int_callback);
__init[24].func = Some(gen7_err_callback);
__init[25].func = Some(gen7_err_callback);
__init[26].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[27].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[28].func = Some(gen7_err_callback);
__init[29].func = Some(gen7_swfuse_violation_callback);
__init[30].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[31].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init } };
    pub static mut gen7_register_offsets: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((2048 as i32)) as u32);
__init[1] = (((2049 as i32)) as u32);
__init[2] = (((2816 as i32)) as u32);
__init[3] = (((2817 as i32)) as u32);
__init[4] = (((2054 as i32)) as u32);
__init[5] = (((2055 as i32)) as u32);
__init[6] = (((2056 as i32)) as u32);
__init[8] = (((2344 as i32)) as u32);
__init[9] = (((2345 as i32)) as u32);
__init[10] = (((2346 as i32)) as u32);
__init[11] = (((2347 as i32)) as u32);
__init[12] = (((2348 as i32)) as u32);
__init[13] = (((2349 as i32)) as u32);
__init[14] = (((528 as i32)) as u32);
__init[15] = (((531 as i32)) as u32);
__init[16] = (((56 as i32)) as u32);
__init[17] = (((67 as i32)) as u32);
__init[18] = (((146182 as i32)) as u32);
__init[19] = (((129427 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_gen7_9_0_hwsched_gpudev: gen7_gpudev = unsafe { { let mut __init: gen7_gpudev = core::mem::zeroed();
__init.base.reg_offsets = (((&raw mut (gen7_register_offsets))) as *mut u32);
__init.base.probe = Some(gen7_hwsched_probe);
__init.base.snapshot = Some(gen7_hwsched_snapshot);
__init.base.irq_handler = Some(gen7_hwsched_irq_handler);
__init.base.iommu_fault_block = Some(gen7_iommu_fault_block);
__init.base.context_detach = Some(gen7_hwsched_context_detach);
__init.base.read_alwayson = Some(gen7_9_0_read_alwayson);
__init.base.reset = Some(gen7_hwsched_reset_replay);
__init.base.power_ops = (((&raw const (gen7_hwsched_power_ops))) as *const adreno_power_ops);
__init.base.power_stats = Some(gen7_power_stats);
__init.base.hw_isidle = Some(gen7_hw_isidle);
__init.base.add_to_va_minidump = Some(gen7_hwsched_add_to_minidump);
__init.base.gx_is_on = Some(gen7_gmu_gx_is_on);
__init.base.send_recurring_cmdobj = Some(gen7_hwsched_send_recurring_cmdobj);
__init.base.perfcounter_remove = Some(gen7_perfcounter_remove);
__init.base.set_isdb_breakpoint_registers = Some(gen7_set_isdb_breakpoint_registers);
__init.base.context_destroy = Some(gen7_hwsched_context_destroy);
__init.base.lpac_store = Some(gen7_9_0_lpac_store);
__init.base.get_uche_trap_base = Some(gen7_get_uche_trap_base);
__init.base.lpac_fault_header = Some(gen7_lpac_fault_header);
__init.hfi_probe = Some(gen7_hwsched_hfi_probe);
__init.hfi_remove = Some(gen7_hwsched_hfi_remove);
__init.handle_watchdog = Some(gen7_hwsched_handle_watchdog);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_gen7_hwsched_gpudev: gen7_gpudev = unsafe { { let mut __init: gen7_gpudev = core::mem::zeroed();
__init.base.reg_offsets = (((&raw mut (gen7_register_offsets))) as *mut u32);
__init.base.probe = Some(gen7_hwsched_probe);
__init.base.snapshot = Some(gen7_hwsched_snapshot);
__init.base.irq_handler = Some(gen7_hwsched_irq_handler);
__init.base.iommu_fault_block = Some(gen7_iommu_fault_block);
__init.base.context_detach = Some(gen7_hwsched_context_detach);
__init.base.read_alwayson = Some(gen7_read_alwayson);
__init.base.reset = Some(gen7_hwsched_reset_replay);
__init.base.power_ops = (((&raw const (gen7_hwsched_power_ops))) as *const adreno_power_ops);
__init.base.power_stats = Some(gen7_power_stats);
__init.base.hw_isidle = Some(gen7_hw_isidle);
__init.base.add_to_va_minidump = Some(gen7_hwsched_add_to_minidump);
__init.base.gx_is_on = Some(gen7_gmu_gx_is_on);
__init.base.send_recurring_cmdobj = Some(gen7_hwsched_send_recurring_cmdobj);
__init.base.perfcounter_remove = Some(gen7_perfcounter_remove);
__init.base.set_isdb_breakpoint_registers = Some(gen7_set_isdb_breakpoint_registers);
__init.base.context_destroy = Some(gen7_hwsched_context_destroy);
__init.base.lpac_store = Some(gen7_lpac_store);
__init.base.get_uche_trap_base = Some(gen7_get_uche_trap_base);
__init.base.lpac_fault_header = Some(gen7_lpac_fault_header);
__init.hfi_probe = Some(gen7_hwsched_hfi_probe);
__init.hfi_remove = Some(gen7_hwsched_hfi_remove);
__init.handle_watchdog = Some(gen7_hwsched_handle_watchdog);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_gen7_gmu_gpudev: gen7_gpudev = unsafe { { let mut __init: gen7_gpudev = core::mem::zeroed();
__init.base.reg_offsets = (((&raw mut (gen7_register_offsets))) as *mut u32);
__init.base.probe = Some(gen7_gmu_device_probe);
__init.base.snapshot = Some(gen7_gmu_snapshot);
__init.base.irq_handler = Some(gen7_irq_handler);
__init.base.rb_start = Some(gen7_rb_start);
__init.base.gpu_keepalive = Some(gen7_gpu_keepalive);
__init.base.hw_isidle = Some(gen7_hw_isidle);
__init.base.iommu_fault_block = Some(gen7_iommu_fault_block);
__init.base.reset = Some(gen7_gmu_reset);
__init.base.preemption_schedule = Some(gen7_preemption_schedule);
__init.base.read_alwayson = Some(gen7_read_alwayson);
__init.base.power_ops = (((&raw const (gen7_gmu_power_ops))) as *const adreno_power_ops);
__init.base.remove = Some(gen7_remove);
__init.base.ringbuffer_submitcmd = Some(gen7_ringbuffer_submitcmd);
__init.base.power_stats = Some(gen7_power_stats);
__init.base.add_to_va_minidump = Some(gen7_gmu_add_to_minidump);
__init.base.gx_is_on = Some(gen7_gmu_gx_is_on);
__init.base.perfcounter_remove = Some(gen7_perfcounter_remove);
__init.base.set_isdb_breakpoint_registers = Some(gen7_set_isdb_breakpoint_registers);
__init.base.swfuse_irqctrl = Some(gen7_swfuse_irqctrl);
__init.base.get_uche_trap_base = Some(gen7_get_uche_trap_base);
__init.hfi_probe = Some(gen7_gmu_hfi_probe);
__init.handle_watchdog = Some(gen7_gmu_handle_watchdog);
__init } };
}
use __globals::gen7_pwrup_reglist;
use __globals::gen7_0_0_pwrup_reglist;
use __globals::gen7_ifpc_pwrup_reglist;
use __globals::gen7_0_0_ifpc_pwrup_reglist;
use __globals::gen7_9_x_ifpc_pwrup_reglist;
use __globals::gen7_2_0_ifpc_pwrup_reglist;
use __globals::gen7_pwrup_extlist_cb;
use __globals::gen7_pwrup_reglist_no_cb;
use __globals::acd_cal_fops;
use __globals::uche_client;
use __globals::uche_lpac_client;
use __globals::gen7_irq_funcs;
use __globals::gen7_register_offsets;
pub use __globals::adreno_gen7_9_0_hwsched_gpudev;
pub use __globals::adreno_gen7_hwsched_gpudev;
pub use __globals::adreno_gen7_gmu_gpudev;

// source line 212
unsafe extern "C" fn acd_calibrate_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gmu: *mut gen7_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_gmu_device);
    let mut debug_val: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        device = ((data) as *mut kgsl_device);
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        gmu = to_gen7_gmu(adreno_dev);
        debug_val = ((val) as u32);
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        ret = adreno_active_count_get(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen7_hfi_send_set_value(adreno_dev, (((116 as i32)) as u32), (((78 as i32)) as u32), debug_val);
        if (!((ret) != 0)) {
            (*(gmu)).acd_debug_val = debug_val;
        }
        adreno_active_count_put(adreno_dev);
    } // label: err
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 235
unsafe extern "C" fn acd_calibrate_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    (*(val)) = (((*(gmu)).acd_debug_val) as u64);
    return (0 as i32);
}

// source line 44
unsafe extern "C" fn acd_cal_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(acd_calibrate_get), Some(acd_calibrate_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_cp_init_cmds(mut adreno_dev: *mut adreno_device, mut cmds: *mut u32) {
    let mut i: u32 = (0 as u32);
    let mut mask: u32 = (0 as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((134217728 as u64)) as u32);
    { let __old = mask; let __nv = (__old | ((((1 as u64)) as u32))); mask = __nv; __nv };
    { let __old = mask; let __nv = (__old | ((((2 as u64)) as u32))); mask = __nv; __nv };
    { let __old = mask; let __nv = (__old | ((((8 as u64)) as u32))); mask = __nv; __nv };
    { let __old = mask; let __nv = (__old | ((((64 as u64)) as u32))); mask = __nv; __nv };
    { let __old = mask; let __nv = (__old | ((((256 as u64)) as u32))); mask = __nv; __nv };
    if (!((*(adreno_dev)).dms_enabled)) {
        { let __old = mask; let __nv = (__old | ((((2048 as u64)) as u32))); mask = __nv; __nv };
    }
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = cp_type7_packet((((72 as i32)) as u32), (((7 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = mask;
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((3 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((536870912 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((2 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((*((*(adreno_dev)).pwrup_reglist)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((((*((*(adreno_dev)).pwrup_reglist)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((2147483648 as u64)) as u32);
}

// source line 297
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_fenced_write(mut adreno_dev: *mut adreno_device, mut offset: u32, mut value: u32, mut mask: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ts1: u64 = 0 as u64;
    let mut ts2: u64 = 0 as u64;
    kgsl_regwrite(device, offset, value);
    ts1 = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((200 as i32)) as u32)))) { break '__kf_loop_1; }
            {
                {
                }
                core::arch::asm!("dsb sy", options(nostack));
            }
            gmu_core_regread(device, (((146195 as i32)) as u32), (((&raw mut (status))) as *mut u32));
            if (!((((status) & (mask))) != 0)) {
                break '__kf_loop_1;
            }
            udelay((((10 as i32)) as u64));
            kgsl_regwrite(device, offset, value);
        }
    }
    if ((i) < ((((100 as i32)) as u32))) {
        return (0 as i32);
    }
    if ((i) == ((((200 as i32)) as u32))) {
        ts2 = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Timed out waiting %d usecs to write fenced register 0x%x, timestamps: %llx %llx\n\0".as_ptr()) as *const u8), ((i).wrapping_mul((((10 as i32)) as u32))), offset, ts1, ts2);
 };
        return ((110 as i32)).wrapping_neg();
    }
    { {
}
_dev_info((((*(device)).dev) as *const device), ((b"Waited %d usecs to write fenced register 0x%x\n\0".as_ptr()) as *const u8), ((i).wrapping_mul((((10 as i32)) as u32))), offset);
 };
    return (0 as i32);
}

// source line 348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen7_core: *const adreno_gen7_core = to_gen7_core(adreno_dev);
    let mut freq: u64 = (*(gen7_core)).gmu_hub_clk_freq;
    (*(adreno_dev)).highest_bank_bit = (*(gen7_core)).highest_bank_bit;
    (*(adreno_dev)).gmu_hub_clk_freq = (if (freq) != 0 { freq } else { (((150000000 as i32)) as u64) });
    (*(adreno_dev)).ahb_timeout_val = adreno_get_ahb_timeout_val(adreno_dev, (*(gen7_core)).noc_timeout_us);
    (*(adreno_dev)).bcl_data = (*(gen7_core)).bcl_data;
    (*(adreno_dev)).cooperative_reset = ((((*((*(adreno_dev)).gpucore)).features) & ((512 as u64)))) != 0;
    if ((of_fdt_get_ddrtype()) == ((7 as i32))) {
        (*(adreno_dev)).highest_bank_bit = (((14 as i32)) as u32);
    }
    gen7_crashdump_init(adreno_dev);
    return adreno_allocate_global(device, (((&raw mut (*(adreno_dev)).pwrup_reglist)) as *mut *mut kgsl_memdesc), (4096 as u64), (0 as u32), (0 as u64), (((64 as u64)) as u32), ((b"powerup_register_list\0".as_ptr()) as *const u8));
}

// source line 375
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_cx_timer_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut seed_val: u64 = 0 as u64;
    let mut tmr: u64 = 0 as u64;
    let mut skew: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    if (((!((adreno_is_gen7_9_x(adreno_dev)) != 0))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    {
        {
            (1 as i32);
            flags = arch_local_irq_save();
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            let mut tmr1: u64 = 0 as u64;
            let mut tmr2: u64 = 0 as u64;
            let mut tmr3: u64 = 0 as u64;
            tmr1 = ((arch_timer_read_counter).unwrap_unchecked())();
            tmr2 = ((arch_timer_read_counter).unwrap_unchecked())();
            kgsl_regwrite(device, (((161920 as i32)) as u32), ((((tmr2) & ((((4294967295 as u32)) as u64)))) as u32));
            kgsl_regwrite(device, (((161921 as i32)) as u32), ((((((tmr2) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
            {
                {
                }
                core::arch::asm!("dsb sy", options(nostack));
            }
            tmr3 = ((arch_timer_read_counter).unwrap_unchecked())();
            { let __old = skew; let __nv = __old.wrapping_add(((((tmr3).wrapping_sub(tmr2))).wrapping_sub(((tmr2).wrapping_sub(tmr1))))); skew = __nv; __nv };
        }
    }
    {
        {
            (1 as i32);
            {
            }
            arch_local_irq_restore(flags);
        }
    }
    skew = { let __a: u64 = ((skew).wrapping_add((((8 as i32)) as u64))); let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    {
        {
            (1 as i32);
            flags = arch_local_irq_save();
        }
    }
    tmr = ((arch_timer_read_counter).unwrap_unchecked())();
    seed_val = ((tmr).wrapping_add(skew));
    kgsl_regwrite(device, (((161920 as i32)) as u32), ((((seed_val) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((161921 as i32)) as u32), ((((((seed_val) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    {
        {
            (1 as i32);
            {
            }
            arch_local_irq_restore(flags);
        }
    }
    set_bit((((17 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
}

// source line 432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_get_gpu_feature_info(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut feature_fuse: u32 = (0 as u32);
    if (!((adreno_is_gen7_9_x(adreno_dev)) != 0)) {
        return;
    }
    kgsl_regread(device, (((162816 as i32)) as u32), (((&raw mut (feature_fuse))) as *mut u32));
    (*(adreno_dev)).fastblend_enabled = (((((feature_fuse) as u64)) & ((1 as u64)))) != 0;
    (*(adreno_dev)).raytracing_enabled = (((((feature_fuse) as u64)) & ((4 as u64)))) != 0;
    if ((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0 {
        (*(adreno_dev)).lpac_enabled = (((((feature_fuse) as u64)) & ((2 as u64)))) != 0;
    }
    (*(adreno_dev)).feature_fuse = feature_fuse;
}

// source line 454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_host_aperture_set(mut adreno_dev: *mut adreno_device, mut pipe_id: u32) {
    let mut gen7_dev: *mut gen7_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_device) };
    let mut aperture_val: u32 = (({ {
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
((((((pipe_id) as u64)) << (((12 as i32)) as u32))) & ((12288 as u64))) } }) as u32);
    if (((*(gen7_dev)).aperture) == (aperture_val)) {
        return;
    }
    kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((2560 as i32)) as u32), aperture_val);
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    (*(gen7_dev)).aperture = aperture_val;
}

// source line 471
#[inline(always)]
unsafe extern "C" fn gen7_regwrite_aperture(mut device: *mut kgsl_device, mut offsetwords: u32, mut value: u32, mut pipe: u32) {
    gen7_host_aperture_set({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, pipe);
    kgsl_regmap_write((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), value, offsetwords);
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_regread_aperture(mut device: *mut kgsl_device, mut offsetwords: u32, mut value: *mut u32, mut pipe: u32) {
    gen7_host_aperture_set({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, pipe);
    (*(value)) = kgsl_regmap_read((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), offsetwords);
}

// source line 490
unsafe extern "C" fn gen7_protect_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen7_core: *const adreno_gen7_core = to_gen7_core(adreno_dev);
    let mut regs: *const gen7_protected_regs = (*(gen7_core)).protected_regs;
    let mut i: i32 = 0 as i32;
    kgsl_regwrite(device, (((2127 as i32)) as u32), (((11 as u64)) as u32));
    if (*(adreno_dev)).lpac_enabled {
        kgsl_regwrite(device, (((2825 as i32)) as u32), (((11 as u64)) as u32));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(regs).wrapping_offset((i) as isize))).reg) != 0) { break '__kf_loop_1; }
            let mut count: u32 = ((((*(regs).wrapping_offset((i) as isize))).end).wrapping_sub(((*(regs).wrapping_offset((i) as isize))).start));
            kgsl_regwrite(device, ((*(regs).wrapping_offset((i) as isize))).reg, (((((({ {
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
((((((*(regs).wrapping_offset((i) as isize))).start) as u64)) & ((262143 as u64))) } }) | ({ {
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
((((((count) as u64)) << (((18 as i32)) as u32))) & ((2147221504 as u64))) } }))) | ({ {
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
((((((((*(regs).wrapping_offset((i) as isize))).noaccess) as u64)) << (((31 as i32)) as u32))) & ((2147483648 as u64))) } }))) as u32));
        }
    }
}

// source line 526
unsafe extern "C" fn gen7_hwcg_set(mut adreno_dev: *mut adreno_device, mut on: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen7_core: *const adreno_gen7_core = to_gen7_core(adreno_dev);
    let mut value: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!((*(adreno_dev)).hwcg_enabled)) {
        on = ((0 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(gen7_core)).ao_hwcg_count))) { break '__kf_loop_1; }
            gmu_core_regwrite(device, ((*((*(gen7_core)).ao_hwcg).wrapping_offset((i) as isize))).offset, (if (((on) as i32)) != 0 { ((*((*(gen7_core)).ao_hwcg).wrapping_offset((i) as isize))).val } else { (0 as u32) }));
        }
    }
    if (!(!((*(gen7_core)).hwcg).is_null())) {
        kgsl_regwrite(device, (((173 as i32)) as u32), (((1 as i32)) as u32));
        kgsl_regwrite(device, (((286 as i32)) as u32), (((if (((on) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
        if on {
            let mut retry: u32 = (((3 as i32)) as u32);
            kgsl_regwrite(device, (((287 as i32)) as u32), (((1 as i32)) as u32));
            '__kf_loop_2: loop {
                '__kf_dw_2: {
                    udelay((((1 as i32)) as u64));
                    kgsl_regread(device, (((290 as i32)) as u32), (((&raw mut (value))) as *mut u32));
                }
                if !((((!((((((value) as u64)) & ((1 as u64)))) != 0))) && (({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __nv }) != 0))) { break '__kf_loop_2; }
            }
            if (!((((((value) as u64)) & ((1 as u64)))) != 0)) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"RBBM_CGC_P2S_STATUS:TXDONE Poll failed\n\0".as_ptr()) as *const u8));
 };
                kgsl_device_snapshot(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((0 as i32)) != 0);
                return;
            }
            kgsl_regwrite(device, (((173 as i32)) as u32), (0 as u32));
        }
        return;
    }
    kgsl_regread(device, (((174 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if ((((value) == ((2326309506 as u32)))) && ((((on) as i32)) != 0)) {
        return;
    }
    if ((((value) == ((0 as u32)))) && ((!(on)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(gen7_core)).hwcg_count))) { break '__kf_loop_3; }
            kgsl_regwrite(device, ((*((*(gen7_core)).hwcg).wrapping_offset((i) as isize))).offset, (if (((on) as i32)) != 0 { ((*((*(gen7_core)).hwcg).wrapping_offset((i) as isize))).val } else { (0 as u32) }));
        }
    }
    kgsl_regwrite(device, (((174 as i32)) as u32), (if (((on) as i32)) != 0 { (2326309506 as u32) } else { (0 as u32) }));
}

// source line 582
unsafe extern "C" fn gen7_patch_pwrup_reglist(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen7_dev: *mut gen7_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_device) };
    let mut reglist: [adreno_reglist_list; 3] = core::mem::zeroed::<[adreno_reglist_list; 3]>();
    let mut ptr: *mut core::ffi::c_void = (*((*(adreno_dev)).pwrup_reglist)).hostptr;
    let mut lock: *mut cpu_gpu_lock = ((ptr) as *mut cpu_gpu_lock);
    let mut items: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut pipe_id: u32 = 0 as u32;
    let mut dest: *mut u32 = (((((ptr) as *mut u8).wrapping_offset(((16u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
    if (((adreno_is_gen7_0_x_family(adreno_dev)) != 0) || ((adreno_is_gen7_no_cb_family(adreno_dev)) != 0)) {
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen7_0_0_ifpc_pwrup_reglist))) as *const u32);
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((52 as u64)) as u32);
    } else {
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen7_ifpc_pwrup_reglist))) as *const u32);
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((53 as u64)) as u32);
    }
    cpu_gpu_lock::__fld_set_ifpc_list_len(((lock) as *mut cpu_gpu_lock), ((((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count) as u8));
    { let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old };
    if (((((adreno_is_gen7_2_0(adreno_dev)) != 0) || ((adreno_is_gen7_2_1(adreno_dev)) != 0))) || ((adreno_is_gen7_6_0(adreno_dev)) != 0)) {
        if (*(adreno_dev)).lpac_enabled {
            ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen7_2_0_ifpc_pwrup_reglist))) as *const u32);
            ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((2 as u64)) as u32);
            { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_ifpc_list_len(__bp as *const cpu_gpu_lock); let __nv = __old.wrapping_add(((((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count) as u8)); cpu_gpu_lock::__fld_set_ifpc_list_len(__bp, __nv); __nv };
            { let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old };
        }
    }
    if (adreno_is_gen7_9_x(adreno_dev)) != 0 {
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen7_9_x_ifpc_pwrup_reglist))) as *const u32);
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((4 as u64)) as u32);
        { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_ifpc_list_len(__bp as *const cpu_gpu_lock); let __nv = __old.wrapping_add(((((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count) as u8)); cpu_gpu_lock::__fld_set_ifpc_list_len(__bp, __nv); __nv };
        { let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old };
    }
    if (adreno_is_gen7_no_cb_family(adreno_dev)) != 0 {
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen7_pwrup_reglist_no_cb))) as *const u32);
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((17 as u64)) as u32);
    } else {
        if (adreno_is_gen7_0_x_family(adreno_dev)) != 0 {
            ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen7_0_0_pwrup_reglist))) as *const u32);
            ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((15 as u64)) as u32);
        } else {
            ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen7_pwrup_reglist))) as *const u32);
            ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((15 as u64)) as u32);
        }
    }
    cpu_gpu_lock::__fld_set_preemption_list_len(((lock) as *mut cpu_gpu_lock), ((((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count) as u8));
    { let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (items))) { break '__kf_loop_1; }
            let mut r: *const u32 = ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((i) as isize))).regs;
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((i) as isize))).count))) { break '__kf_loop_2; }
                    (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = (*(r).wrapping_offset((j) as isize));
                    kgsl_regread(device, (*(r).wrapping_offset((j) as isize)), { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old });
                }
            }
            if ((((r) == ((((&raw const (gen7_ifpc_pwrup_reglist))) as *const u32)))) || (((r) == ((((&raw const (gen7_0_0_ifpc_pwrup_reglist))) as *const u32))))) {
                let mut cs_len: u32 = adreno_coresight_patch_pwrup_reglist(adreno_dev, dest);
                { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_ifpc_list_len(__bp as *const cpu_gpu_lock); let __nv = __old.wrapping_add(((cs_len) as u8)); cpu_gpu_lock::__fld_set_ifpc_list_len(__bp, __nv); __nv };
                { let __old = dest; let __nv = __old.wrapping_offset((((cs_len).wrapping_mul((((2 as i32)) as u32)))) as isize); dest = __nv; __nv };
            }
        }
    }
    (*(gen7_dev)).ext_pwrup_list_len = (0 as u16);
    if (adreno_is_gen7_no_cb_family(adreno_dev)) != 0 {
        cpu_gpu_lock::__fld_set_dynamic_list_len(((lock) as *mut cpu_gpu_lock), (0 as u16));
        return;
    }
    {
        pipe_id = (((1 as i32)) as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = pipe_id; let __nv = (__old).wrapping_add(1); pipe_id = __nv; __old }; }
            if !(((pipe_id) <= ((((2 as i32)) as u32)))) { break '__kf_loop_3; }
            {
                i = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_4; }
                    let mut pipe: u64 = ((((*((((&raw const (gen7_pwrup_extlist_cb))) as *const gen7_pwrup_extlist)).wrapping_offset((i) as isize))).pipelines) as u64);
                    if (!((((generic_test_bit(((pipe_id) as u64), (((((&raw mut (pipe))) as *mut u64)) as *const u64))) as i32)) != 0)) {
                        continue '__kf_loop_4;
                    }
                    (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = (({ {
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
((((((pipe_id) as u64)) << (((12 as i32)) as u32))) & ((12288 as u64))) } }) as u32);
                    (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = ((*((((&raw const (gen7_pwrup_extlist_cb))) as *const gen7_pwrup_extlist)).wrapping_offset((i) as isize))).offset;
                    gen7_regread_aperture(device, ((*((((&raw const (gen7_pwrup_extlist_cb))) as *const gen7_pwrup_extlist)).wrapping_offset((i) as isize))).offset, { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old }, pipe_id);
                    { let __lp = ((&raw mut (*(gen7_dev)).ext_pwrup_list_len)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
    }
    cpu_gpu_lock::__fld_set_dynamic_list_len(((lock) as *mut cpu_gpu_lock), (*(gen7_dev)).ext_pwrup_list_len);
}

// source line 704
unsafe extern "C" fn _llc_configure_gpu_scid(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpu_scid: u32 = 0 as u32;
    if (((((IS_ERR_OR_NULL((((*(adreno_dev)).gpu_llc_slice) as *const core::ffi::c_void))) as i32)) != 0) || ((!((*(adreno_dev)).gpu_llc_slice_enable)))) {
        return;
    }
    if (llcc_slice_activate((((*(adreno_dev)).gpu_llc_slice) as *mut llcc_slice_desc))) != 0 {
        return;
    }
    gpu_scid = ((llcc_get_slice_id((((*(adreno_dev)).gpu_llc_slice) as *mut llcc_slice_desc))) as u32);
    kgsl_regwrite(device, (((15362 as i32)) as u32), (((((((((((({ {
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
((((((gpu_scid) as u64)) << (((25 as i32)) as u32))) & ((1040187392 as u64))) } }) | ({ {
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
((((((gpu_scid) as u64)) << (((20 as i32)) as u32))) & ((32505856 as u64))) } }))) | ({ {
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
((((((gpu_scid) as u64)) << (((15 as i32)) as u32))) & ((1015808 as u64))) } }))) | ({ {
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
((((((gpu_scid) as u64)) << (((10 as i32)) as u32))) & ((31744 as u64))) } }))) | ({ {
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
((((((gpu_scid) as u64)) << (((5 as i32)) as u32))) & ((992 as u64))) } }))) | ({ {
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
((((gpu_scid) as u64)) & ((31 as u64))) } }))) as u32));
    kgsl_regwrite(device, (((15361 as i32)) as u32), (((({ {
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
((((((gpu_scid) as u64)) << (((10 as i32)) as u32))) & ((31744 as u64))) } }) | ((256 as u64)))) as u32));
}

// source line 731
unsafe extern "C" fn _llc_gpuhtw_slice_activate(mut adreno_dev: *mut adreno_device) {
    if (((((IS_ERR_OR_NULL((((*(adreno_dev)).gpuhtw_llc_slice) as *const core::ffi::c_void))) as i32)) != 0) || ((!((*(adreno_dev)).gpuhtw_llc_slice_enable)))) {
        return;
    }
    llcc_slice_activate((((*(adreno_dev)).gpuhtw_llc_slice) as *mut llcc_slice_desc));
}

// source line 740
unsafe extern "C" fn _set_secvid(mut device: *mut kgsl_device) {
    kgsl_regwrite(device, (((63491 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((63488 as i32)) as u32), (((4026531840 as u64)) as u32));
    kgsl_regwrite(device, (((63489 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((63490 as i32)) as u32), (({ {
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
(((((({ let __a: u32 = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu))).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu))).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu))).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (4294963200 as u32) } else { (((268435456 as i32)) as u32) }); let __b: u32 = (((4096 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64)) << (((12 as i32)) as u32))) & ((4294963200 as u64))) } }) as u32));
}

// source line 755
unsafe extern "C" fn gen7_get_uche_trap_base() -> u64 {
    return (562949953417216 as u64);
}

// source line 777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_enable_ahb_timeout_detection(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut val: u32 = 0 as u32;
    if (!(((*(adreno_dev)).ahb_timeout_val) != 0)) {
        return;
    }
    val = (((((6912 as u64)) | ({ {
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
(((((*(adreno_dev)).ahb_timeout_val) as u64)) & ((31 as u64))) } }))) as u32);
    kgsl_regwrite(device, (((161808 as i32)) as u32), val);
    kgsl_regwrite(device, (((161809 as i32)) as u32), val);
    kgsl_regwrite(device, (((161810 as i32)) as u32), val);
    kgsl_regwrite(device, (((161811 as i32)) as u32), val);
    kgsl_regwrite(device, (((161812 as i32)) as u32), val);
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen7_core: *const adreno_gen7_core = to_gen7_core(adreno_dev);
    let mut mal: u32 = 0 as u32;
    let mut mode: u32 = (0 as u32);
    let mut rgb565_predicator: u32 = (0 as u32);
    let mut gen7_dev: *mut gen7_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_device) };
    let mut hbb_lo: u32 = (((1 as i32)) as u32);
    let mut hbb_hi: u32 = (0 as u32);
    let mut pwrup_lock: *mut cpu_gpu_lock = (((*((*(adreno_dev)).pwrup_reglist)).hostptr) as *mut cpu_gpu_lock);
    let mut uche_trap_base: u64 = gen7_get_uche_trap_base();
    kgsl_regwrite(device, (((17 as i32)) as u32), (((if (adreno_is_gen7_3_0(adreno_dev)) != 0 { (3 as i32) } else { (34734610 as i32) })) as u32));
    kgsl_regwrite(device, (((3642 as i32)) as u32), (((16924896 as i32)) as u32));
    kgsl_regwrite(device, (((1291 as i32)) as u32), (4294967295 as u32));
    kgsl_regwrite(device, (((3593 as i32)) as u32), ((((uche_trap_base) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((3594 as i32)) as u32), ((((((uche_trap_base) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((3591 as i32)) as u32), ((((uche_trap_base) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((3592 as i32)) as u32), ((((((uche_trap_base) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    if ((*(adreno_dev)).uche_gmem_base) != 0 {
        kgsl_regwrite(device, (((3595 as i32)) as u32), (((*(adreno_dev)).uche_gmem_base) as u32));
        kgsl_regwrite(device, (((3596 as i32)) as u32), (0 as u32));
        kgsl_regwrite(device, (((3597 as i32)) as u32), (((((((*(adreno_dev)).uche_gmem_base).wrapping_add((*((*(adreno_dev)).gpucore)).gmem_size))).wrapping_sub((((1 as i32)) as u64)))) as u32));
        kgsl_regwrite(device, (((3598 as i32)) as u32), (0 as u32));
    }
    kgsl_regwrite(device, (((3607 as i32)) as u32), (((8388608 as i32)) as u32));
    if (*(adreno_dev)).lpac_enabled {
        kgsl_regrmw(device, (((3602 as i32)) as u32), (((1073741824 as u64)) as u32), (((1073741824 as u64)) as u32));
    }
    kgsl_regwrite(device, (((3644 as i32)) as u32), (((420110 as u64)) as u32));
    if ((((((cpu_gpu_lock::__fld_get_dynamic_list_len(((pwrup_lock) as *const cpu_gpu_lock))) as i32)).wrapping_sub((((*(gen7_dev)).ext_pwrup_list_len) as i32)))) > ((0 as i32))) {
        kgsl_regwrite(device, (((1280 as i32)) as u32), (((1 as i32)) as u32));
    }
    kgsl_regwrite(device, (((129090 as i32)) as u32), (((4 as u64)) as u32));
    if ((((((*(adreno_dev)).bcl_enabled) as i32)) != 0) && ((adreno_is_gen7_2_x_family(adreno_dev)) != 0)) {
        kgsl_regrmw(device, (((129090 as i32)) as u32), (((65280 as u64)) as u32), (((9728 as u64)) as u32));
    }
    if (of_property_read_u32(((((*((*(device)).pdev)).dev).of_node) as *const device_node), ((b"qcom,min-access-length\0".as_ptr()) as *const u8), (((&raw mut (mal))) as *mut u32))) != 0 {
        mal = (((32 as i32)) as u32);
    }
    of_property_read_u32(((((*((*(device)).pdev)).dev).of_node) as *const device_node), ((b"qcom,ubwc-mode\0".as_ptr()) as *const u8), (((&raw mut (mode))) as *mut u32));
    if (!(({ let mut __ret_warn_on: i32 = (((!((!((!(((*(adreno_dev)).highest_bank_bit) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen7_111();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0)) {
        hbb_lo = (((((*(adreno_dev)).highest_bank_bit).wrapping_sub((((13 as i32)) as u32)))) & ((((3 as i32)) as u32)));
        hbb_hi = (((((((*(adreno_dev)).highest_bank_bit).wrapping_sub((((13 as i32)) as u32)))) >> (((2 as i32)) as u32))) & ((((1 as i32)) as u32)));
    }
    if ((mode) == ((((4 as i32)) as u32))) {
        rgb565_predicator = (((1 as i32)) as u32);
    }
    kgsl_regwrite(device, (((36360 as i32)) as u32), (((((((((((if ((rgb565_predicator) == ((((1 as i32)) as u32))) { (2048 as u64) } else { (0 as u64) })) | ((if ((hbb_hi) == ((((1 as i32)) as u32))) { (1024 as u64) } else { (0 as u64) })))) | ((16 as u64)))) | ((if ((mal) == ((((64 as i32)) as u32))) { (8 as u64) } else { (0 as u64) })))) | ({ {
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
((((((hbb_lo) as u64)) << (((1 as i32)) as u32))) & ((6 as u64))) } }))) as u32));
    kgsl_regwrite(device, (((46596 as i32)) as u32), (((((((if ((hbb_hi) == ((((1 as i32)) as u32))) { (16 as u64) } else { (0 as u64) })) | ((if ((mal) == ((((64 as i32)) as u32))) { (8 as u64) } else { (0 as u64) })))) | ({ {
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
((((((hbb_lo) as u64)) << (((1 as i32)) as u32))) & ((6 as u64))) } }))) as u32));
    if (adreno_is_gen7_9_x(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((46601 as i32)) as u32), (((1071669236 as i32)) as u32));
        kgsl_regwrite(device, (((46602 as i32)) as u32), (((1067510766 as i32)) as u32));
        kgsl_regwrite(device, (((46603 as i32)) as u32), (((1062310893 as i32)) as u32));
        kgsl_regwrite(device, (((46604 as i32)) as u32), (((1057113072 as i32)) as u32));
    }
    kgsl_regwrite(device, (((44546 as i32)) as u32), (((((((({ {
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
((((((hbb_hi) as u64)) << (((10 as i32)) as u32))) & ((3072 as u64))) } }) | ((32 as u64)))) | ((if ((mal) == ((((64 as i32)) as u32))) { (8 as u64) } else { (0 as u64) })))) | ({ {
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
((((((hbb_lo) as u64)) << (((1 as i32)) as u32))) & ((6 as u64))) } }))) as u32));
    if (!((adreno_is_gen7_no_cb_family(adreno_dev)) != 0)) {
        gen7_regwrite_aperture(device, (((34306 as i32)) as u32), (({ {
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
(((((((((*(adreno_dev)).highest_bank_bit).wrapping_sub((((13 as i32)) as u32)))) as u64)) << (((5 as i32)) as u32))) & ((480 as u64))) } }) as u32), (((1 as i32)) as u32));
        gen7_regwrite_aperture(device, (((34306 as i32)) as u32), (({ {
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
(((((((((*(adreno_dev)).highest_bank_bit).wrapping_sub((((13 as i32)) as u32)))) as u64)) << (((5 as i32)) as u32))) & ((480 as u64))) } }) as u32), (((2 as i32)) as u32));
        gen7_host_aperture_set(adreno_dev, (0 as u32));
    } else {
        kgsl_regwrite(device, (((34306 as i32)) as u32), (({ {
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
(((((((((*(adreno_dev)).highest_bank_bit).wrapping_sub((((13 as i32)) as u32)))) as u64)) << (((5 as i32)) as u32))) & ((480 as u64))) } }) as u32));
    }
    kgsl_regwrite(device, (((3585 as i32)) as u32), (((((if ((mal) == ((((64 as i32)) as u32))) { (8388608 as u64) } else { (0 as u64) })) | ({ {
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
((((((hbb_lo) as u64)) << (((21 as i32)) as u32))) & ((6291456 as u64))) } }))) as u32));
    kgsl_regwrite(device, (((31 as i32)) as u32), (((((1073741824 as u64)) | ({ {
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
(((((*(gen7_core)).hang_detect_cycles) as u64)) & ((268435455 as u64))) } }))) as u32));
    kgsl_regwrite(device, (((3609 as i32)) as u32), (((((128 as u64)) | ({ {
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
(((((*(adreno_dev)).uche_client_pf) as u64)) & ((15 as u64))) } }))) as u32));
    if adreno_is_preemption_enabled(adreno_dev) {
        kgsl_regwrite(device, (((36432 as i32)) as u32), (((1 as i32)) as u32));
    }
    if (adreno_is_gen7_9_x(adreno_dev)) != 0 {
        kgsl_regrmw(device, (((36392 as i32)) as u32), (((524288 as u64)) as u32), (((524288 as u64)) as u32));
        kgsl_regwrite(device, (((46594 as i32)) as u32), (((788224 as i32)) as u32));
    } else {
        kgsl_regrmw(device, (((36392 as i32)) as u32), (((2048 as u64)) as u32), (((2048 as u64)) as u32));
    }
    kgsl_regwrite(device, (((146190 as i32)) as u32), (4278190080 as u32));
    kgsl_regrmw(device, (((129089 as i32)) as u32), (((255 as i32)) as u32), (((32 as i32)) as u32));
    kgsl_regwrite(device, (((129088 as i32)) as u32), (((1 as i32)) as u32));
    gen7_protect_init(adreno_dev);
    _llc_configure_gpu_scid(adreno_dev);
    _llc_gpuhtw_slice_activate(adreno_dev);
    kgsl_regwrite(device, (((2116 as i32)) as u32), (((111 as u64)) as u32));
    if (!((adreno_is_gen7_no_cb_family(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((2768 as i32)) as u32), (((15 as u64)) as u32));
    }
    if ((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0 {
        kgsl_regwrite(device, (((2865 as i32)) as u32), (((15 as u64)) as u32));
    }
    if ((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0 {
        kgsl_regwrite(device, (((2936 as i32)) as u32), (((1 as u64)) as u32));
    }
    if (((((((((((((adreno_is_gen7_0_0(adreno_dev)) != 0) || ((adreno_is_gen7_0_1(adreno_dev)) != 0))) || ((adreno_is_gen7_4_0(adreno_dev)) != 0))) || ((adreno_is_gen7_2_0(adreno_dev)) != 0))) || ((adreno_is_gen7_2_1(adreno_dev)) != 0))) || ((adreno_is_gen7_6_0(adreno_dev)) != 0))) || ((adreno_is_gen7_11_0(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((2113 as i32)) as u32), (((1 as i32)) as u32));
        kgsl_regwrite(device, (((2778 as i32)) as u32), (((1 as i32)) as u32));
        if (*(adreno_dev)).lpac_enabled {
            kgsl_regwrite(device, (((2864 as i32)) as u32), (((1 as i32)) as u32));
        }
    }
    if (((((adreno_is_gen7_2_0(adreno_dev)) != 0) || ((adreno_is_gen7_2_1(adreno_dev)) != 0))) || ((adreno_is_gen7_6_0(adreno_dev)) != 0)) {
        if (*(adreno_dev)).lpac_enabled {
            kgsl_regwrite(device, (((44553 as i32)) as u32), (((16 as u64)) as u32));
            kgsl_regwrite(device, (((44932 as i32)) as u32), (((16 as u64)) as u32));
        }
    }
    _set_secvid(device);
    gen7_hwcg_set(adreno_dev, ((1 as i32)) != 0);
    if (((!((*(adreno_dev)).patch_reglist))) && ((((*((*(adreno_dev)).pwrup_reglist)).gpuaddr) != ((0 as u64))))) {
        gen7_patch_pwrup_reglist(adreno_dev);
        (*(adreno_dev)).patch_reglist = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 1029
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_rdpm_mx_freq_update(mut gmu: *mut gen7_gmu_device, mut freq: u32) {
    if !((*(gmu)).rdpm_mx_virt).is_null() {
        writel_relaxed({ let __a: u32 = freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((((((*(gmu)).rdpm_mx_virt) as *mut u8).wrapping_offset(((3840 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 1042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_rdpm_cx_freq_update(mut gmu: *mut gen7_gmu_device, mut freq: u32) {
    if !((*(gmu)).rdpm_cx_virt).is_null() {
        writel_relaxed({ let __a: u32 = freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((((((*(gmu)).rdpm_cx_virt) as *mut u8).wrapping_offset(((3860 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 1055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_scm_gpu_init_cx_regs(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpu_req: u32 = (((1 as u64)) as u32);
    let mut ret: i32 = 0 as i32;
    if ((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0 {
        { let __old = gpu_req; let __nv = (__old | ((((2 as u64)) as u32))); gpu_req = __nv; __nv };
    }
    if ((((*((*(adreno_dev)).gpucore)).features) & ((1048576 as u64)))) != 0 {
        { let __old = gpu_req; let __nv = (__old | ((((4 as u64)) as u32))); gpu_req = __nv; __nv };
    }
    if (adreno_is_gen7_9_x(adreno_dev)) != 0 {
        { let __old = gpu_req; let __nv = (__old | ((((8 as u64)) as u32))); gpu_req = __nv; __nv };
    }
    ret = kgsl_scm_gpu_init_regs((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), gpu_req);
    if (((!((ret) != 0))) && (((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0)) {
        (*(adreno_dev)).bcl_enabled = ((1 as i32)) != 0;
    }
    if (((!((ret) != 0))) && (((((*((*(adreno_dev)).gpucore)).features) & ((1048576 as u64)))) != 0)) {
        (*(adreno_dev)).clx_enabled = ((1 as i32)) != 0;
    }
    return (if ((ret) == (((95 as i32)).wrapping_neg())) { (0 as i32) } else { ret });
}

// source line 1091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_spin_idle_debug(mut adreno_dev: *mut adreno_device, mut str: *const u8) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rptr: u32 = 0 as u32;
    let mut wptr: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut status3: u32 = 0 as u32;
    let mut intstatus: u32 = 0 as u32;
    let mut hwfault: u32 = 0 as u32;
    { {
}
_dev_err((((*(device)).dev) as *const device), str);
 };
    kgsl_regread(device, (((2054 as i32)) as u32), (((&raw mut (rptr))) as *mut u32));
    kgsl_regread(device, (((2055 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
    kgsl_regread(device, (((528 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regread(device, (((531 as i32)) as u32), (((&raw mut (status3))) as *mut u32));
    kgsl_regread(device, (((513 as i32)) as u32), (((&raw mut (intstatus))) as *mut u32));
    kgsl_regread(device, (((2081 as i32)) as u32), (((&raw mut (hwfault))) as *mut u32));
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"rb=%d pos=%X/%X rbbm_status=%8.8X/%8.8X int_0_status=%8.8X\n\0".as_ptr()) as *const u8), (if !((*(adreno_dev)).cur_rb).is_null() { (*((*(adreno_dev)).cur_rb)).id } else { ((1 as i32)).wrapping_neg() }), rptr, wptr, status, status3, intstatus);
 };
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b" hwfault=%8.8X\n\0".as_ptr()) as *const u8), hwfault);
 };
    kgsl_device_snapshot(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((0 as i32)) != 0);
}

// source line 1126
unsafe extern "C" fn gen7_send_cp_init(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer) -> i32 {
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    cmds = adreno_ringbuffer_allocspace(rb, (((10 as i32)) as u32));
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    gen7_cp_init_cmds(adreno_dev, cmds);
    ret = gen7_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
    if (!((ret) != 0)) {
        ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
        if (ret) != 0 {
            gen7_spin_idle_debug(adreno_dev, ((b"CP initialization failed to idle\n\0".as_ptr()) as *const u8));
            (*(rb)).wptr = (0 as u32);
            (*(rb))._wptr = (0 as u32);
        }
    }
    return ret;
}

// source line 1152
unsafe extern "C" fn gen7_post_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rb: *mut adreno_ringbuffer = (*(adreno_dev)).cur_rb;
    let mut preempt: *mut adreno_preemption = (((&raw mut (*(adreno_dev)).preempt)) as *mut adreno_preemption);
    let mut kmd_postamble_addr: u64 = 0 as u64;
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return (0 as i32);
    }
    kmd_postamble_addr = (((*((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).scratch)).gpuaddr).wrapping_add((800 as u64)));
    gen7_preemption_prepare_postamble(adreno_dev);
    cmds = adreno_ringbuffer_allocspace(rb, (((if ((*(preempt)).postamble_bootup_len) != 0 { (16 as i32) } else { (12 as i32) })) as u32));
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((86 as i32)) as u32), (((6 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((1 as i32)) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((((*((*(rb)).preemption_desc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((((((*((*(rb)).preemption_desc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((2 as i32)) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((((*((*(rb)).secure_preemption_desc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((((((*((*(rb)).secure_preemption_desc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    if ((*(preempt)).postamble_bootup_len) != 0 {
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((85 as i32)) as u32), (((3 as i32)) as u32));
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((kmd_postamble_addr) & ((((4294967295 as u32)) as u64)))) as u32);
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = ((((((kmd_postamble_addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((((3145728 as u64)) | ({ {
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
((((((*(adreno_dev)).preempt).postamble_bootup_len) as u64)) & ((1048575 as u64))) } }))) as u32);
    }
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((107 as i32)) as u32), (((4 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
    ret = gen7_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
    if (!((ret) != 0)) {
        ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
        if (ret) != 0 {
            gen7_spin_idle_debug(adreno_dev, ((b"hw preemption initialization failed to idle\n\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 1205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_rb_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gen7_core: *const adreno_gen7_core = to_gen7_core(adreno_dev);
    let mut fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut addr: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            memset((*((*(rb)).buffer_desc)).hostptr, (170 as i32), (((32768 as i32)) as u64));
            kgsl_sharedmem_writel((((*(device)).scratch) as *const kgsl_memdesc), (((((*(rb)).id) as u64)).wrapping_mul((32u64))), (0 as u32));
            kgsl_sharedmem_writel((((*(device)).scratch) as *const kgsl_memdesc), (((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((4 as u64))), (0 as u32));
            (*(rb)).wptr = (0 as u32);
            (*(rb))._wptr = (0 as u32);
            (*(rb)).wptr_preempt_end = (!((0 as u32)));
        }
    }
    gen7_preemption_start(adreno_dev);
    rb = (*(adreno_dev)).cur_rb;
    addr = (((*((*(device)).scratch)).gpuaddr).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((32u64)))));
    kgsl_regwrite(device, (((2052 as i32)) as u32), ((((addr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2053 as i32)) as u32), ((((((addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    if (!((adreno_is_gen7_no_cb_family(adreno_dev)) != 0)) {
        addr = (((*((*(device)).scratch)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((4 as u64)))));
        kgsl_regwrite(device, (((2712 as i32)) as u32), ((((addr) & ((((4294967295 as u32)) as u64)))) as u32));
        kgsl_regwrite(device, (((2713 as i32)) as u32), ((((((addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    }
    kgsl_regwrite(device, (((2050 as i32)) as u32), (((({ {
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
(12 as u64) } }) | ({ {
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
(512 as u64) } }))) as u32));
    kgsl_regwrite(device, (((2048 as i32)) as u32), (((((*((*(rb)).buffer_desc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2049 as i32)) as u32), (((((((*((*(rb)).buffer_desc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2096 as i32)) as u32), (((((*((*(fw)).memdesc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2097 as i32)) as u32), (((((((*((*(fw)).memdesc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2056 as i32)) as u32), (((1 as i32)) as u32));
    ret = gen7_send_cp_init(adreno_dev, rb);
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_zap_shader_load(adreno_dev, (*(gen7_core)).zap_name);
    if (ret) != 0 {
        return ret;
    }
    if (!(((*(adreno_dev)).zap_loaded) != 0)) {
        kgsl_regwrite(device, (((62464 as i32)) as u32), (0 as u32));
    } else {
        cmds = adreno_ringbuffer_allocspace(rb, (((2 as i32)) as u32));
        if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
        }
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((102 as i32)) as u32), (((1 as i32)) as u32));
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
        ret = gen7_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
        if (!((ret) != 0)) {
            ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
            if (ret) != 0 {
                gen7_spin_idle_debug(adreno_dev, ((b"Switch to unsecure failed to idle\n\0".as_ptr()) as *const u8));
                return ret;
            }
        }
    }
    return gen7_post_start(adreno_dev);
}

// source line 1301
unsafe extern "C" fn gen7_gpu_keepalive(mut adreno_dev: *mut adreno_device, mut state: bool) {
    gmu_core_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129219 as i32)) as u32), ((state) as u32));
}

// source line 1308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_hw_isidle(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut reg: u32 = 0 as u32;
    gmu_core_regread(device, (((146188 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    return ((if (((((reg) as u64)) & ((8388608 as u64)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 1319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_microcode_read(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut sqe_fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    let mut gen7_core: *const adreno_gen7_core = to_gen7_core(adreno_dev);
    return adreno_get_firmware(adreno_dev, (*(gen7_core)).sqefw_name, sqe_fw);
}

// source line 1345
unsafe extern "C" fn gen7_cp_hw_err_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status1: u32 = 0 as u32;
    let mut status2: u32 = 0 as u32;
    let mut dev: *mut device = (*(device)).dev;
    let mut opcode: u32 = 0 as u32;
    kgsl_regread(device, (((2083 as i32)) as u32), (((&raw mut (status1))) as *mut u32));
    if (((((status1) as u64)) & ((1 as u64)))) != 0 {
        kgsl_regwrite(device, (((2312 as i32)) as u32), (((1 as i32)) as u32));
        kgsl_regread(device, (((2313 as i32)) as u32), (((&raw mut (opcode))) as *mut u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP opcode error interrupt | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), opcode);
 };
            }
        }
    }
    if (((((status1) as u64)) & ((2 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit(((dev) as *const device), ((b"CP ucode error interrupt\n\0".as_ptr()) as *const u8));
 };
        }
    }
    if (((((status1) as u64)) & ((4 as u64)))) != 0 {
        kgsl_regread(device, (((2081 as i32)) as u32), (((&raw mut (status2))) as *mut u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP | Ringbuffer HW fault | status=%x\n\0".as_ptr()) as *const u8), status2);
 };
            }
        }
    }
    if (((((status1) as u64)) & ((16 as u64)))) != 0 {
        kgsl_regread(device, (((2084 as i32)) as u32), (((&raw mut (status2))) as *mut u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP | Protected mode error | %s | addr=%x | status=%x\n\0".as_ptr()) as *const u8), (if (((((status2) as u64)) & ((1048576 as u64)))) != 0 { ((b"READ\0".as_ptr()) as *mut u8) } else { ((b"WRITE\0".as_ptr()) as *mut u8) }), ((status2) & ((((262143 as i32)) as u32))), status2);
 };
            }
        }
    }
    if (((((status1) as u64)) & ((64 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit(((dev) as *const device), ((b"CP VSD decoder parity error\n\0".as_ptr()) as *const u8));
 };
        }
    }
    if (((((status1) as u64)) & ((128 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit(((dev) as *const device), ((b"CP Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
        }
    }
    if ((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0 {
        if (((((status1) as u64)) & ((256 as u64)))) != 0 {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP Opcode error LPAC\n\0".as_ptr()) as *const u8));
 };
            }
        }
        if (((((status1) as u64)) & ((512 as u64)))) != 0 {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP ucode error LPAC\n\0".as_ptr()) as *const u8));
 };
            }
        }
        if (((((status1) as u64)) & ((1024 as u64)))) != 0 {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP hw fault LPAC\n\0".as_ptr()) as *const u8));
 };
            }
        }
        if (((((status1) as u64)) & ((2048 as u64)))) != 0 {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP register protection LPAC\n\0".as_ptr()) as *const u8));
 };
            }
        }
        if (((((status1) as u64)) & ((4096 as u64)))) != 0 {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP illegal instruction LPAC\n\0".as_ptr()) as *const u8));
 };
            }
        }
    }
    if (!((adreno_is_gen7_no_cb_family(adreno_dev)) != 0)) {
        if (((((status1) as u64)) & ((8192 as u64)))) != 0 {
            kgsl_regwrite(device, (((2695 as i32)) as u32), (((1 as i32)) as u32));
            kgsl_regread(device, (((2696 as i32)) as u32), (((&raw mut (opcode))) as *mut u32));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"CP opcode error BV | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), opcode);
 };
                }
            }
        }
        if (((((status1) as u64)) & ((16384 as u64)))) != 0 {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP ucode error BV\n\0".as_ptr()) as *const u8));
 };
            }
        }
        if (((((status1) as u64)) & ((32768 as u64)))) != 0 {
            kgsl_regread(device, (((2660 as i32)) as u32), (((&raw mut (status2))) as *mut u32));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"CP BV | Ringbuffer HW fault | status=%x\n\0".as_ptr()) as *const u8), status2);
 };
                }
            }
        }
        if (((((status1) as u64)) & ((65536 as u64)))) != 0 {
            kgsl_regread(device, (((2657 as i32)) as u32), (((&raw mut (status2))) as *mut u32));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"CP BV | Protected mode error | %s | addr=%x | status=%x\n\0".as_ptr()) as *const u8), (if (((((status2) as u64)) & ((1048576 as u64)))) != 0 { ((b"READ\0".as_ptr()) as *mut u8) } else { ((b"WRITE\0".as_ptr()) as *mut u8) }), ((status2) & ((((262143 as i32)) as u32))), status2);
 };
                }
            }
        }
        if (((((status1) as u64)) & ((131072 as u64)))) != 0 {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit(((dev) as *const device), ((b"CP illegal instruction BV\n\0".as_ptr()) as *const u8));
 };
            }
        }
    }
}

// source line 1430
unsafe extern "C" fn gen7_err_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut dev: *mut device = (*(device)).dev;
    match ((bit) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut err_details_0: u32 = 0 as u32;
                let mut err_details_1: u32 = 0 as u32;
                kgsl_regread(device, (((2484 as i32)) as u32), (((&raw mut (err_details_0))) as *mut u32));
                kgsl_regread(device, (((2511 as i32)) as u32), (((&raw mut (err_details_1))) as *mut u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_err_callback\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((dev) as *const device), ((b"CP: AHB bus error, CP_RL_ERROR_DETAILS_0:0x%x CP_RL_ERROR_DETAILS_1:0x%x\n\0".as_ptr()) as *const u8), err_details_0, err_details_1);
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"RBBM: ATB ASYNC overflow\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"RBBM: ATB bus overflow\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"UCHE: Out of bounds access\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"UCHE: Trap interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            {
                let mut lo: u32 = 0 as u32;
                let mut hi: u32 = 0 as u32;
                kgsl_regread(device, (((64512 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
                kgsl_regread(device, (((64513 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_err_callback\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit(((dev) as *const device), ((b"TSB: Write error interrupt: Address: 0x%lx MID: %lu\n\0".as_ptr()) as *const u8), (((({ {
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
((((hi) as u64)) & ((131071 as u64))) } }) << (((32 as i32)) as u32))) | (((lo) as u64))), { {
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
((((((hi) as u64)) & ((4286578688 as u64)))) >> (((23 as i32)) as u32)) } });
 };
                    }
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit(((dev) as *const device), ((b"Unknown interrupt %d\n\0".as_ptr()) as *const u8), bit);
 };
                }
            }
        },
    }
}

// source line 1489
unsafe extern "C" fn gen7_fault_block_uche(mut device: *mut kgsl_device, mut str: *mut u8, mut size: i32, mut lpac: bool) -> *const u8 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut uche_client_id: u32 = 0 as u32;
    let mut uche_client_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut fault_block: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_fail: {
        '__lbl_regread_fail: {
            adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
            uche_client_id = (*(adreno_dev)).uche_client_pf;
            if (!((mutex_trylock((((&raw mut (*(device)).mutex)) as *mut mutex))) != 0)) {
                break '__lbl_regread_fail;
            }
            if (!(kgsl_state_is_awake(device))) {
                mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
                break '__lbl_regread_fail;
            }
            kgsl_regread(device, (((3609 as i32)) as u32), (((&raw mut (uche_client_id))) as *mut u32));
            mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
            if ((uche_client_id) == ((((1543552256 as i32)) as u32))) {
                uche_client_id = (*(adreno_dev)).uche_client_pf;
                break '__lbl_regread_fail;
            }
            { let __old = uche_client_id; let __nv = (__old & ((((127 as u64)) as u32))); uche_client_id = __nv; __nv };
        } // label: regread_fail
        if lpac {
            fault_block = ((b"UCHE_LPAC\0".as_ptr()) as *const u8);
            if ((((uche_client_id) as u64)) >= ((8 as u64))) {
                break '__lbl_fail;
            }
            uche_client_str = (*((((&raw mut (uche_lpac_client))) as *const *const u8)).wrapping_offset((uche_client_id) as isize));
        } else {
            fault_block = ((b"UCHE\0".as_ptr()) as *const u8);
            if ((((uche_client_id) as u64)) >= ((16 as u64))) {
                break '__lbl_fail;
            }
            uche_client_str = (*((((&raw mut (uche_client))) as *const *const u8)).wrapping_offset((uche_client_id) as isize));
        }
        snprintf(str, ((size) as u64), ((b"%s: %s\0".as_ptr()) as *const u8), fault_block, uche_client_str);
        return ((str) as *const u8);
    } // label: fail
    snprintf(str, ((size) as u64), ((b"%s: Unknown (client_id: %u)\0".as_ptr()) as *const u8), fault_block, uche_client_id);
    return ((str) as *const u8);
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1545
unsafe extern "C" fn gen7_iommu_fault_block(mut device: *mut kgsl_device, mut fsynr1: u32) -> *const u8 {
    let mut mid: u32 = ((fsynr1) & ((((255 as i32)) as u32)));
    static mut str: [u8; 36] = [0 as u8; 36];
    match ((mid) as i128) {
        0 => '__kf_sw_1: {
            return ((b"CP\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"UCHE: Unknown\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"UCHE_LPAC: Unknown\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return gen7_fault_block_uche(device, (((&raw mut (str))) as *mut u8), (((36u64)) as i32), ((0 as i32)) != 0);
        },
        4 => '__kf_sw_1: {
            return ((b"CCU\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"Flag cache\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"PREFETCH\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"GMU\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return gen7_fault_block_uche(device, (((&raw mut (str))) as *mut u8), (((36u64)) as i32), ((1 as i32)) != 0);
        },
        _ => {}
    }
    snprintf((((&raw mut (str))) as *mut u8), (36u64), ((b"Unknown (mid: %u)\0".as_ptr()) as *const u8), mid);
    return (((((&raw mut (str))) as *mut u8)) as *const u8);
}

// source line 1576
unsafe extern "C" fn gen7_cp_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    if adreno_is_preemption_enabled(adreno_dev) {
        gen7_preemption_trigger(adreno_dev, ((1 as i32)) != 0);
    }
    adreno_scheduler_queue(adreno_dev);
}

// source line 1589
unsafe extern "C" fn gen7_gpc_err_int_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: GPC error\n\0".as_ptr()) as *const u8));
 };
    adreno_irqctrl(adreno_dev, (0 as i32));
    adreno_scheduler_fault(adreno_dev, (((1 as u64)) as u32));
}

// source line 1611
unsafe extern "C" fn gen7_swfuse_violation_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    kgsl_regread(device, (((704 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regwrite(device, (((705 as i32)) as u32), (0 as u32));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_swfuse_violation_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: SW Feature Fuse violation status=0x%8.8x\n\0".as_ptr()) as *const u8), status);
 };
        }
    }
    if (((((status) as u64)) & ((6 as u64)))) != 0 {
        adreno_irqctrl(adreno_dev, (0 as i32));
        adreno_scheduler_fault(adreno_dev, (((2 as u64)) as u32));
    }
}

// source line 1685
unsafe extern "C" fn gen7_irq_poll_fence(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut status: u32 = 0 as u32;
    let mut fence: u32 = 0 as u32;
    let mut fence_retries: u32 = (0 as u32);
    let mut a: u64 = 0 as u64;
    let mut b: u64 = 0 as u64;
    let mut c: u64 = 0 as u64;
    a = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    kgsl_regread(device, (((146192 as i32)) as u32), (((&raw mut (fence))) as *mut u32));
    '__kf_loop_1: while ((fence) != ((0 as u32))) {
        b = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
        udelay((((1 as i32)) as u64));
        kgsl_regread(device, (((146192 as i32)) as u32), (((&raw mut (fence))) as *mut u32));
        if ((((fence_retries) == ((((100 as i32)) as u32)))) && (((fence) != ((0 as u32))))) {
            c = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
            kgsl_regread(device, (((146197 as i32)) as u32), (((&raw mut (status))) as *mut u32));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen7_irq_poll_fence\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"status=0x%x Unmasked status=0x%x Mask=0x%x timestamps: %llx %llx %llx\n\0".as_ptr()) as *const u8), ((status) & ((*(adreno_dev)).irq_mask)), status, (*(adreno_dev)).irq_mask, a, b, c);
 };
                }
            }
            return ((110 as i32)).wrapping_neg();
        }
        { let __old = fence_retries; let __nv = (__old).wrapping_add(1); fence_retries = __nv; __old };
    }
    return (0 as i32);
}

// source line 1722
unsafe extern "C" fn gen7_hwsched_irq_handler(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    gen7_gpu_keepalive(adreno_dev, ((1 as i32)) != 0);
    kgsl_regread(device, (((513 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regwrite(device, (((55 as i32)) as u32), status);
    ret = adreno_irq_callbacks(adreno_dev, (((&raw const (gen7_irq_funcs))) as *const adreno_irq_funcs), status);
    trace_kgsl_gen7_irq_status(adreno_dev, status);
    if (!((((((adreno_gpu_fault(adreno_dev)) as u64)) & ((2 as u64)))) != 0)) {
        gen7_gpu_keepalive(adreno_dev, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 1750
unsafe extern "C" fn gen7_irq_handler(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        ret = (0 as u32);
        gen7_gpu_keepalive(adreno_dev, ((1 as i32)) != 0);
        if (gen7_irq_poll_fence(adreno_dev)) != 0 {
            adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
            break '__lbl_done;
        }
        kgsl_regread(device, (((513 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        kgsl_regwrite(device, (((55 as i32)) as u32), status);
        ret = adreno_irq_callbacks(adreno_dev, (((&raw const (gen7_irq_funcs))) as *const adreno_irq_funcs), status);
        trace_kgsl_gen7_irq_status(adreno_dev, status);
    } // label: done
    if (!((((((adreno_gpu_fault(adreno_dev)) as u64)) & ((2 as u64)))) != 0)) {
        gen7_gpu_keepalive(adreno_dev, ((0 as i32)) != 0);
    }
    return ret;
    0 as u32
}

// source line 1784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_probe_common(mut pdev: *mut platform_device, mut adreno_dev: *mut adreno_device, mut chipid: u32, mut gpucore: *const adreno_gpu_core) -> i32 {
    let mut gpudev: *const adreno_gpudev = (*(gpucore)).gpudev;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut gen7_core: *const adreno_gen7_core = (({ {
}
(((((((gpucore) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_gen7_core) }) as *const adreno_gen7_core);
    let mut ret: i32 = 0 as i32;
    (*(adreno_dev)).gpucore = gpucore;
    (*(adreno_dev)).chipid = chipid;
    adreno_reg_offset_init((*(gpudev)).reg_offsets);
    (*(adreno_dev)).hwcg_enabled = ((1 as i32)) != 0;
    (*(adreno_dev)).uche_client_pf = (((1 as i32)) as u32);
    kgsl_pwrscale_fast_bus_hint((*(gen7_core)).fast_bus_hint);
    (*(pwr)).rt_bus_hint = (*(gen7_core)).rt_bus_hint;
    if (adreno_is_gen7_11_0(adreno_dev)) != 0 {
        (*(pwr)).cx_cfg_gdsc_offset = (((156708 as i32)) as u32);
    } else {
        if (adreno_is_gen7_17_0(adreno_dev)) != 0 {
            (*(pwr)).cx_cfg_gdsc_offset = (((156741 as i32)) as u32);
        } else {
            (*(pwr)).cx_cfg_gdsc_offset = (((156739 as i32)) as u32);
        }
    }
    ret = adreno_device_probe(pdev, adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    if adreno_preemption_feature_set(adreno_dev) {
        let mut gen7_core: *const adreno_gen7_core = to_gen7_core(adreno_dev);
        ((*(adreno_dev)).preempt).preempt_level = (*(gen7_core)).preempt_level;
        ((*(adreno_dev)).preempt).skipsaverestore = ((1 as i32)) != 0;
        ((*(adreno_dev)).preempt).usesgmem = ((1 as i32)) != 0;
        set_bit((((9 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    }
    debugfs_create_file_full(((b"acd_calibrate\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (acd_cal_fops))) as *const file_operations));
    gen7_coresight_init(adreno_dev);
    (*(device)).snapshot_ctxt_record_size = (((if ((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0 { (114688 as i32) } else { (98304 as i32) })) as u64);
    return (0 as i32);
}

// source line 1865
unsafe extern "C" fn _get_pipeid(mut groupid: u32) -> u32 {
    match ((groupid) as i128) {
        45 | 47 | 51 | 52 | 53 | 54 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 | 5 | 6 | 7 | 25 | 4 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_perfcounter_remove(mut adreno_dev: *mut adreno_device, mut reg: *mut adreno_perfcount_register, mut groupid: u32) -> i32 {
    let mut counters: *const adreno_perfcounters = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters);
    let mut gen7_dev: *mut gen7_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_device);
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lock: *mut cpu_gpu_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_gpu_lock);
    let mut remove_counter: bool = false;
    let mut offset: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut last_offset: i32 = 0 as i32;
    let mut second_last_offset: i32 = 0 as i32;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut pipe: u32 = 0 as u32;
    let mut perfcntr_list_len: u16 = 0 as u16;
    '__lbl_disable_perfcounter: {
        counters = (*((*(adreno_dev)).gpucore)).perfcounters;
        gen7_dev = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_device) };
        ptr = (*((*(adreno_dev)).pwrup_reglist)).hostptr;
        lock = ((ptr) as *mut cpu_gpu_lock);
        remove_counter = ((0 as i32)) != 0;
        offset = ((((((((((cpu_gpu_lock::__fld_get_ifpc_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_add(((cpu_gpu_lock::__fld_get_preemption_list_len(((lock) as *const cpu_gpu_lock))) as i32)))).wrapping_mul((2 as i32)))).wrapping_add((((((*(gen7_dev)).ext_pwrup_list_len) as i32)).wrapping_mul((3 as i32)))))) as u32);
        data = (((((ptr) as *mut u8).wrapping_offset(((16u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
        pipe = (({ {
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
((((((_get_pipeid(groupid)) as u64)) << (((12 as i32)) as u32))) & ((12288 as u64))) } }) as u32);
        perfcntr_list_len = ((((((cpu_gpu_lock::__fld_get_dynamic_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_sub((((*(gen7_dev)).ext_pwrup_list_len) as i32)))) as u16);
        if (adreno_is_gen7_no_cb_family(adreno_dev)) != 0 {
            pipe = (0 as u32);
        }
        if (!((perfcntr_list_len) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        group = (((((*(counters)).groups).wrapping_offset((groupid) as isize))) as *const adreno_perfcount_group);
        if (!(((((*(group)).flags) & ((2 as u64)))) != 0)) {
            if ((((perfcntr_list_len) as i32)) != ((1 as i32))) {
                return (0 as i32);
            }
            if (kgsl_hwlock(lock)) != 0 {
                kgsl_hwunlock(lock);
                return ((16 as i32)).wrapping_neg();
            }
            break '__lbl_disable_perfcounter;
        }
        second_last_offset = ((((offset).wrapping_add(((((((((cpu_gpu_lock::__fld_get_dynamic_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_sub((2 as i32)))).wrapping_mul((3 as i32)))) as u32)))) as i32);
        last_offset = ((second_last_offset).wrapping_add((3 as i32)));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((cpu_gpu_lock::__fld_get_dynamic_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_1; }
                if (((((*(data).wrapping_offset((((offset).wrapping_add((((1 as i32)) as u32)))) as isize))) == ((*(reg)).select))) && ((((*(data).wrapping_offset((offset) as isize))) == (pipe)))) {
                    remove_counter = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
                { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u32)); offset = __nv; __nv };
            }
        }
        if (!(remove_counter)) {
            return ((2 as i32)).wrapping_neg();
        }
        if (kgsl_hwlock(lock)) != 0 {
            kgsl_hwunlock(lock);
            return ((16 as i32)).wrapping_neg();
        }
        if ((offset) != (((second_last_offset) as u32))) {
            memcpy(((((((data).wrapping_offset((offset) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((data).wrapping_offset((second_last_offset) as isize))) as *mut u32)) as *const core::ffi::c_void), (12 as u64));
        }
        memcpy(((((((data).wrapping_offset((second_last_offset) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((data).wrapping_offset((last_offset) as isize))) as *mut u32)) as *const core::ffi::c_void), (12 as u64));
        memset(((((((data).wrapping_offset((last_offset) as isize))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (12 as u64));
        { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_dynamic_list_len(__bp as *const cpu_gpu_lock); let __nv = (__old).wrapping_sub(1); cpu_gpu_lock::__fld_set_dynamic_list_len(__bp, __nv); __old };
    } // label: disable_perfcounter
    if ((((((perfcntr_list_len) as i32)) == ((1 as i32)))) && ((!(((*(adreno_dev)).no_restore_count) != 0)))) {
        memset(((((((data).wrapping_offset((offset) as isize))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (12 as u64));
        cpu_gpu_lock::__fld_set_dynamic_list_len(((lock) as *mut cpu_gpu_lock), (*(gen7_dev)).ext_pwrup_list_len);
    }
    kgsl_hwunlock(lock);
    return (0 as i32);
    0 as i32
}

// source line 1984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen7_perfcounter_update(mut adreno_dev: *mut adreno_device, mut reg: *mut adreno_perfcount_register, mut update_reg: bool, mut pipe: u32, mut flags: u64) -> i32 {
    let mut gen7_dev: *mut gen7_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen7_device);
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lock: *mut cpu_gpu_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_gpu_lock);
    let mut offset: u32 = 0 as u32;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut reglist_size_dwords: u64 = 0 as u64;
    let mut lock_size_dwords: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut perfcntr_list_len: u16 = 0 as u16;
    let mut select_reg_present: bool = false;
    let mut pending_triplets: u32 = 0 as u32;
    '__lbl_update: {
        gen7_dev = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen7_device) };
        ptr = (*((*(adreno_dev)).pwrup_reglist)).hostptr;
        lock = ((ptr) as *mut cpu_gpu_lock);
        offset = ((((((((((cpu_gpu_lock::__fld_get_ifpc_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_add(((cpu_gpu_lock::__fld_get_preemption_list_len(((lock) as *const cpu_gpu_lock))) as i32)))).wrapping_mul((2 as i32)))).wrapping_add((((((*(gen7_dev)).ext_pwrup_list_len) as i32)).wrapping_mul((3 as i32)))))) as u32);
        data = (((((ptr) as *mut u8).wrapping_offset(((16u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
        reglist_size_dwords = { let __a: u64 = (*((*(adreno_dev)).pwrup_reglist)).size; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        lock_size_dwords = (4 as u64);
        perfcntr_list_len = ((((((cpu_gpu_lock::__fld_get_dynamic_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_sub((((*(gen7_dev)).ext_pwrup_list_len) as i32)))) as u16);
        select_reg_present = ((0 as i32)) != 0;
        pending_triplets = (((1 as i32)) as u32);
        if (((flags) & ((2 as u64)))) != 0 {
            { let __old = pending_triplets; let __nv = (__old).wrapping_add(1); pending_triplets = __nv; __old };
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((perfcntr_list_len) as i32)))) { break '__kf_loop_1; }
                    if (((((*(data).wrapping_offset((((offset).wrapping_add((((1 as i32)) as u32)))) as isize))) == ((*(reg)).select))) && ((((*(data).wrapping_offset((offset) as isize))) == (pipe)))) {
                        select_reg_present = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                    if (((*(data).wrapping_offset((((offset).wrapping_add((((1 as i32)) as u32)))) as isize))) == ((((1280 as i32)) as u32))) {
                        break '__kf_loop_1;
                    }
                    { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u32)); offset = __nv; __nv };
                }
            }
        } else {
            if (perfcntr_list_len) != 0 {
                break '__lbl_update;
            }
        }
        if (((!(select_reg_present))) && (((((((((offset).wrapping_add(((pending_triplets).wrapping_mul((((3 as i32)) as u32)))))) as u64)).wrapping_add(lock_size_dwords))) >= (reglist_size_dwords)))) {
            return ((28 as i32)).wrapping_neg();
        }
        if (kgsl_hwlock(lock)) != 0 {
            kgsl_hwunlock(lock);
            return ((16 as i32)).wrapping_neg();
        }
        if select_reg_present {
            (*(data).wrapping_offset((((offset).wrapping_add((((2 as i32)) as u32)))) as isize)) = (*(reg)).countable;
            kgsl_hwunlock(lock);
            break '__lbl_update;
        }
        if (!((perfcntr_list_len) != 0)) {
            cpu_gpu_lock::__fld_set_dynamic_list_len(((lock) as *mut cpu_gpu_lock), (((((((*(gen7_dev)).ext_pwrup_list_len) as i32)).wrapping_add((1 as i32)))) as u16));
        }
        if (((flags) & ((2 as u64)))) != 0 {
            (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = pipe;
            (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (*(reg)).select;
            (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (*(reg)).countable;
            { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_dynamic_list_len(__bp as *const cpu_gpu_lock); let __nv = (__old).wrapping_add(1); cpu_gpu_lock::__fld_set_dynamic_list_len(__bp, __nv); __old };
        }
        (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (0 as u32);
        (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (((1280 as i32)) as u32);
        (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (((1 as i32)) as u32);
        kgsl_hwunlock(lock);
    } // label: update
    if update_reg {
        kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (*(reg)).select, (*(reg)).countable);
    }
    return (0 as i32);
    0 as i32
}

// source line 2070
unsafe extern "C" fn gen7_9_0_read_alwayson(mut adreno_dev: *mut adreno_device) -> u64 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut lo: u32 = (0 as u32);
    let mut hi: u32 = (0 as u32);
    let mut tmp: u32 = (0 as u32);
    gmu_core_regread(device, (((129153 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    gmu_core_regread(device, (((129152 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
    gmu_core_regread(device, (((129153 as i32)) as u32), (((&raw mut (tmp))) as *mut u32));
    if ((hi) != (tmp)) {
        gmu_core_regread(device, (((129152 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
        hi = tmp;
    }
    return ((((((hi) as u64)) << (((32 as i32)) as u32))) | (((lo) as u64)));
}

// source line 2091
unsafe extern "C" fn gen7_read_alwayson(mut adreno_dev: *mut adreno_device) -> u64 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut lo: u32 = (0 as u32);
    let mut hi: u32 = (0 as u32);
    let mut tmp: u32 = (0 as u32);
    gmu_core_regread(device, (((129161 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    gmu_core_regread(device, (((129160 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
    gmu_core_regread(device, (((129161 as i32)) as u32), (((&raw mut (tmp))) as *mut u32));
    if ((hi) != (tmp)) {
        gmu_core_regread(device, (((129160 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
        hi = tmp;
    }
    return ((((((hi) as u64)) << (((32 as i32)) as u32))) | (((lo) as u64)));
}

// source line 2112
unsafe extern "C" fn gen7_9_0_lpac_store(mut adreno_dev: *mut adreno_device, mut enable: bool) -> i32 {
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((((((*(adreno_dev)).feature_fuse) as u64)) & ((2 as u64)))) != 0))) || ((((((*(adreno_dev)).lpac_enabled) as i32)) == (((enable) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).lpac_enabled)) as *mut bool), enable);
}

// source line 2126
unsafe extern "C" fn gen7_lpac_store(mut adreno_dev: *mut adreno_device, mut enable: bool) -> i32 {
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(adreno_dev)).lpac_enabled) as i32)) == (((enable) as i32))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).lpac_enabled)) as *mut bool), enable);
}

// source line 2139
unsafe extern "C" fn gen7_remove(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen7_gmu_device = to_gen7_gmu(adreno_dev);
    if (((((adreno_preemption_feature_set(adreno_dev)) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        timer_delete((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
    }
}

// source line 2149
unsafe extern "C" fn gen7_read_bus_stats(mut device: *mut kgsl_device, mut stats: *mut kgsl_power_stats, mut busy: *mut adreno_busy_data) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ram_cycles: u64 = 0 as u64;
    let mut starved_ram: u64 = 0 as u64;
    ram_cycles = ((counter_delta(device, (*(adreno_dev)).ram_cycles_lo, (((&raw mut (*(busy)).bif_ram_cycles)) as *mut u32))) as u64);
    starved_ram = ((counter_delta(device, (*(adreno_dev)).starved_ram_lo, (((&raw mut (*(busy)).bif_starved_ram)) as *mut u32))) as u64);
    { let __old = ram_cycles; let __nv = __old.wrapping_add(((counter_delta(device, (*(adreno_dev)).ram_cycles_lo_ch1_read, (((&raw mut (*(busy)).bif_ram_cycles_read_ch1)) as *mut u32))) as u64)); ram_cycles = __nv; __nv };
    { let __old = ram_cycles; let __nv = __old.wrapping_add(((counter_delta(device, (*(adreno_dev)).ram_cycles_lo_ch0_write, (((&raw mut (*(busy)).bif_ram_cycles_write_ch0)) as *mut u32))) as u64)); ram_cycles = __nv; __nv };
    { let __old = ram_cycles; let __nv = __old.wrapping_add(((counter_delta(device, (*(adreno_dev)).ram_cycles_lo_ch1_write, (((&raw mut (*(busy)).bif_ram_cycles_write_ch1)) as *mut u32))) as u64)); ram_cycles = __nv; __nv };
    { let __old = starved_ram; let __nv = __old.wrapping_add(((counter_delta(device, (*(adreno_dev)).starved_ram_lo_ch1, (((&raw mut (*(busy)).bif_starved_ram_ch1)) as *mut u32))) as u64)); starved_ram = __nv; __nv };
    (*(stats)).ram_time = ram_cycles;
    (*(stats)).ram_wait = starved_ram;
}

// source line 2182
unsafe extern "C" fn gen7_power_stats(mut adreno_dev: *mut adreno_device, mut stats: *mut kgsl_power_stats) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut busy: *mut adreno_busy_data = (((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data);
    let mut gpu_busy: u64 = ((counter_delta(device, (((129092 as i32)) as u32), (((&raw mut (*(busy)).gpu_busy)) as *mut u32))) as u64);
    (*(stats)).busy_time = ((gpu_busy).wrapping_mul((((10 as i32)) as u64)));
    { let mut __base: u32 = (((192 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = (*(stats)).busy_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
(*(stats)).busy_time = { let __a: u64 = (*(stats)).busy_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    if ((((*((*(adreno_dev)).gpucore)).features) & ((64 as u64)))) != 0 {
        let mut ifpc: u32 = counter_delta(device, (((129100 as i32)) as u32), (((&raw mut (*(busy)).num_ifpc)) as *mut u32));
        { let __lp = ((&raw mut (*(adreno_dev)).ifpc_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(ifpc); *__lp = __nv; __nv };
        if ((ifpc) > ((0 as u32))) {
            trace_adreno_ifpc_count((*(adreno_dev)).ifpc_count);
        }
    }
    if ((*(device)).pwrctrl).bus_control {
        gen7_read_bus_stats(device, stats, busy);
    }
    if (*(adreno_dev)).bcl_enabled {
        let mut a: u32 = 0 as u32;
        let mut b: u32 = 0 as u32;
        let mut c: u32 = 0 as u32;
        a = counter_delta(device, (((129094 as i32)) as u32), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
        b = counter_delta(device, (((129096 as i32)) as u32), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
        c = counter_delta(device, (((129098 as i32)) as u32), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32));
        if (((((a) != 0) || ((b) != 0))) || ((c) != 0)) {
            trace_kgsl_bcl_clock_throttling(((a) as i32), ((b) as i32), ((c) as i32));
        }
        if (adreno_is_gen7_2_x_family(adreno_dev)) != 0 {
            let mut bcl_throttle: u32 = counter_delta(device, (((129102 as i32)) as u32), (((&raw mut (*(busy)).bcl_throttle)) as *mut u32));
            { let __lp = ((&raw mut (*(adreno_dev)).bcl_throttle_time_us)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add({ let __a: u32 = ((bcl_throttle).wrapping_mul((((10 as i32)) as u32))); let __b: u32 = (((192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); *__lp = __nv; __nv };
        }
    }
}

// source line 2236
unsafe extern "C" fn gen7_set_isdb_breakpoint_registers(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        if (((((((!((*(device)).set_isdb_breakpoint))) || (((((((*((*(device)).ftbl)).is_hwcg_on).unwrap_unchecked())(device)) as i32)) != 0))) || ((((*(device)).qdss_gfx_virt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) || ((!((*(device)).force_panic)))) {
            return;
        }
        clk = clk_get((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((b"apb_pclk\0".as_ptr()) as *const u8));
        if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unable to get QDSS clock\n\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        ret = clk_prepare_enable(clk);
        if (ret) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"QDSS Clock enable error: %d\n\0".as_ptr()) as *const u8), ret);
 };
            clk_put(clk);
            break '__lbl_err;
        }
        isdb_write((*(device)).qdss_gfx_virt, (0 as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((4096 as i32)) as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((8192 as i32)) as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((12288 as i32)) as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((16384 as i32)) as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((20480 as i32)) as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((24576 as i32)) as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((28672 as i32)) as u32));
        if (adreno_is_gen7_2_x_family(adreno_dev)) != 0 {
            isdb_write((*(device)).qdss_gfx_virt, (((32768 as i32)) as u32));
            isdb_write((*(device)).qdss_gfx_virt, (((36864 as i32)) as u32));
            isdb_write((*(device)).qdss_gfx_virt, (((40960 as i32)) as u32));
            isdb_write((*(device)).qdss_gfx_virt, (((45056 as i32)) as u32));
        }
        clk_disable_unprepare(clk);
        clk_put(clk);
        return;
    } // label: err
    (*(device)).force_panic = ((0 as i32)) != 0;
}

// source line 2289
unsafe extern "C" fn gen7_swfuse_irqctrl(mut adreno_dev: *mut adreno_device, mut state: bool) {
    if (adreno_is_gen7_9_x(adreno_dev)) != 0 {
        kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((705 as i32)) as u32), (((if (((state) as i32)) != 0 { (7 as i32) } else { (0 as i32) })) as u32));
    }
}

// source line 2296
unsafe extern "C" fn gen7_lpac_fault_header(mut adreno_dev: *mut adreno_device, mut drawobj_lpac: *mut kgsl_drawobj) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut drawctxt_lpac: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut status: u32 = 0 as u32;
    let mut lpac_rptr: u32 = 0 as u32;
    let mut lpac_wptr: u32 = 0 as u32;
    let mut lpac_ib1sz: u32 = 0 as u32;
    let mut lpac_ib2sz: u32 = 0 as u32;
    let mut lpac_ib1base: u64 = 0 as u64;
    let mut lpac_ib2base: u64 = 0 as u64;
    let mut gx_on: bool = false;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        status = (0 as u32);
        lpac_rptr = (0 as u32);
        lpac_wptr = (0 as u32);
        lpac_ib1sz = (0 as u32);
        lpac_ib2sz = (0 as u32);
        lpac_ib1base = (0 as u64);
        lpac_ib2base = (0 as u64);
        gx_on = adreno_gx_is_on(adreno_dev);
        drawctxt_lpac = { {
}
((((((((*(drawobj_lpac)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        (*((*(drawobj_lpac)).context)).last_faulted_cmd_ts = (*(drawobj_lpac)).timestamp;
        { let __lp = ((&raw mut (*((*(drawobj_lpac)).context)).total_fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: LPAC ctx %d ctx_type %s ts %d dispatch_queue=%d\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj_lpac)).context).is_null()) && (!((*((*(drawobj_lpac)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj_lpac)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj_lpac)).context)).proc_priv)).pid), (*((*(drawobj_lpac)).context)).id, kgsl_context_type((((*(drawctxt_lpac)).r#type) as i32)), (*(drawobj_lpac)).timestamp, (*((*(drawobj_lpac)).context)).gmu_dispatch_queue);
 };
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: lpac cmdline: %s\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj_lpac)).context).is_null()) && (!((*((*(drawobj_lpac)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj_lpac)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj_lpac)).context)).proc_priv)).pid), (*(((*(drawctxt_lpac)).base).proc_priv)).cmdline);
 };
        if (!(gx_on)) {
            break '__lbl_done;
        }
        kgsl_regread(device, (((528 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        kgsl_regread(device, (((2822 as i32)) as u32), (((&raw mut (lpac_rptr))) as *mut u32));
        kgsl_regread(device, (((2823 as i32)) as u32), (((&raw mut (lpac_wptr))) as *mut u32));
        kgsl_regread64(device, (((2829 as i32)) as u32), (((2830 as i32)) as u32), (((&raw mut (lpac_ib1base))) as *mut u64));
        kgsl_regread(device, (((2831 as i32)) as u32), (((&raw mut (lpac_ib1sz))) as *mut u32));
        kgsl_regread64(device, (((2832 as i32)) as u32), (((2833 as i32)) as u32), (((&raw mut (lpac_ib2base))) as *mut u64));
        kgsl_regread(device, (((2834 as i32)) as u32), (((&raw mut (lpac_ib2sz))) as *mut u32));
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: LPAC: status %8.8X rb %4.4x/%4.4x ib1 %16.16llX/%4.4x ib2 %16.16llX/%4.4x\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj_lpac)).context).is_null()) && (!((*((*(drawobj_lpac)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj_lpac)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj_lpac)).context)).proc_priv)).pid), status, lpac_rptr, lpac_wptr, lpac_ib1base, lpac_ib1sz, lpac_ib2base, lpac_ib2sz);
 };
    } // label: done
    trace_adreno_gpu_fault((*((*(drawobj_lpac)).context)).id, (*(drawobj_lpac)).timestamp, status, lpac_rptr, lpac_wptr, lpac_ib1base, lpac_ib1sz, lpac_ib2base, lpac_ib2sz, ((adreno_get_level((*(drawobj_lpac)).context)) as i32));
}

