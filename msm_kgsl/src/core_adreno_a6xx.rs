// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a6xx
// Source: qcom/opensource/graphics-kernel/adreno_a6xx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t26_trace_adreno_ifpc_count"]
    fn trace_adreno_ifpc_count(ifpc_count: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t26_trace_kgsl_a5xx_irq_status"]
    fn trace_kgsl_a5xx_irq_status(adreno_dev: *mut adreno_device, status: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t26_trace_kgsl_bcl_clock_throttling"]
    fn trace_kgsl_bcl_clock_throttling(crc_25pct: i32, crc_58pct: i32, crc_75pct: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t26_trace_kgsl_clock_throttling"]
    fn trace_kgsl_clock_throttling(idle_10pct: i32, crc_50pct: i32, crc_more50pct: i32, crc_less50pct: i32, adj: i64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut a6xx_pwrup_reglist: [u32; 30] = unsafe { { let mut __init: [u32; 30] = core::mem::zeroed();
__init[0] = (((3073 as i32)) as u32);
__init[1] = (((34305 as i32)) as u32);
__init[2] = (((36357 as i32)) as u32);
__init[3] = (((40449 as i32)) as u32);
__init[4] = (((48645 as i32)) as u32);
__init[5] = (((42497 as i32)) as u32);
__init[6] = (((38401 as i32)) as u32);
__init[7] = (((3584 as i32)) as u32);
__init[8] = (((44545 as i32)) as u32);
__init[9] = (((46593 as i32)) as u32);
__init[10] = (((3589 as i32)) as u32);
__init[11] = (((3590 as i32)) as u32);
__init[12] = (((3593 as i32)) as u32);
__init[13] = (((3594 as i32)) as u32);
__init[14] = (((3591 as i32)) as u32);
__init[15] = (((3592 as i32)) as u32);
__init[16] = (((3595 as i32)) as u32);
__init[17] = (((3596 as i32)) as u32);
__init[18] = (((3597 as i32)) as u32);
__init[19] = (((3598 as i32)) as u32);
__init[20] = (((3608 as i32)) as u32);
__init[21] = (((3607 as i32)) as u32);
__init[22] = (((3585 as i32)) as u32);
__init[23] = (((36360 as i32)) as u32);
__init[24] = (((46596 as i32)) as u32);
__init[25] = (((44546 as i32)) as u32);
__init[26] = (((40448 as i32)) as u32);
__init[27] = (((36432 as i32)) as u32);
__init[28] = (((3642 as i32)) as u32);
__init[29] = (((3609 as i32)) as u32);
__init } };
    pub static mut a6xx_ifpc_pwrup_reglist: [u32; 36] = unsafe { { let mut __init: [u32; 36] = core::mem::zeroed();
__init[0] = (((2113 as i32)) as u32);
__init[1] = (((2115 as i32)) as u32);
__init[2] = (((2127 as i32)) as u32);
__init[3] = (((2128 as i32)) as u32);
__init[4] = (((2129 as i32)) as u32);
__init[5] = (((2130 as i32)) as u32);
__init[6] = (((2131 as i32)) as u32);
__init[7] = (((2132 as i32)) as u32);
__init[8] = (((2133 as i32)) as u32);
__init[9] = (((2134 as i32)) as u32);
__init[10] = (((2135 as i32)) as u32);
__init[11] = (((2136 as i32)) as u32);
__init[12] = (((2137 as i32)) as u32);
__init[13] = (((2138 as i32)) as u32);
__init[14] = (((2139 as i32)) as u32);
__init[15] = (((2140 as i32)) as u32);
__init[16] = (((2141 as i32)) as u32);
__init[17] = (((2142 as i32)) as u32);
__init[18] = (((2143 as i32)) as u32);
__init[19] = (((2144 as i32)) as u32);
__init[20] = (((2145 as i32)) as u32);
__init[21] = (((2146 as i32)) as u32);
__init[22] = (((2147 as i32)) as u32);
__init[23] = (((2148 as i32)) as u32);
__init[24] = (((2149 as i32)) as u32);
__init[25] = (((2150 as i32)) as u32);
__init[26] = (((2151 as i32)) as u32);
__init[27] = (((2152 as i32)) as u32);
__init[28] = (((2153 as i32)) as u32);
__init[29] = (((2154 as i32)) as u32);
__init[30] = (((2155 as i32)) as u32);
__init[31] = (((2156 as i32)) as u32);
__init[32] = (((2157 as i32)) as u32);
__init[33] = (((2158 as i32)) as u32);
__init[34] = (((2159 as i32)) as u32);
__init[35] = (((2445 as i32)) as u32);
__init } };
    pub static mut a650_ifpc_pwrup_reglist: [u32; 16] = unsafe { { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (((2160 as i32)) as u32);
__init[1] = (((2161 as i32)) as u32);
__init[2] = (((2162 as i32)) as u32);
__init[3] = (((2163 as i32)) as u32);
__init[4] = (((2164 as i32)) as u32);
__init[5] = (((2165 as i32)) as u32);
__init[6] = (((2166 as i32)) as u32);
__init[7] = (((2167 as i32)) as u32);
__init[8] = (((2168 as i32)) as u32);
__init[9] = (((2169 as i32)) as u32);
__init[10] = (((2170 as i32)) as u32);
__init[11] = (((2171 as i32)) as u32);
__init[12] = (((2172 as i32)) as u32);
__init[13] = (((2173 as i32)) as u32);
__init[14] = (((2174 as i32)) as u32);
__init[15] = (((2175 as i32)) as u32);
__init } };
    pub static mut a650_pwrup_reglist: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((46600 as i32)) as u32);
__init[1] = (((46601 as i32)) as u32);
__init[2] = (((46602 as i32)) as u32);
__init[3] = (((46603 as i32)) as u32);
__init[4] = (((46604 as i32)) as u32);
__init[5] = (((3644 as i32)) as u32);
__init } };
    pub static mut a615_pwrup_reglist: [u32; 1] = unsafe { { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((3642 as i32)) as u32);
__init } };
    pub static mut uche_client: [[*const u8; 3]; 7] = unsafe { { let mut __init: [[*const u8; 3]; 7] = core::mem::zeroed();
__init[0][0] = ((b"SP | VSC | VPC | HLSQ | PC | LRZ\0".as_ptr()) as *const u8);
__init[0][1] = ((b"TP\0".as_ptr()) as *const u8);
__init[0][2] = ((b"VFD\0".as_ptr()) as *const u8);
__init[1][0] = ((b"VSC | VPC | HLSQ | PC | LRZ\0".as_ptr()) as *const u8);
__init[1][1] = ((b"TP | VFD\0".as_ptr()) as *const u8);
__init[1][2] = ((b"SP\0".as_ptr()) as *const u8);
__init[2][0] = ((b"SP | VPC | HLSQ | PC | LRZ\0".as_ptr()) as *const u8);
__init[2][1] = ((b"TP | VFD\0".as_ptr()) as *const u8);
__init[2][2] = ((b"VSC\0".as_ptr()) as *const u8);
__init[3][0] = ((b"SP | VSC | HLSQ | PC | LRZ\0".as_ptr()) as *const u8);
__init[3][1] = ((b"TP | VFD\0".as_ptr()) as *const u8);
__init[3][2] = ((b"VPC\0".as_ptr()) as *const u8);
__init[4][0] = ((b"SP | VSC | VPC | PC | LRZ\0".as_ptr()) as *const u8);
__init[4][1] = ((b"TP | VFD\0".as_ptr()) as *const u8);
__init[4][2] = ((b"HLSQ\0".as_ptr()) as *const u8);
__init[5][0] = ((b"SP | VSC | VPC | HLSQ | LRZ\0".as_ptr()) as *const u8);
__init[5][1] = ((b"TP | VFD\0".as_ptr()) as *const u8);
__init[5][2] = ((b"PC\0".as_ptr()) as *const u8);
__init[6][0] = ((b"SP | VSC | VPC | HLSQ | PC\0".as_ptr()) as *const u8);
__init[6][1] = ((b"TP | VFD\0".as_ptr()) as *const u8);
__init[6][2] = ((b"LRZ\0".as_ptr()) as *const u8);
__init } };
    pub static mut uche_client_a660: [*const u8; 8] = unsafe { { let mut __init: [*const u8; 8] = core::mem::zeroed();
__init[0] = ((b"VFD\0".as_ptr()) as *const u8);
__init[1] = ((b"SP\0".as_ptr()) as *const u8);
__init[2] = ((b"VSC\0".as_ptr()) as *const u8);
__init[3] = ((b"VPC\0".as_ptr()) as *const u8);
__init[4] = ((b"HLSQ\0".as_ptr()) as *const u8);
__init[5] = ((b"PC\0".as_ptr()) as *const u8);
__init[6] = ((b"LRZ\0".as_ptr()) as *const u8);
__init[7] = ((b"TP\0".as_ptr()) as *const u8);
__init } };
    pub static a6xx_irq_funcs: [adreno_irq_funcs; 32] = unsafe { { let mut __init: [adreno_irq_funcs; 32] = core::mem::zeroed();
__init[0].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[1].func = Some(a6xx_err_callback);
__init[2].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[3].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[4].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[5].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[6].func = Some(a6xx_err_callback);
__init[7].func = Some(a6xx_gpc_err_int_callback);
__init[8].func = Some(a6xx_preemption_callback);
__init[9].func = Some(a6xx_cp_hw_err_callback);
__init[10].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[11].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[12].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[13].func = Some(adreno_cp_callback);
__init[14].func = Some(adreno_cp_callback);
__init[15].func = Some(adreno_cp_callback);
__init[16].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[17].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[18].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[19].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[20].func = Some(a6xx_cp_callback);
__init[21].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[22].func = Some(a6xx_err_callback);
__init[23].func = Some(adreno_hang_int_callback);
__init[24].func = Some(a6xx_err_callback);
__init[25].func = Some(a6xx_err_callback);
__init[26].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[27].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[28].func = Some(a6xx_err_callback);
__init[29].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[30].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[31].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init } };
    pub static mut a6xx_register_offsets: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((2048 as i32)) as u32);
__init[1] = (((2049 as i32)) as u32);
__init[4] = (((2054 as i32)) as u32);
__init[5] = (((2055 as i32)) as u32);
__init[7] = (((2050 as i32)) as u32);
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
    pub static adreno_a6xx_gpudev: adreno_gpudev = unsafe { { let mut __init: adreno_gpudev = core::mem::zeroed();
__init.reg_offsets = (((&raw mut (a6xx_register_offsets))) as *mut u32);
__init.probe = Some(a6xx_probe);
__init.start = Some(a6xx_nogmu_start);
__init.snapshot = Some(a6xx_snapshot);
__init.init = Some(a6xx_nogmu_init);
__init.irq_handler = Some(a6xx_irq_handler);
__init.rb_start = Some(a6xx_rb_start);
__init.regulator_disable = Some(a6xx_prepare_for_regulator_disable);
__init.gpu_keepalive = Some(a6xx_gpu_keepalive);
__init.hw_isidle = Some(a6xx_hw_isidle);
__init.iommu_fault_block = Some(a6xx_iommu_fault_block);
__init.reset = Some(a6xx_reset);
__init.preemption_schedule = Some(a6xx_preemption_schedule);
__init.read_alwayson = Some(a6xx_read_alwayson);
__init.power_ops = (((&raw const (adreno_power_operations))) as *const adreno_power_ops);
__init.clear_pending_transactions = Some(a6xx_clear_pending_transactions);
__init.deassert_gbif_halt = Some(a6xx_deassert_gbif_halt);
__init.remove = Some(a6xx_remove);
__init.ringbuffer_submitcmd = Some(a6xx_ringbuffer_submitcmd);
__init.is_hw_collapsible = Some(adreno_isidle);
__init.power_stats = Some(a6xx_power_stats);
__init.add_to_va_minidump = Some(a6xx_dev_add_to_minidump);
__init.gx_is_on = Some(a6xx_gx_is_on);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_a6xx_hwsched_gpudev: a6xx_gpudev = unsafe { { let mut __init: a6xx_gpudev = core::mem::zeroed();
__init.base.reg_offsets = (((&raw mut (a6xx_register_offsets))) as *mut u32);
__init.base.probe = Some(a6xx_hwsched_probe);
__init.base.snapshot = Some(a6xx_hwsched_snapshot);
__init.base.irq_handler = Some(a6xx_hwsched_irq_handler);
__init.base.iommu_fault_block = Some(a6xx_iommu_fault_block);
__init.base.context_detach = Some(a6xx_hwsched_context_detach);
__init.base.read_alwayson = Some(a6xx_read_alwayson);
__init.base.reset = Some(a6xx_hwsched_reset_replay);
__init.base.power_ops = (((&raw const (a6xx_hwsched_power_ops))) as *const adreno_power_ops);
__init.base.power_stats = Some(a6xx_power_stats);
__init.base.hw_isidle = Some(a6xx_hw_isidle);
__init.base.add_to_va_minidump = Some(a6xx_hwsched_add_to_minidump);
__init.base.gx_is_on = Some(a6xx_gmu_gx_is_on);
__init.base.send_recurring_cmdobj = Some(a6xx_hwsched_send_recurring_cmdobj);
__init.base.set_isdb_breakpoint_registers = Some(a6xx_set_isdb_breakpoint_registers);
__init.hfi_probe = Some(a6xx_hwsched_hfi_probe);
__init.hfi_remove = Some(a6xx_hwsched_hfi_remove);
__init.handle_watchdog = Some(a6xx_hwsched_handle_watchdog);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_a6xx_gmu_gpudev: a6xx_gpudev = unsafe { { let mut __init: a6xx_gpudev = core::mem::zeroed();
__init.base.reg_offsets = (((&raw mut (a6xx_register_offsets))) as *mut u32);
__init.base.probe = Some(a6xx_gmu_device_probe);
__init.base.snapshot = Some(a6xx_gmu_snapshot);
__init.base.irq_handler = Some(a6xx_irq_handler);
__init.base.rb_start = Some(a6xx_rb_start);
__init.base.regulator_enable = Some(a6xx_sptprac_enable);
__init.base.regulator_disable = Some(a6xx_sptprac_disable);
__init.base.gpu_keepalive = Some(a6xx_gpu_keepalive);
__init.base.hw_isidle = Some(a6xx_hw_isidle);
__init.base.iommu_fault_block = Some(a6xx_iommu_fault_block);
__init.base.reset = Some(a6xx_gmu_reset);
__init.base.preemption_schedule = Some(a6xx_preemption_schedule);
__init.base.read_alwayson = Some(a6xx_read_alwayson);
__init.base.power_ops = (((&raw const (a6xx_gmu_power_ops))) as *const adreno_power_ops);
__init.base.remove = Some(a6xx_remove);
__init.base.ringbuffer_submitcmd = Some(a6xx_ringbuffer_submitcmd);
__init.base.power_stats = Some(a6xx_power_stats);
__init.base.add_to_va_minidump = Some(a6xx_gmu_add_to_minidump);
__init.base.gx_is_on = Some(a6xx_gmu_gx_is_on);
__init.base.set_isdb_breakpoint_registers = Some(a6xx_set_isdb_breakpoint_registers);
__init.hfi_probe = Some(a6xx_gmu_hfi_probe);
__init.handle_watchdog = Some(a6xx_gmu_handle_watchdog);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_a6xx_rgmu_gpudev: adreno_gpudev = unsafe { { let mut __init: adreno_gpudev = core::mem::zeroed();
__init.reg_offsets = (((&raw mut (a6xx_register_offsets))) as *mut u32);
__init.probe = Some(a6xx_rgmu_device_probe);
__init.snapshot = Some(a6xx_rgmu_snapshot);
__init.irq_handler = Some(a6xx_irq_handler);
__init.rb_start = Some(a6xx_rb_start);
__init.regulator_enable = Some(a6xx_sptprac_enable);
__init.regulator_disable = Some(a6xx_sptprac_disable);
__init.gpu_keepalive = Some(a6xx_gpu_keepalive);
__init.hw_isidle = Some(a6xx_hw_isidle);
__init.iommu_fault_block = Some(a6xx_iommu_fault_block);
__init.reset = Some(a6xx_rgmu_reset);
__init.preemption_schedule = Some(a6xx_preemption_schedule);
__init.read_alwayson = Some(a6xx_read_alwayson);
__init.power_ops = (((&raw const (a6xx_rgmu_power_ops))) as *const adreno_power_ops);
__init.remove = Some(a6xx_remove);
__init.ringbuffer_submitcmd = Some(a6xx_ringbuffer_submitcmd);
__init.power_stats = Some(a6xx_power_stats);
__init.add_to_va_minidump = Some(a6xx_rgmu_add_to_minidump);
__init.gx_is_on = Some(a6xx_rgmu_gx_is_on);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_a619_holi_gpudev: adreno_gpudev = unsafe { { let mut __init: adreno_gpudev = core::mem::zeroed();
__init.reg_offsets = (((&raw mut (a6xx_register_offsets))) as *mut u32);
__init.probe = Some(a6xx_probe);
__init.start = Some(a6xx_nogmu_start);
__init.snapshot = Some(a6xx_snapshot);
__init.init = Some(a6xx_nogmu_init);
__init.irq_handler = Some(a6xx_irq_handler);
__init.rb_start = Some(a6xx_rb_start);
__init.regulator_enable = Some(a619_holi_sptprac_enable);
__init.regulator_disable = Some(a619_holi_sptprac_disable);
__init.gpu_keepalive = Some(a6xx_gpu_keepalive);
__init.hw_isidle = Some(a619_holi_hw_isidle);
__init.iommu_fault_block = Some(a6xx_iommu_fault_block);
__init.reset = Some(a6xx_reset);
__init.preemption_schedule = Some(a6xx_preemption_schedule);
__init.read_alwayson = Some(a6xx_read_alwayson);
__init.power_ops = (((&raw const (adreno_power_operations))) as *const adreno_power_ops);
__init.clear_pending_transactions = Some(a6xx_clear_pending_transactions);
__init.deassert_gbif_halt = Some(a6xx_deassert_gbif_halt);
__init.remove = Some(a6xx_remove);
__init.ringbuffer_submitcmd = Some(a6xx_ringbuffer_submitcmd);
__init.is_hw_collapsible = Some(adreno_isidle);
__init.power_stats = Some(a6xx_power_stats);
__init.add_to_va_minidump = Some(a6xx_dev_add_to_minidump);
__init.gx_is_on = Some(a619_holi_gx_is_on);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_a630_gpudev: a6xx_gpudev = unsafe { { let mut __init: a6xx_gpudev = core::mem::zeroed();
__init.base.reg_offsets = (((&raw mut (a6xx_register_offsets))) as *mut u32);
__init.base.probe = Some(a6xx_gmu_device_probe);
__init.base.snapshot = Some(a6xx_gmu_snapshot);
__init.base.irq_handler = Some(a6xx_irq_handler);
__init.base.rb_start = Some(a6xx_rb_start);
__init.base.regulator_enable = Some(a6xx_sptprac_enable);
__init.base.regulator_disable = Some(a6xx_sptprac_disable);
__init.base.gpu_keepalive = Some(a6xx_gpu_keepalive);
__init.base.hw_isidle = Some(a6xx_hw_isidle);
__init.base.iommu_fault_block = Some(a6xx_iommu_fault_block);
__init.base.reset = Some(a6xx_gmu_reset);
__init.base.preemption_schedule = Some(a6xx_preemption_schedule);
__init.base.read_alwayson = Some(a6xx_read_alwayson);
__init.base.power_ops = (((&raw const (a630_gmu_power_ops))) as *const adreno_power_ops);
__init.base.remove = Some(a6xx_remove);
__init.base.ringbuffer_submitcmd = Some(a6xx_ringbuffer_submitcmd);
__init.base.power_stats = Some(a6xx_power_stats);
__init.base.add_to_va_minidump = Some(a6xx_gmu_add_to_minidump);
__init.base.gx_is_on = Some(a6xx_gmu_gx_is_on);
__init.hfi_probe = Some(a6xx_gmu_hfi_probe);
__init.handle_watchdog = Some(a6xx_gmu_handle_watchdog);
__init } };
}
use __globals::a6xx_pwrup_reglist;
use __globals::a6xx_ifpc_pwrup_reglist;
use __globals::a650_ifpc_pwrup_reglist;
use __globals::a650_pwrup_reglist;
use __globals::a615_pwrup_reglist;
use __globals::uche_client;
use __globals::uche_client_a660;
use __globals::a6xx_irq_funcs;
use __globals::a6xx_register_offsets;
pub use __globals::adreno_a6xx_gpudev;
pub use __globals::adreno_a6xx_hwsched_gpudev;
pub use __globals::adreno_a6xx_gmu_gpudev;
pub use __globals::adreno_a6xx_rgmu_gpudev;
pub use __globals::adreno_a619_holi_gpudev;
pub use __globals::adreno_a630_gpudev;

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_fenced_write(mut adreno_dev: *mut adreno_device, mut offset: u32, mut value: u32, mut mask: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ts1: u64 = 0 as u64;
    let mut ts2: u64 = 0 as u64;
    kgsl_regwrite(device, offset, value);
    if (!(gmu_core_isenabled(device))) {
        return (0 as i32);
    }
    ts1 = a6xx_read_alwayson(adreno_dev);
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
            kgsl_regread(device, (((146195 as i32)) as u32), (((&raw mut (status))) as *mut u32));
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
        ts2 = a6xx_read_alwayson(adreno_dev);
        { {
}
_dev_err(((((*(adreno_dev)).dev).dev) as *const device), ((b"Timed out waiting %d usecs to write fenced register 0x%x, timestamps: %llx %llx\n\0".as_ptr()) as *const u8), ((i).wrapping_mul((((10 as i32)) as u32))), offset, ts1, ts2);
 };
        return ((110 as i32)).wrapping_neg();
    }
    { {
}
_dev_err(((((*(adreno_dev)).dev).dev) as *const device), ((b"Waited %d usecs to write fenced register 0x%x\n\0".as_ptr()) as *const u8), ((i).wrapping_mul((((10 as i32)) as u32))), offset);
 };
    return (0 as i32);
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut freq: u64 = (*(a6xx_core)).gmu_hub_clk_freq;
    (*(adreno_dev)).highest_bank_bit = (*(a6xx_core)).highest_bank_bit;
    (*(adreno_dev)).gmu_hub_clk_freq = (if (freq) != 0 { freq } else { (((150000000 as i32)) as u64) });
    (*(adreno_dev)).cooperative_reset = ((((*((*(adreno_dev)).gpucore)).features) & ((512 as u64)))) != 0;
    if ((of_fdt_get_ddrtype()) == ((7 as i32))) {
        if (((((((adreno_is_a660_shima(adreno_dev)) != 0) || ((adreno_is_a635(adreno_dev)) != 0))) || ((adreno_is_a662(adreno_dev)) != 0))) || ((adreno_is_gen6_3_26_0(adreno_dev)) != 0)) {
            (*(adreno_dev)).highest_bank_bit = (((14 as i32)) as u32);
        } else {
            if (((adreno_is_a650(adreno_dev)) != 0) || ((adreno_is_a660(adreno_dev)) != 0)) {
                (*(adreno_dev)).highest_bank_bit = (((15 as i32)) as u32);
            }
        }
    }
    a6xx_crashdump_init(adreno_dev);
    return adreno_allocate_global((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((&raw mut (*(adreno_dev)).pwrup_reglist)) as *mut *mut kgsl_memdesc), (4096 as u64), (0 as u32), (0 as u64), (((64 as u64)) as u32), ((b"powerup_register_list\0".as_ptr()) as *const u8));
}

// source line 219
unsafe extern "C" fn a6xx_nogmu_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = a6xx_ringbuffer_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_microcode_read(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_regmap_add_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*(device)).pdev, ((b"gmu_wrapper\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_regmap_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((ret) != 0) && (((ret) != (((19 as i32)).wrapping_neg())))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Couldn't map the GMU wrapper registers\n\0".as_ptr()) as *const u8));
 };
    }
    adreno_create_profile_buffer(adreno_dev);
    return a6xx_init(adreno_dev);
}

// source line 243
unsafe extern "C" fn a6xx_protect_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut regs: *const adreno_protected_regs = (*(a6xx_core)).protected_regs;
    let mut i: i32 = 0 as i32;
    kgsl_regwrite(device, (((2127 as i32)) as u32), (((11 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(regs).wrapping_offset((i) as isize))).reg) != 0) { break '__kf_loop_1; }
            let mut count: u32 = ((((*(regs).wrapping_offset((i) as isize))).end).wrapping_sub(((*(regs).wrapping_offset((i) as isize))).start));
            kgsl_regwrite(device, ((*(regs).wrapping_offset((i) as isize))).reg, ((((((((*(regs).wrapping_offset((i) as isize))).start) & ((((262143 as i32)) as u32)))) | (((((count) & ((((8191 as i32)) as u32)))) << (((18 as i32)) as u32))))) | (((((*(regs).wrapping_offset((i) as isize))).noaccess) << (((31 as i32)) as u32)))));
        }
    }
}

// source line 275
#[inline(always)]
unsafe extern "C" fn __get_rbbm_clock_cntl_on(mut adreno_dev: *mut adreno_device) -> u32 {
    if (adreno_is_a630(adreno_dev)) != 0 {
        return (2326309378 as u32);
    } else {
        if (((adreno_is_a612_family(adreno_dev)) != 0) || ((adreno_is_a610_family(adreno_dev)) != 0)) {
            return (2863180418 as u32);
        } else {
            if (adreno_is_a702(adreno_dev)) != 0 {
                return (2863311490 as u32);
            } else {
                return (2326309506 as u32);
            }
        }
    }
    0 as u32
}

// source line 288
#[inline(always)]
unsafe extern "C" fn __get_gmu_ao_cgc_mode_cntl(mut adreno_dev: *mut adreno_device) -> u32 {
    if (adreno_is_a612(adreno_dev)) != 0 {
        return (((34 as i32)) as u32);
    } else {
        if (adreno_is_a615_family(adreno_dev)) != 0 {
            return (((546 as i32)) as u32);
        } else {
            if (((adreno_is_a662(adreno_dev)) != 0) || ((adreno_is_a621(adreno_dev)) != 0)) {
                return (((131584 as i32)) as u32);
            } else {
                if (adreno_is_a660(adreno_dev)) != 0 {
                    return (((131072 as i32)) as u32);
                } else {
                    return (((131586 as i32)) as u32);
                }
            }
        }
    }
    0 as u32
}

// source line 304
#[inline(always)]
unsafe extern "C" fn __get_gmu_ao_cgc_delay_cntl(mut adreno_dev: *mut adreno_device) -> u32 {
    if (adreno_is_a612(adreno_dev)) != 0 {
        return (((17 as i32)) as u32);
    } else {
        if (adreno_is_a615_family(adreno_dev)) != 0 {
            return (((273 as i32)) as u32);
        } else {
            return (((65809 as i32)) as u32);
        }
    }
    0 as u32
}

// source line 315
#[inline(always)]
unsafe extern "C" fn __get_gmu_ao_cgc_hyst_cntl(mut adreno_dev: *mut adreno_device) -> u32 {
    if (adreno_is_a612(adreno_dev)) != 0 {
        return (((85 as i32)) as u32);
    } else {
        if (adreno_is_a615_family(adreno_dev)) != 0 {
            return (((1365 as i32)) as u32);
        } else {
            return (((21845 as i32)) as u32);
        }
    }
    0 as u32
}

// source line 325
unsafe extern "C" fn __get_gmu_wfi_config(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut rev: u32 = (*((*(adreno_dev)).gpucore)).gpurev;
    if ((((((rev) == ((((620 as i32)) as u32)))) || ((adreno_is_a640(adreno_dev)) != 0))) || ((adreno_is_a650(adreno_dev)) != 0)) {
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 336
unsafe extern "C" fn set_holi_sptprac_clock(mut device: *mut kgsl_device, mut enable: bool) {
    let mut val: u32 = (0 as u32);
    kgsl_regread(device, (((108672 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    { let __old = val; let __nv = (__old & ((((!((1 as i32)))) as u32))); val = __nv; __nv };
    kgsl_regwrite(device, (((108672 as i32)) as u32), ((val) | ((((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32))));
}

// source line 346
unsafe extern "C" fn a6xx_hwcg_set(mut adreno_dev: *mut adreno_device, mut on: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut value: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!((*(adreno_dev)).hwcg_enabled)) {
        on = ((0 as i32)) != 0;
    }
    if gmu_core_isenabled(device) {
        gmu_core_regwrite(device, (((146185 as i32)) as u32), (if (((on) as i32)) != 0 { __get_gmu_ao_cgc_mode_cntl(adreno_dev) } else { (0 as u32) }));
        gmu_core_regwrite(device, (((146186 as i32)) as u32), (if (((on) as i32)) != 0 { __get_gmu_ao_cgc_delay_cntl(adreno_dev) } else { (0 as u32) }));
        gmu_core_regwrite(device, (((146187 as i32)) as u32), (if (((on) as i32)) != 0 { __get_gmu_ao_cgc_hyst_cntl(adreno_dev) } else { (0 as u32) }));
        gmu_core_regwrite(device, (((129026 as i32)) as u32), (if (((on) as i32)) != 0 { __get_gmu_wfi_config(adreno_dev) } else { (0 as u32) }));
    }
    kgsl_regread(device, (((174 as i32)) as u32), (((&raw mut (value))) as *mut u32));
    if (!(on)) {
        kgsl_regrmw(device, (((3642 as i32)) as u32), (((458752 as u64)) as u32), (0 as u32));
    }
    if (adreno_is_gen6_3_26_0(adreno_dev)) != 0 {
        kgsl_regrmw(device, (((15360 as i32)) as u32), (((458752 as u64)) as u32), (0 as u32));
    }
    if ((((value) == (__get_rbbm_clock_cntl_on(adreno_dev)))) && ((((on) as i32)) != 0)) {
        return;
    }
    if ((((value) == ((0 as u32)))) && ((!(on)))) {
        return;
    }
    if (((((((((gmu_core_isenabled(device)) as i32)) != 0) && ((!((adreno_is_a612_family(adreno_dev)) != 0))))) && ((!((adreno_is_a610_family(adreno_dev)) != 0))))) && ((!((adreno_is_a702(adreno_dev)) != 0)))) {
        gmu_core_regrmw(device, (((108672 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    } else {
        if (adreno_is_a619_holi(adreno_dev)) != 0 {
            set_holi_sptprac_clock(device, ((0 as i32)) != 0);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(a6xx_core)).hwcg_count))) { break '__kf_loop_1; }
            kgsl_regwrite(device, ((*((*(a6xx_core)).hwcg).wrapping_offset((i) as isize))).offset, (if (((on) as i32)) != 0 { ((*((*(a6xx_core)).hwcg).wrapping_offset((i) as isize))).val } else { (0 as u32) }));
        }
    }
    if (((((((((gmu_core_isenabled(device)) as i32)) != 0) && ((!((adreno_is_a612_family(adreno_dev)) != 0))))) && ((!((adreno_is_a610_family(adreno_dev)) != 0))))) && ((!((adreno_is_a702(adreno_dev)) != 0)))) {
        gmu_core_regrmw(device, (((108672 as i32)) as u32), (0 as u32), (((1 as i32)) as u32));
    } else {
        if (adreno_is_a619_holi(adreno_dev)) != 0 {
            set_holi_sptprac_clock(device, ((1 as i32)) != 0);
        }
    }
    kgsl_regwrite(device, (((174 as i32)) as u32), (if (((on) as i32)) != 0 { __get_rbbm_clock_cntl_on(adreno_dev) } else { (0 as u32) }));
}

// source line 433
unsafe extern "C" fn a6xx_patch_pwrup_reglist(mut adreno_dev: *mut adreno_device) {
    let mut reglist: [a6xx_reglist_list; 4] = core::mem::zeroed::<[a6xx_reglist_list; 4]>();
    let mut ptr: *mut core::ffi::c_void = (*((*(adreno_dev)).pwrup_reglist)).hostptr;
    let mut lock: *mut cpu_gpu_lock = ((ptr) as *mut cpu_gpu_lock);
    let mut items: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dest: *mut u32 = (((((ptr) as *mut u8).wrapping_offset(((16u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
    let mut list_offset: u16 = (0 as u16);
    (*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset((items) as isize)) = { let mut __init: a6xx_reglist_list = core::mem::zeroed();
__init.regs = (((&raw mut (a6xx_ifpc_pwrup_reglist))) as *mut u32);
__init.count = (((36 as u64)) as u32);
__init };
    { let __old = list_offset; let __nv = __old.wrapping_add(((((((*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset(({ let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old }) as isize))).count).wrapping_mul((((2 as i32)) as u32)))) as u16)); list_offset = __nv; __nv };
    if (adreno_is_a650_family(adreno_dev)) != 0 {
        (*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset((items) as isize)) = { let mut __init: a6xx_reglist_list = core::mem::zeroed();
__init.regs = (((&raw mut (a650_ifpc_pwrup_reglist))) as *mut u32);
__init.count = (((16 as u64)) as u32);
__init };
        { let __old = list_offset; let __nv = __old.wrapping_add(((((((*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset(({ let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old }) as isize))).count).wrapping_mul((((2 as i32)) as u32)))) as u16)); list_offset = __nv; __nv };
    }
    (*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset(({ let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old }) as isize)) = { let mut __init: a6xx_reglist_list = core::mem::zeroed();
__init.regs = (((&raw mut (a6xx_pwrup_reglist))) as *mut u32);
__init.count = (((30 as u64)) as u32);
__init };
    if (adreno_is_a615_family(adreno_dev)) != 0 {
        (*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset(({ let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old }) as isize)) = { let mut __init: a6xx_reglist_list = core::mem::zeroed();
__init.regs = (((&raw mut (a615_pwrup_reglist))) as *mut u32);
__init.count = (((1 as u64)) as u32);
__init };
    } else {
        if (adreno_is_a650_family(adreno_dev)) != 0 {
            (*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset(({ let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old }) as isize)) = { let mut __init: a6xx_reglist_list = core::mem::zeroed();
__init.regs = (((&raw mut (a650_pwrup_reglist))) as *mut u32);
__init.count = (((6 as u64)) as u32);
__init };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (items))) { break '__kf_loop_1; }
            let mut r: *mut u32 = ((*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset((i) as isize))).regs;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset((i) as isize))).count))) { break '__kf_loop_2; }
                    (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = (*(r).wrapping_offset((j) as isize));
                    kgsl_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (*(r).wrapping_offset((j) as isize)), { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old });
                }
            }
            { let __lp = ((&raw mut (*(lock)).list_length)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((((*((((&raw mut (reglist))) as *mut a6xx_reglist_list)).wrapping_offset((i) as isize))).count).wrapping_mul((((2 as i32)) as u32)))) as u16)); *__lp = __nv; __nv };
            if ((((r) == ((((&raw mut (a6xx_ifpc_pwrup_reglist))) as *mut u32)))) || (((r) == ((((&raw mut (a650_ifpc_pwrup_reglist))) as *mut u32))))) {
                let mut cs_len: u32 = adreno_coresight_patch_pwrup_reglist(adreno_dev, dest);
                cs_len = ((cs_len).wrapping_mul((((2 as i32)) as u32)));
                { let __lp = ((&raw mut (*(lock)).list_length)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((cs_len) as u16)); *__lp = __nv; __nv };
                { let __old = list_offset; let __nv = __old.wrapping_add(((cs_len) as u16)); list_offset = __nv; __nv };
                { let __old = dest; let __nv = __old.wrapping_offset((cs_len) as isize); dest = __nv; __nv };
            }
        }
    }
    if (adreno_is_a630(adreno_dev)) != 0 {
        (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = (((16 as i32)) as u32);
        kgsl_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((16 as i32)) as u32), { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old });
    } else {
        (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = (((17 as i32)) as u32);
        kgsl_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((17 as i32)) as u32), { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old });
    }
    { let __lp = ((&raw mut (*(lock)).list_length)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u16)); *__lp = __nv; __nv };
    (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = (((1280 as i32)) as u32);
    (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = (((1 as i32)) as u32);
    { let __lp = ((&raw mut (*(lock)).list_length)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u16)); *__lp = __nv; __nv };
    (*(lock)).list_offset = list_offset;
}

// source line 519
unsafe extern "C" fn a6xx_set_secvid(mut device: *mut kgsl_device) {
    static mut set: bool = false;
    if (((((set) as i32)) != 0) || ((!(((*(device)).mmu).secured)))) {
        return;
    }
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
    if ((((((*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).quirks) as u64)) & ((64 as u64)))) != 0 {
        set = ((1 as i32)) != 0;
    }
}

// source line 539
unsafe extern "C" fn a6xx_deassert_gbif_halt(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_regwrite(device, (((15429 as i32)) as u32), (0 as u32));
    if (adreno_is_a619_holi(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((24 as i32)) as u32), (0 as u32));
    } else {
        kgsl_regwrite(device, (((22 as i32)) as u32), (0 as u32));
    }
}

// source line 551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gx_is_on(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut gdsc_on: bool = false;
    let mut clk_on: bool = false;
    clk_on = __clk_is_enabled((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((0 as i32)) as isize)));
    if !((*(pwr)).gx_pd).is_null() {
        gdsc_on = kgsl_genpd_is_enabled((*(pwr)).gx_pd);
    } else {
        gdsc_on = (regulator_is_enabled((*(pwr)).gx_regulator)) != 0;
    }
    return (((((gdsc_on) as i32)) & (((clk_on) as i32)))) != 0;
}

// source line 581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_start(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut mal: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    let mut hbb_hi: u32 = (0 as u32);
    let mut hbb_lo: u32 = (0 as u32);
    let mut uavflagprd_inv: u32 = 0 as u32;
    let mut amsbc: u32 = (0 as u32);
    let mut rgb565_predicator: u32 = (0 as u32);
    let mut level2_swizzling_dis: u32 = (0 as u32);
    kgsl_regwrite(device, (((2114 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3073 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((34305 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((36357 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((40449 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((48645 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((42497 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((38401 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((3584 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((44545 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((46593 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((63504 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regmap_multi_write((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*(a6xx_core)).vbif, (((*(a6xx_core)).vbif_count) as i32));
    if ((((((*(adreno_dev)).quirks) as u64)) & ((256 as u64)))) != 0 {
        kgsl_regwrite(device, (((3642 as i32)) as u32), (((16908537 as i32)) as u32));
    }
    kgsl_regwrite(device, (((1291 as i32)) as u32), (4294967295 as u32));
    kgsl_regwrite(device, (((3589 as i32)) as u32), (4294967232 as u32));
    kgsl_regwrite(device, (((3590 as i32)) as u32), (((131071 as i32)) as u32));
    kgsl_regwrite(device, (((3593 as i32)) as u32), (4294963200 as u32));
    kgsl_regwrite(device, (((3594 as i32)) as u32), (((131071 as i32)) as u32));
    kgsl_regwrite(device, (((3591 as i32)) as u32), (4294963200 as u32));
    kgsl_regwrite(device, (((3592 as i32)) as u32), (((131071 as i32)) as u32));
    if ((*(adreno_dev)).uche_gmem_base) != 0 {
        kgsl_regwrite(device, (((3595 as i32)) as u32), (((*(adreno_dev)).uche_gmem_base) as u32));
        kgsl_regwrite(device, (((3596 as i32)) as u32), (0 as u32));
        kgsl_regwrite(device, (((3597 as i32)) as u32), (((((((*(adreno_dev)).uche_gmem_base).wrapping_add((*((*(adreno_dev)).gpucore)).gmem_size))).wrapping_sub((((1 as i32)) as u64)))) as u32));
        kgsl_regwrite(device, (((3598 as i32)) as u32), (0 as u32));
    }
    kgsl_regwrite(device, (((3608 as i32)) as u32), (((2052 as i32)) as u32));
    kgsl_regwrite(device, (((3607 as i32)) as u32), (((4 as i32)) as u32));
    if (((((adreno_is_a612_family(adreno_dev)) != 0) || ((adreno_is_a610_family(adreno_dev)) != 0))) || ((adreno_is_a702(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((2242 as i32)) as u32), (((8388704 as i32)) as u32));
        kgsl_regwrite(device, (((2241 as i32)) as u32), (((1075845910 as i32)) as u32));
    } else {
        if (((*((*(adreno_dev)).gpucore)).gpurev) >= ((((640 as i32)) as u32))) {
            kgsl_regwrite(device, (((2242 as i32)) as u32), (((33554752 as i32)) as u32));
            kgsl_regwrite(device, (((2241 as i32)) as u32), (2151691820 as u32));
        } else {
            kgsl_regwrite(device, (((2242 as i32)) as u32), (((16777408 as i32)) as u32));
            kgsl_regwrite(device, (((2241 as i32)) as u32), (2151691820 as u32));
        }
    }
    if (adreno_is_a660(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((2868 as i32)) as u32), (((32 as i32)) as u32));
    }
    if (adreno_is_a663(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((17 as i32)) as u32), (0 as u32));
        kgsl_regwrite(device, (((1535 as i32)) as u32), (0 as u32));
        kgsl_regwrite(device, (((2868 as i32)) as u32), (((32 as i32)) as u32));
    }
    if (((adreno_is_a612_family(adreno_dev)) != 0) || ((adreno_is_a610_family(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((2243 as i32)) as u32), (((48 as i32)) as u32));
        kgsl_regwrite(device, (((2318 as i32)) as u32), (((47 as i32)) as u32));
    } else {
        if (adreno_is_a702(adreno_dev)) != 0 {
            kgsl_regwrite(device, (((2243 as i32)) as u32), (((64 as i32)) as u32));
            kgsl_regwrite(device, (((2318 as i32)) as u32), (((63 as i32)) as u32));
        } else {
            kgsl_regwrite(device, (((2243 as i32)) as u32), (((128 as i32)) as u32));
        }
    }
    kgsl_regwrite(device, (((40448 as i32)) as u32), (*(a6xx_core)).prim_fifo_threshold);
    kgsl_regwrite(device, (((2445 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((1280 as i32)) as u32), (((1 as i32)) as u32));
    if gmu_core_isenabled(device) {
        gmu_core_regrmw(device, (((129090 as i32)) as u32), (((255 as i32)) as u32), (((4 as i32)) as u32));
    }
    if (((((gmu_core_isenabled(device)) as i32)) != 0) && ((adreno_is_a612(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((80 as i32)) as u32), (((2043 as i32)) as u32));
        kgsl_regwrite(device, (((58 as i32)) as u32), (((16 as i32)) as u32));
    }
    if (of_property_read_u32(((((*((*(device)).pdev)).dev).of_node) as *const device_node), ((b"qcom,min-access-length\0".as_ptr()) as *const u8), (((&raw mut (mal))) as *mut u32))) != 0 {
        mal = (((32 as i32)) as u32);
    }
    if (of_property_read_u32(((((*((*(device)).pdev)).dev).of_node) as *const device_node), ((b"qcom,ubwc-mode\0".as_ptr()) as *const u8), (((&raw mut (mode))) as *mut u32))) != 0 {
        mode = (0 as u32);
    }
    match ((mode) as i128) {
        1 => '__kf_sw_1: {
            mode = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            mode = (0 as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            mode = (0 as u32);
            amsbc = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            mode = (0 as u32);
            rgb565_predicator = (((1 as i32)) as u32);
            amsbc = (((1 as i32)) as u32);
            if (adreno_is_a663(adreno_dev)) != 0 {
                level2_swizzling_dis = (((1 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (((adreno_is_a680(adreno_dev)) != 0) || ((adreno_is_a663(adreno_dev)) != 0)) {
        kgsl_regwrite(device, (((1332 as i32)) as u32), (((1 as i32)) as u32));
    }
    if (!(({ let mut __ret_warn_on: i32 = (((!((!((!(((*(adreno_dev)).highest_bank_bit) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_a6xx_86();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0)) {
        hbb_lo = (((((*(adreno_dev)).highest_bank_bit).wrapping_sub((((13 as i32)) as u32)))) & ((((3 as i32)) as u32)));
        hbb_hi = (((((((*(adreno_dev)).highest_bank_bit).wrapping_sub((((13 as i32)) as u32)))) >> (((2 as i32)) as u32))) & ((((1 as i32)) as u32)));
    }
    mal = (((if ((mal) == ((((64 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    uavflagprd_inv = (((if (adreno_is_a650_family(adreno_dev)) != 0 { (2 as i32) } else { (0 as i32) })) as u32);
    kgsl_regwrite(device, (((36360 as i32)) as u32), ((((((((((((((level2_swizzling_dis) << (((12 as i32)) as u32))) | (((rgb565_predicator) << (((11 as i32)) as u32))))) | (((hbb_hi) << (((10 as i32)) as u32))))) | (((amsbc) << (((4 as i32)) as u32))))) | (((mal) << (((3 as i32)) as u32))))) | (((hbb_lo) << (((1 as i32)) as u32))))) | (mode)));
    kgsl_regwrite(device, (((46596 as i32)) as u32), ((((((((((level2_swizzling_dis) << (((6 as i32)) as u32))) | (((hbb_hi) << (((4 as i32)) as u32))))) | (((mal) << (((3 as i32)) as u32))))) | (((hbb_lo) << (((1 as i32)) as u32))))) | (mode)));
    kgsl_regwrite(device, (((44546 as i32)) as u32), ((((((((((((level2_swizzling_dis) << (((12 as i32)) as u32))) | (((hbb_hi) << (((10 as i32)) as u32))))) | (((mal) << (((3 as i32)) as u32))))) | (((uavflagprd_inv) << (((4 as i32)) as u32))))) | (((hbb_lo) << (((1 as i32)) as u32))))) | (mode)));
    kgsl_regwrite(device, (((3585 as i32)) as u32), ((((mal) << (((23 as i32)) as u32))) | (((hbb_lo) << (((21 as i32)) as u32)))));
    kgsl_regwrite(device, (((31 as i32)) as u32), (((((1073741824 as i32)) as u32)) | ((*(a6xx_core)).hang_detect_cycles)));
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
    if (adreno_is_a650_family(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((46600 as i32)) as u32), (0 as u32));
        kgsl_regwrite(device, (((46601 as i32)) as u32), (((1071669236 as i32)) as u32));
        kgsl_regwrite(device, (((46602 as i32)) as u32), (((1067510766 as i32)) as u32));
        kgsl_regwrite(device, (((46603 as i32)) as u32), (((1062310893 as i32)) as u32));
        kgsl_regwrite(device, (((46604 as i32)) as u32), (((1057113072 as i32)) as u32));
    }
    if ((((((*(adreno_dev)).quirks) as u64)) & ((1 as u64)))) != 0 {
        kgsl_regrmw(device, (((40448 as i32)) as u32), (0 as u32), (((256 as i32)) as u32));
    }
    if (*(a6xx_core)).disable_tseskip {
        kgsl_regrmw(device, (((40448 as i32)) as u32), (0 as u32), (((512 as i32)) as u32));
    }
    if (adreno_is_a702(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((2113 as i32)) as u32), (((16777216 as i32)) as u32));
    }
    if adreno_is_preemption_enabled(adreno_dev) {
        kgsl_regwrite(device, (((36432 as i32)) as u32), (((1 as i32)) as u32));
    }
    kgsl_regwrite(device, (((146190 as i32)) as u32), (4278190080 as u32));
    kgsl_regrmw(device, (((129089 as i32)) as u32), (((255 as i32)) as u32), (((32 as i32)) as u32));
    kgsl_regwrite(device, (((129088 as i32)) as u32), (((1 as i32)) as u32));
    a6xx_protect_init(adreno_dev);
    a6xx_llc_configure_gpu_scid(adreno_dev);
    a6xx_llc_configure_gpuhtw_scid(adreno_dev);
    a6xx_llc_enable_overrides(adreno_dev);
    if (adreno_is_a662(adreno_dev)) != 0 {
        kgsl_regrmw(device, (((15360 as i32)) as u32), (((960 as i32)) as u32), (((320 as u64)) as u32));
    }
    if (adreno_is_a660(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((2113 as i32)) as u32), (((1 as i32)) as u32));
        kgsl_regwrite(device, (((17 as i32)) as u32), (0 as u32));
        if (!((adreno_is_a635(adreno_dev)) != 0)) {
            kgsl_regwrite(device, (((3644 as i32)) as u32), (((420102 as i32)) as u32));
        }
    }
    if ((((*((*(adreno_dev)).gpucore)).features) & ((2048 as u64)))) != 0 {
        kgsl_regwrite(device, (((2116 as i32)) as u32), (((110 as i32)) as u32));
    }
    a6xx_set_secvid(device);
    a6xx_hwcg_set(adreno_dev, ((1 as i32)) != 0);
    if (((!((*(adreno_dev)).patch_reglist))) && ((((*((*(adreno_dev)).pwrup_reglist)).gpuaddr) != ((0 as u64))))) {
        a6xx_patch_pwrup_reglist(adreno_dev);
        (*(adreno_dev)).patch_reglist = ((1 as i32)) != 0;
    }
    a6xx_deassert_gbif_halt(adreno_dev);
}

// source line 875
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rdpm_mx_freq_update(mut gmu: *mut a6xx_gmu_device, mut freq: u32) {
    if !((*(gmu)).rdpm_mx_virt).is_null() {
        writel_relaxed({ let __a: u32 = freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((((((*(gmu)).rdpm_mx_virt) as *mut u8).wrapping_offset(((3840 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rdpm_cx_freq_update(mut gmu: *mut a6xx_gmu_device, mut freq: u32) {
    if !((*(gmu)).rdpm_cx_virt).is_null() {
        writel_relaxed({ let __a: u32 = freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((((((*(gmu)).rdpm_cx_virt) as *mut u8).wrapping_offset(((3864 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 906
unsafe extern "C" fn a6xx_nogmu_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    kgsl_regwrite(device, (((15429 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((22 as i32)) as u32), (0 as u32));
    ret = kgsl_mmu_start(device);
    if (ret) != 0 {
        return ret;
    }
    adreno_get_bus_counters(adreno_dev);
    adreno_perfcounter_restore(adreno_dev);
    a6xx_start(adreno_dev);
    return (0 as i32);
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_cp_init_cmds(mut adreno_dev: *mut adreno_device, mut cmds: *mut u32) {
    let mut i: i32 = (0 as i32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = cp_type7_packet((((72 as i32)) as u32), (((10 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((367 as u64)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((3 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((536870912 as i32)) as u32);
    {
        (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
        (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
    }
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((2 as i32)) as u32);
    {
        let mut gpuaddr: u64 = (*((*(adreno_dev)).pwrup_reglist)).gpuaddr;
        (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = ((((gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
        (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = ((((((gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
        (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (0 as u32);
    }
}

// source line 1013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_spin_idle_debug(mut adreno_dev: *mut adreno_device, mut str: *const u8) {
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

// source line 1050
unsafe extern "C" fn a6xx_send_cp_init(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    cmds = adreno_ringbuffer_allocspace(rb, (((11 as i32)) as u32));
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    a6xx_cp_init_cmds(adreno_dev, cmds);
    ret = a6xx_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time), ((1 as i32)) != 0);
    if (!((ret) != 0)) {
        ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
        if (ret) != 0 {
            a6xx_spin_idle_debug(adreno_dev, ((b"CP initialization failed to idle\n\0".as_ptr()) as *const u8));
            kgsl_sharedmem_writel((((*(device)).scratch) as *const kgsl_memdesc), (((((*(rb)).id) as u64)).wrapping_mul((32u64))), (0 as u32));
            (*(rb)).wptr = (0 as u32);
            (*(rb))._wptr = (0 as u32);
        }
    }
    return ret;
}

// source line 1084
unsafe extern "C" fn _preemption_init(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer, mut cmds: *mut u32, mut context: *mut kgsl_context) -> i32 {
    let mut cmds_orig: *mut u32 = cmds;
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((2048 as u64)))) != 0)) {
        { let __old = cmds; let __nv = __old.wrapping_offset((cp_protected_mode(adreno_dev, cmds, (0 as i32))) as isize); cmds = __nv; __nv };
    }
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((86 as i32)) as u32), (((6 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((1 as i32)) as u32);
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, (*((*(rb)).preemption_desc)).gpuaddr)) as isize); cmds = __nv; __nv };
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (((2 as i32)) as u32);
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, (*((*(rb)).secure_preemption_desc)).gpuaddr)) as isize); cmds = __nv; __nv };
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((2048 as u64)))) != 0)) {
        { let __old = cmds; let __nv = __old.wrapping_offset((cp_protected_mode(adreno_dev, cmds, (1 as i32))) as isize); cmds = __nv; __nv };
    }
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_type7_packet((((107 as i32)) as u32), (((4 as i32)) as u32));
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, (0 as u64))) as isize); cmds = __nv; __nv };
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
    return ((((((((cmds) as usize as isize).wrapping_sub((cmds_orig) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as i32);
}

// source line 1116
unsafe extern "C" fn a6xx_post_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rb: *mut adreno_ringbuffer = (*(adreno_dev)).cur_rb;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return (0 as i32);
    }
    cmds = adreno_ringbuffer_allocspace(rb, (((42 as i32)) as u32));
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"error allocating preemption init cmds\n\0".as_ptr()) as *const u8));
 };
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    start = cmds;
    { let __old = cmds; let __nv = __old.wrapping_offset((_preemption_init(adreno_dev, rb, cmds, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) as isize); cmds = __nv; __nv };
    (*(rb))._wptr = (((((((*(rb))._wptr) as i64)).wrapping_sub((((((42 as i32)) as i64)).wrapping_sub(((((((cmds) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))))) as u32);
    ret = a6xx_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time), ((0 as i32)) != 0);
    if (!((ret) != 0)) {
        ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
        if (ret) != 0 {
            a6xx_spin_idle_debug(adreno_dev, ((b"hw preemption initialization failed to idle\n\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rb_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut cp_rb_cntl: u32 = (((((524 as i32)) | ((if ((((*((*(adreno_dev)).gpucore)).features) & ((2048 as u64)))) != 0 { (0 as i32) } else { (134217728 as i32) })))) as u32);
    let mut fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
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
            (*(rb)).wptr = (0 as u32);
            (*(rb))._wptr = (0 as u32);
            (*(rb)).wptr_preempt_end = (((!((0 as i32)))) as u32);
        }
    }
    a6xx_preemption_start(adreno_dev);
    rb = (*(adreno_dev)).cur_rb;
    addr = (((*((*(device)).scratch)).gpuaddr).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((32u64)))));
    kgsl_regwrite(device, (((2052 as i32)) as u32), ((((addr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2053 as i32)) as u32), ((((((addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2050 as i32)) as u32), cp_rb_cntl);
    kgsl_regwrite(device, (((2048 as i32)) as u32), (((((*((*(rb)).buffer_desc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2049 as i32)) as u32), (((((((*((*(rb)).buffer_desc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2096 as i32)) as u32), (((((*((*(fw)).memdesc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2097 as i32)) as u32), (((((((*((*(fw)).memdesc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2056 as i32)) as u32), (((1 as i32)) as u32));
    ret = a6xx_send_cp_init(adreno_dev, rb);
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_zap_shader_load(adreno_dev, (*(a6xx_core)).zap_name);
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
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_packet(adreno_dev, (102 as i32), (((1 as i32)) as u32));
        (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = (0 as u32);
        ret = a6xx_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time), ((1 as i32)) != 0);
        if (!((ret) != 0)) {
            ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
            if (ret) != 0 {
                a6xx_spin_idle_debug(adreno_dev, ((b"Switch to unsecure failed to idle\n\0".as_ptr()) as *const u8));
                return ret;
            }
        }
    }
    return a6xx_post_start(adreno_dev);
}

// source line 1242
unsafe extern "C" fn a6xx_sptprac_enable(mut adreno_dev: *mut adreno_device) -> i32 {
    return a6xx_gmu_sptprac_enable(adreno_dev);
}

// source line 1251
unsafe extern "C" fn a6xx_sptprac_disable(mut adreno_dev: *mut adreno_device) {
    a6xx_gmu_sptprac_disable(adreno_dev);
}

// source line 1260
unsafe extern "C" fn a6xx_prepare_for_regulator_disable(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (!((adreno_is_a611(adreno_dev)) != 0)) {
        return;
    }
    kgsl_regwrite(device, (((67 as i32)) as u32), (((1 as i32)) as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    udelay((((100 as i32)) as u64));
}

// source line 1280
unsafe extern "C" fn a6xx_gpu_keepalive(mut adreno_dev: *mut adreno_device, mut state: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (!(gmu_core_isenabled(device))) {
        return;
    }
    gmu_core_regwrite(device, (((129219 as i32)) as u32), ((state) as u32));
}

// source line 1291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_irq_pending(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    kgsl_regread(device, (((513 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    return (((((status) & ((*(adreno_dev)).irq_mask))) != 0) || ((atomic_read((((((&raw mut (*(adreno_dev)).pending_irq_refcnt)) as *mut atomic_t)) as *const atomic_t))) != 0));
}

// source line 1303
unsafe extern "C" fn a619_holi_hw_isidle(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut reg: u32 = 0 as u32;
    kgsl_regread(device, (((528 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    if (((reg) & ((4294967294 as u32)))) != 0 {
        return ((0 as i32)) != 0;
    }
    return ((if (((a6xx_irq_pending(adreno_dev)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 1315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_hw_isidle(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut reg: u32 = 0 as u32;
    if (!(gmu_core_isenabled(device))) {
        kgsl_regread(device, (((528 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
        if (((reg) & ((4294967294 as u32)))) != 0 {
            return ((0 as i32)) != 0;
        }
        return ((if (((a6xx_irq_pending(adreno_dev)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    }
    gmu_core_regread(device, (((146188 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    return ((if (((((reg) as u64)) & ((8388608 as u64)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 1335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_microcode_read(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut sqe_fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    return adreno_get_firmware(adreno_dev, (*(a6xx_core)).sqefw_name, sqe_fw);
}

// source line 1343
unsafe extern "C" fn a6xx_read_throttling_counters(mut adreno_dev: *mut adreno_device) -> i64 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut adj: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    let mut a: u32 = 0 as u32;
    let mut b: u32 = 0 as u32;
    let mut c: u32 = 0 as u32;
    let mut busy: *mut adreno_busy_data = (((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data);
    if (!(((((((*(adreno_dev)).lm_enabled) as i32)) != 0) || (((((*(adreno_dev)).bcl_enabled) as i32)) != 0)))) {
        return (0 as i64);
    }
    a = counter_delta(device, (((129094 as i32)) as u32), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    b = counter_delta(device, (((129096 as i32)) as u32), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    c = counter_delta(device, (((129098 as i32)) as u32), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32));
    if (*(adreno_dev)).bcl_enabled {
        trace_kgsl_bcl_clock_throttling(((a) as i32), ((b) as i32), ((c) as i32));
        return (0 as i64);
    }
    if (((adreno_is_a620(adreno_dev)) != 0) || ((adreno_is_a650(adreno_dev)) != 0)) {
        { let __old = adj; let __nv = __old.wrapping_mul(div_s64(((((((((a).wrapping_mul((((42 as i32)) as u32)))).wrapping_add(((b).wrapping_mul((((500 as i32)) as u32)))))) as i64)).wrapping_add(((div_s64(((((((c) as i64)).wrapping_sub(((a) as i64)))).wrapping_sub(((((b).wrapping_mul((((12 as i32)) as u32)))) as i64))), (22 as i32))).wrapping_mul((((917 as i32)) as i64))))), (1000 as i32))); adj = __nv; __nv };
    } else {
        { let __old = adj; let __nv = __old.wrapping_mul((({ let __a: u32 = ((((((a).wrapping_mul((((5 as i32)) as u32)))).wrapping_add(((b).wrapping_mul((((50 as i32)) as u32)))))).wrapping_add(((c).wrapping_mul((((90 as i32)) as u32))))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i64)); adj = __nv; __nv };
    }
    trace_kgsl_clock_throttling((0 as i32), ((b) as i32), ((c) as i32), ((a) as i32), adj);
    return adj;
}

// source line 1398
unsafe extern "C" fn a6xx_gx_cpr_toggle(mut device: *mut kgsl_device) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    static mut gx_cpr_virt: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut res: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut val: u32 = (0 as u32);
    if (!((*(a6xx_core)).gx_cpr_toggle)) {
        return;
    }
    if (!(!(gx_cpr_virt).is_null())) {
        res = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"gx_cpr\0".as_ptr()) as *const u8));
        if ((res) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut resource))) {
            return;
        }
        gx_cpr_virt = devm_ioremap_resource((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((res) as *const resource));
        if (!(!(gx_cpr_virt).is_null())) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to map GX CPR\n\0".as_ptr()) as *const u8));
 };
            return;
        }
    }
    val = readl_relaxed((((((gx_cpr_virt) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    writel_relaxed(((val) & ((4294967280 as u32))), (((((gx_cpr_virt) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    udelay((((5 as i32)) as u64));
    writel_relaxed(((val) | ((((1 as i32)) as u32))), (((((gx_cpr_virt) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1444
unsafe extern "C" fn a6xx_clear_pending_transactions(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if (adreno_is_a619_holi(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((24 as i32)) as u32), (((480 as i32)) as u32));
        ret = adreno_wait_for_halt_ack(device, (533 as i32), (((240 as i32)) as u32));
    } else {
        kgsl_regwrite(device, (((22 as i32)) as u32), (((1 as u64)) as u32));
        ret = adreno_wait_for_halt_ack(device, (23 as i32), (((1 as u64)) as u32));
    }
    if (ret) != 0 {
        return ret;
    }
    return a6xx_halt_gbif(adreno_dev);
}

// source line 1473
unsafe extern "C" fn a6xx_reset(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = ((*(device)).pwrctrl).ctrl_flags;
    ret = a6xx_clear_pending_transactions(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ((*(device)).pwrctrl).ctrl_flags = (0 as u64);
    kgsl_pwrctrl_change_state(device, (1 as i32));
    clear_bit((((5 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    a6xx_reset_preempt_records(adreno_dev);
    ret = adreno_start(device, (0 as i32));
    if (ret) != 0 {
        return ret;
    }
    kgsl_pwrctrl_change_state(device, (2 as i32));
    ((*(device)).pwrctrl).ctrl_flags = flags;
    a6xx_gx_cpr_toggle(device);
    if (!((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        kgsl_pwrctrl_change_state(device, (128 as i32));
    }
    return (0 as i32);
}

// source line 1514
unsafe extern "C" fn a6xx_cp_hw_err_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status1: u32 = 0 as u32;
    let mut status2: u32 = 0 as u32;
    kgsl_regread(device, (((2083 as i32)) as u32), (((&raw mut (status1))) as *mut u32));
    if (((((status1) as u64)) & ((1 as u64)))) != 0 {
        let mut opcode: u32 = 0 as u32;
        kgsl_regwrite(device, (((2312 as i32)) as u32), (((1 as i32)) as u32));
        kgsl_regread(device, (((2313 as i32)) as u32), (((&raw mut (opcode))) as *mut u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP opcode error interrupt | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), opcode);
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
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP ucode error interrupt\n\0".as_ptr()) as *const u8));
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
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP | Ringbuffer HW fault | status=%x\n\0".as_ptr()) as *const u8), status2);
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
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP | Protected mode error | %s | addr=%x | status=%x\n\0".as_ptr()) as *const u8), (if (((status2) & ((((1048576 as i32)) as u32)))) != 0 { ((b"READ\0".as_ptr()) as *mut u8) } else { ((b"WRITE\0".as_ptr()) as *mut u8) }), ((status2) & ((((262143 as i32)) as u32))), status2);
 };
            }
        }
    }
    if (((((status1) as u64)) & ((32 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP AHB error interrupt\n\0".as_ptr()) as *const u8));
 };
        }
    }
    if (((((status1) as u64)) & ((64 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP VSD decoder parity error\n\0".as_ptr()) as *const u8));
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
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP Illegal instruction error\n\0".as_ptr()) as *const u8));
 };
        }
    }
}

// source line 1555
unsafe extern "C" fn a6xx_err_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    match ((bit) as i128) {
        1 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP: AHB bus error\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: ATB ASYNC overflow\n\0".as_ptr()) as *const u8));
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: ATB bus overflow\n\0".as_ptr()) as *const u8));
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"UCHE: Out of bounds access\n\0".as_ptr()) as *const u8));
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"UCHE: Trap interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"TSB: Write error interrupt\n\0".as_ptr()) as *const u8));
 };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"Unknown interrupt %d\n\0".as_ptr()) as *const u8), bit);
 };
                }
            }
        },
    }
}

// source line 1591
unsafe extern "C" fn a6xx_llc_configure_gpu_scid(mut adreno_dev: *mut adreno_device) {
    let mut gpu_scid: u32 = 0 as u32;
    let mut gpu_cntl1_val: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    if (((((IS_ERR_OR_NULL((((*(adreno_dev)).gpu_llc_slice) as *const core::ffi::c_void))) as i32)) != 0) || ((!((*(adreno_dev)).gpu_llc_slice_enable)))) {
        return;
    }
    if (llcc_slice_activate((((*(adreno_dev)).gpu_llc_slice) as *mut llcc_slice_desc))) != 0 {
        return;
    }
    gpu_scid = ((llcc_get_slice_id((((*(adreno_dev)).gpu_llc_slice) as *mut llcc_slice_desc))) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            gpu_cntl1_val = ((((gpu_cntl1_val) << (((5 as i32)) as u32))) | (gpu_scid));
        }
    }
    if (((*(mmu)).subtype) == ((((1 as i32)) as u32))) {
        kgsl_regrmw(device, (((15362 as i32)) as u32), (((33554431 as i32)) as u32), gpu_cntl1_val);
    } else {
        kgsl_regrmw(device, (((161794 as i32)) as u32), (((33554431 as i32)) as u32), gpu_cntl1_val);
    }
    if (((adreno_is_a660(adreno_dev)) != 0) || ((adreno_is_a663(adreno_dev)) != 0)) {
        kgsl_regrmw(device, (((15361 as i32)) as u32), (((32000 as u64)) as u32), ((((((((gpu_scid) << (((10 as i32)) as u32))) as u64)) | ((256 as u64)))) as u32));
    }
}

// source line 1634
unsafe extern "C" fn a6xx_llc_configure_gpuhtw_scid(mut adreno_dev: *mut adreno_device) {
    let mut gpuhtw_scid: u32 = 0 as u32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    if (((((IS_ERR_OR_NULL((((*(adreno_dev)).gpuhtw_llc_slice) as *const core::ffi::c_void))) as i32)) != 0) || ((!((*(adreno_dev)).gpuhtw_llc_slice_enable)))) {
        return;
    }
    if (llcc_slice_activate((((*(adreno_dev)).gpuhtw_llc_slice) as *mut llcc_slice_desc))) != 0 {
        return;
    }
    if (((*(mmu)).subtype) == ((((1 as i32)) as u32))) {
        return;
    }
    gpuhtw_scid = ((llcc_get_slice_id((((*(adreno_dev)).gpuhtw_llc_slice) as *mut llcc_slice_desc))) as u32);
    kgsl_regrmw(device, (((161794 as i32)) as u32), (((1040187392 as i32)) as u32), ((gpuhtw_scid) << (((25 as i32)) as u32)));
}

// source line 1664
unsafe extern "C" fn a6xx_llc_enable_overrides(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    if (((*(mmu)).subtype) == ((((1 as i32)) as u32))) {
        return;
    }
    kgsl_regwrite(device, (((161793 as i32)) as u32), (((3 as i32)) as u32));
}

// source line 1700
unsafe extern "C" fn a6xx_fault_block_uche(mut device: *mut kgsl_device, mut mid: u32) -> *const u8 {
    let mut uche_client_id: u32 = (0 as u32);
    static mut str: [u8; 40] = [0 as u8; 40];
    if (!((mutex_trylock((((&raw mut (*(device)).mutex)) as *mut mutex))) != 0)) {
        return ((b"UCHE: unknown\0".as_ptr()) as *const u8);
    }
    if (!(kgsl_state_is_awake(device))) {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return ((b"UCHE: unknown\0".as_ptr()) as *const u8);
    }
    kgsl_regread(device, (((3609 as i32)) as u32), (((&raw mut (uche_client_id))) as *mut u32));
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if ((uche_client_id) == ((((1543552256 as i32)) as u32))) {
        return ((b"UCHE: unknown\0".as_ptr()) as *const u8);
    }
    if (adreno_is_a660({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })) != 0 {
        { let __old = uche_client_id; let __nv = (__old & ((((127 as i32)) as u32))); uche_client_id = __nv; __nv };
        if ((((((uche_client_id) as u64)) >= ((8 as u64)))) || (((mid) == ((((2 as i32)) as u32))))) {
            return ((b"UCHE: Unknown\0".as_ptr()) as *const u8);
        }
        if ((mid) == ((((1 as i32)) as u32))) {
            snprintf((((&raw mut (str))) as *mut u8), (40u64), ((b"UCHE: Not %s\0".as_ptr()) as *const u8), (*((((&raw mut (uche_client_a660))) as *const *const u8)).wrapping_offset((uche_client_id) as isize)));
        } else {
            if ((mid) == ((((3 as i32)) as u32))) {
                snprintf((((&raw mut (str))) as *mut u8), (40u64), ((b"UCHE: %s\0".as_ptr()) as *const u8), (*((((&raw mut (uche_client_a660))) as *const *const u8)).wrapping_offset((uche_client_id) as isize)));
            }
        }
    } else {
        { let __old = uche_client_id; let __nv = (__old & ((((7 as i32)) as u32))); uche_client_id = __nv; __nv };
        if ((((uche_client_id) as u64)) >= ((7 as u64))) {
            return ((b"UCHE: Unknown\0".as_ptr()) as *const u8);
        }
        snprintf((((&raw mut (str))) as *mut u8), (40u64), ((b"UCHE: %s\0".as_ptr()) as *const u8), (*((((((((&raw mut (uche_client))) as *mut [*const u8; 3])).wrapping_offset((uche_client_id) as isize))) as *mut *const u8)).wrapping_offset((((mid).wrapping_sub((((1 as i32)) as u32)))) as isize)));
    }
    return (((((&raw mut (str))) as *mut u8)) as *const u8);
}

// source line 1754
unsafe extern "C" fn a6xx_iommu_fault_block(mut device: *mut kgsl_device, mut fsynr1: u32) -> *const u8 {
    let mut mid: u32 = ((fsynr1) & ((((255 as i32)) as u32)));
    match ((mid) as i128) {
        0 => '__kf_sw_1: {
            return ((b"CP\0".as_ptr()) as *const u8);
        },
        1 | 2 | 3 => '__kf_sw_1: {
            return a6xx_fault_block_uche(device, mid);
        },
        4 => '__kf_sw_1: {
            return ((b"CCU\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"CDP Prefetch\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"GPMU\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b"Unknown\0".as_ptr()) as *const u8);
}

// source line 1777
unsafe extern "C" fn a6xx_cp_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    if adreno_is_preemption_enabled(adreno_dev) {
        a6xx_preemption_trigger(adreno_dev, ((1 as i32)) != 0);
    }
    adreno_scheduler_queue(adreno_dev);
}

// source line 1790
unsafe extern "C" fn a6xx_gpc_err_int_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: GPC error\n\0".as_ptr()) as *const u8));
 };
    adreno_irqctrl(adreno_dev, (0 as i32));
    adreno_scheduler_fault(adreno_dev, (((1 as u64)) as u32));
}

// source line 1851
unsafe extern "C" fn a6xx_irq_poll_fence(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    let mut fence: u32 = 0 as u32;
    let mut fence_retries: u32 = (0 as u32);
    let mut a: u64 = 0 as u64;
    let mut b: u64 = 0 as u64;
    let mut c: u64 = 0 as u64;
    if (!(gmu_core_isenabled(device))) {
        return (0 as i32);
    }
    a = a6xx_read_alwayson(adreno_dev);
    kgsl_regread(device, (((146192 as i32)) as u32), (((&raw mut (fence))) as *mut u32));
    '__kf_loop_1: while ((fence) != ((0 as u32))) {
        b = a6xx_read_alwayson(adreno_dev);
        udelay((((1 as i32)) as u64));
        kgsl_regread(device, (((146192 as i32)) as u32), (((&raw mut (fence))) as *mut u32));
        if ((((fence_retries) == ((((100 as i32)) as u32)))) && (((fence) != ((0 as u32))))) {
            c = a6xx_read_alwayson(adreno_dev);
            kgsl_regread(device, (((146197 as i32)) as u32), (((&raw mut (status))) as *mut u32));
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_irq_poll_fence\0".as_ptr()) as *const u8))) != 0 {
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

// source line 1890
unsafe extern "C" fn a6xx_hwsched_irq_handler(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    a6xx_gpu_keepalive(adreno_dev, ((1 as i32)) != 0);
    kgsl_regread(device, (((513 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regwrite(device, (((55 as i32)) as u32), status);
    ret = adreno_irq_callbacks(adreno_dev, (((&raw const (a6xx_irq_funcs))) as *const adreno_irq_funcs), status);
    trace_kgsl_a5xx_irq_status(adreno_dev, status);
    if (!((((((adreno_gpu_fault(adreno_dev)) as u64)) & ((2 as u64)))) != 0)) {
        a6xx_gpu_keepalive(adreno_dev, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 1918
unsafe extern "C" fn a6xx_irq_handler(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        ret = (0 as u32);
        a6xx_gpu_keepalive(adreno_dev, ((1 as i32)) != 0);
        if (a6xx_irq_poll_fence(adreno_dev)) != 0 {
            adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
            break '__lbl_done;
        }
        kgsl_regread(device, (((513 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        kgsl_regwrite(device, (((55 as i32)) as u32), status);
        ret = adreno_irq_callbacks(adreno_dev, (((&raw const (a6xx_irq_funcs))) as *const adreno_irq_funcs), status);
        trace_kgsl_a5xx_irq_status(adreno_dev, status);
    } // label: done
    if (!((((((adreno_gpu_fault(adreno_dev)) as u64)) & ((2 as u64)))) != 0)) {
        a6xx_gpu_keepalive(adreno_dev, ((0 as i32)) != 0);
    }
    return ret;
    0 as u32
}

// source line 1952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_probe_common(mut pdev: *mut platform_device, mut adreno_dev: *mut adreno_device, mut chipid: u32, mut gpucore: *const adreno_gpu_core) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (*(gpucore)).gpudev;
    let mut ret: i32 = 0 as i32;
    (*(adreno_dev)).gpucore = gpucore;
    (*(adreno_dev)).chipid = chipid;
    adreno_reg_offset_init((*(gpudev)).reg_offsets);
    if (((((gmu_core_isenabled(device)) as i32)) != 0) && (((gpudev) != ((((&raw const (adreno_a6xx_rgmu_gpudev))) as *const adreno_gpudev))))) {
        ((*(device)).pwrctrl).cx_cfg_gdsc_offset = (((if (((adreno_is_a662(adreno_dev)) != 0) || ((adreno_is_a621(adreno_dev)) != 0)) { (156739 as i32) } else { (148508 as i32) })) as u32);
    }
    (*(adreno_dev)).hwcg_enabled = ((1 as i32)) != 0;
    (*(adreno_dev)).uche_client_pf = (((1 as i32)) as u32);
    ((*(adreno_dev)).preempt).preempt_level = (((1 as i32)) as u32);
    ((*(adreno_dev)).preempt).skipsaverestore = ((1 as i32)) != 0;
    ((*(adreno_dev)).preempt).usesgmem = ((1 as i32)) != 0;
    ret = adreno_device_probe(pdev, adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    a6xx_coresight_init(adreno_dev);
    return (0 as i32);
}

// source line 1986
unsafe extern "C" fn a6xx_probe(mut pdev: *mut platform_device, mut chipid: u32, mut gpucore: *const adreno_gpu_core) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    adreno_dev = ((of_device_get_match_data((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut adreno_device);
    memset(((adreno_dev) as *mut core::ffi::c_void), (0 as i32), (14560u64));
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
    timer_init_key((((&raw mut (*(device)).idle_timer)) as *mut timer_list), Some(kgsl_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).func = Some(kgsl_idle_check);
        }
    }
    return (0 as i32);
}

// source line 2042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_perfcounter_update(mut adreno_dev: *mut adreno_device, mut reg: *mut adreno_perfcount_register, mut update_reg: bool) -> i32 {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lock: *mut cpu_gpu_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_gpu_lock);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut reglist_size_dwords: u64 = 0 as u64;
    let mut lock_size_dwords: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    let mut select_reg_present: bool = false;
    let mut pending_pairs: u32 = 0 as u32;
    '__lbl_update: {
        ptr = (*((*(adreno_dev)).pwrup_reglist)).hostptr;
        lock = ((ptr) as *mut cpu_gpu_lock);
        data = (((((ptr) as *mut u8).wrapping_offset(((16u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
        reglist_size_dwords = { let __a: u64 = (*((*(adreno_dev)).pwrup_reglist)).size; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        lock_size_dwords = (4 as u64);
        offset = (0 as i32);
        select_reg_present = ((0 as i32)) != 0;
        pending_pairs = (((2 as i32)) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((((*(lock)).list_length) as i32)) >> (((1 as i32)) as u32))))) { break '__kf_loop_1; }
                if (((*(data).wrapping_offset((offset) as isize))) == ((*(reg)).select)) {
                    select_reg_present = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
                if (((*(data).wrapping_offset((offset) as isize))) == ((((1280 as i32)) as u32))) {
                    break '__kf_loop_1;
                }
                { let __old = offset; let __nv = __old.wrapping_add((2 as i32)); offset = __nv; __nv };
            }
        }
        if (((!(select_reg_present))) && (((((((((((offset) as u32)).wrapping_add(((pending_pairs).wrapping_mul((((2 as i32)) as u32)))))) as u64)).wrapping_add(lock_size_dwords))) >= (reglist_size_dwords)))) {
            return ((28 as i32)).wrapping_neg();
        }
        if (kgsl_hwlock(lock)) != 0 {
            kgsl_hwunlock(lock);
            return ((16 as i32)).wrapping_neg();
        }
        if select_reg_present {
            (*(data).wrapping_offset((((offset).wrapping_add((1 as i32)))) as isize)) = (*(reg)).countable;
            break '__lbl_update;
        }
        (*(data).wrapping_offset((offset) as isize)) = (*(reg)).select;
        (*(data).wrapping_offset((((offset).wrapping_add((1 as i32)))) as isize)) = (*(reg)).countable;
        (*(data).wrapping_offset((((offset).wrapping_add((2 as i32)))) as isize)) = (((1280 as i32)) as u32);
        (*(data).wrapping_offset((((offset).wrapping_add((3 as i32)))) as isize)) = (((1 as i32)) as u32);
        { let __lp = ((&raw mut (*(lock)).list_length)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u16)); *__lp = __nv; __nv };
    } // label: update
    if update_reg {
        kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (*(reg)).select, (*(reg)).countable);
    }
    kgsl_hwunlock(lock);
    return (0 as i32);
    0 as i32
}

// source line 2107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_read_alwayson(mut adreno_dev: *mut adreno_device) -> u64 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut lo: u32 = (0 as u32);
    let mut hi: u32 = (0 as u32);
    let mut tmp: u32 = (0 as u32);
    if (!(gmu_core_isenabled(device))) {
        kgsl_regread(device, (((2432 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
        kgsl_regread(device, (((2433 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    } else {
        gmu_core_regread(device, (((129161 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
        gmu_core_regread(device, (((129160 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
        gmu_core_regread(device, (((129161 as i32)) as u32), (((&raw mut (tmp))) as *mut u32));
        if ((hi) != (tmp)) {
            gmu_core_regread(device, (((129160 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
            hi = tmp;
        }
    }
    return ((((((hi) as u64)) << (((32 as i32)) as u32))) | (((lo) as u64)));
}

// source line 2133
unsafe extern "C" fn a6xx_remove(mut adreno_dev: *mut adreno_device) {
    if adreno_preemption_feature_set(adreno_dev) {
        timer_delete((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
    }
}

// source line 2139
unsafe extern "C" fn a6xx_read_bus_stats(mut device: *mut kgsl_device, mut stats: *mut kgsl_power_stats, mut busy: *mut adreno_busy_data) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ram_cycles: u64 = 0 as u64;
    let mut starved_ram: u64 = 0 as u64;
    ram_cycles = ((counter_delta(device, (*(adreno_dev)).ram_cycles_lo, (((&raw mut (*(busy)).bif_ram_cycles)) as *mut u32))) as u64);
    starved_ram = ((counter_delta(device, (*(adreno_dev)).starved_ram_lo, (((&raw mut (*(busy)).bif_starved_ram)) as *mut u32))) as u64);
    if (!((adreno_is_a630(adreno_dev)) != 0)) {
        { let __old = ram_cycles; let __nv = __old.wrapping_add(((counter_delta(device, (*(adreno_dev)).ram_cycles_lo_ch1_read, (((&raw mut (*(busy)).bif_ram_cycles_read_ch1)) as *mut u32))) as u64)); ram_cycles = __nv; __nv };
        { let __old = ram_cycles; let __nv = __old.wrapping_add(((counter_delta(device, (*(adreno_dev)).ram_cycles_lo_ch0_write, (((&raw mut (*(busy)).bif_ram_cycles_write_ch0)) as *mut u32))) as u64)); ram_cycles = __nv; __nv };
        { let __old = ram_cycles; let __nv = __old.wrapping_add(((counter_delta(device, (*(adreno_dev)).ram_cycles_lo_ch1_write, (((&raw mut (*(busy)).bif_ram_cycles_write_ch1)) as *mut u32))) as u64)); ram_cycles = __nv; __nv };
        { let __old = starved_ram; let __nv = __old.wrapping_add(((counter_delta(device, (*(adreno_dev)).starved_ram_lo_ch1, (((&raw mut (*(busy)).bif_starved_ram_ch1)) as *mut u32))) as u64)); starved_ram = __nv; __nv };
    }
    (*(stats)).ram_time = ram_cycles;
    (*(stats)).ram_wait = starved_ram;
}

// source line 2174
unsafe extern "C" fn a6xx_power_stats(mut adreno_dev: *mut adreno_device, mut stats: *mut kgsl_power_stats) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut busy: *mut adreno_busy_data = (((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data);
    let mut gpu_busy: i64 = ((counter_delta(device, (((129092 as i32)) as u32), (((&raw mut (*(busy)).gpu_busy)) as *mut u32))) as i64);
    { let __old = gpu_busy; let __nv = __old.wrapping_add(a6xx_read_throttling_counters(adreno_dev)); gpu_busy = __nv; __nv };
    if ((gpu_busy) < ((0 as i64))) {
        gpu_busy = (0 as i64);
    }
    (*(stats)).busy_time = ((((gpu_busy).wrapping_mul((((10 as i32)) as i64)))) as u64);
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
        a6xx_read_bus_stats(device, stats, busy);
    }
}

// source line 2207
unsafe extern "C" fn a6xx_dev_add_to_minidump(mut adreno_dev: *mut adreno_device) -> i32 {
    return kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_adreno_device\0".as_ptr()) as *const u8), ((adreno_dev) as *mut core::ffi::c_void), (14560u64));
}

// source line 2213
unsafe extern "C" fn a6xx_set_isdb_breakpoint_registers(mut adreno_dev: *mut adreno_device) {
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
        clk_disable_unprepare(clk);
        clk_put(clk);
        return;
    } // label: err
    (*(device)).force_panic = ((0 as i32)) != 0;
}

// source line 2258
unsafe extern "C" fn a619_holi_sptprac_enable(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut addr: *mut core::ffi::c_void = kgsl_regmap_virt((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((129232 as i32)) as u32));
    let mut val: u32 = 0 as u32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    kgsl_regwrite(device, (((108673 as i32)) as u32), (((7831552 as i32)) as u32));
    if ({ let mut __timeout_us: u64 = (((10000 as i32)) as u64);
let mut __sleep_us: u64 = (((10 as i32)) as u64);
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
        val = readl(((addr) as *const core::ffi::c_void));
        if ((((((val) as u64)) & ((8 as u64)))) == ((8 as u64))) {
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
___ret }) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"power on SPTPRAC fail\n\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    set_bit((((8 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 2282
unsafe extern "C" fn a619_holi_sptprac_disable(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut addr: *mut core::ffi::c_void = kgsl_regmap_virt((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((129232 as i32)) as u32));
    let mut val: u32 = 0 as u32;
    if (!(test_and_clear_bit((((8 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64)))) {
        return;
    }
    kgsl_regrmw(device, (((148483 as i32)) as u32), (0 as u32), (((2048 as u64)) as u32));
    kgsl_regwrite(device, (((108673 as i32)) as u32), (((7831553 as i32)) as u32));
    if ({ let mut __timeout_us: u64 = (((10000 as i32)) as u64);
let mut __sleep_us: u64 = (((10 as i32)) as u64);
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
        val = readl(((addr) as *const core::ffi::c_void));
        if ((((((val) as u64)) & ((4 as u64)))) == ((4 as u64))) {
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
___ret }) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"power off SPTPRAC fail\n\0".as_ptr()) as *const u8));
 };
    }
}

