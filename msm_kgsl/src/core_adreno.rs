// ===========================================================================
// LAYER 1: Module Core Logic — adreno
// Source: qcom/opensource/graphics-kernel/adreno.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t20_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_kgsl_t20_trace_gpu_frequency"]
    fn trace_gpu_frequency(state: u32, gpu_id: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t20_trace_kgsl_active_count"]
    fn trace_kgsl_active_count(device: *mut kgsl_device, ip: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t20_trace_kgsl_buslevel"]
    fn trace_kgsl_buslevel(device: *mut kgsl_device, pwrlevel: u32, bus: u32, avg_bw: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t20_trace_kgsl_constraint"]
    fn trace_kgsl_constraint(device: *mut kgsl_device, r#type: u32, value: u32, on: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t20_trace_kgsl_gpu_frequency"]
    fn trace_kgsl_gpu_frequency(gpu_freq: u32, gpu_id: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t20_trace_kgsl_pwrlevel"]
    fn trace_kgsl_pwrlevel(device: *mut kgsl_device, pwrlevel: u32, freq: u32, prev_pwrlevel: u32, prev_freq: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t20_trace_kgsl_user_pwrlevel_constraint"]
    fn trace_kgsl_user_pwrlevel_constraint(device: *mut kgsl_device, id: u32, r#type: u32, sub_type: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut device_3d0: adreno_device = unsafe { core::mem::zeroed() };
    pub static mut adreno_preemption_enable: bool = false;
    pub static mut kgsl_gpu_sku_override: u32 = (!((0 as u32)));
    pub static mut kgsl_gpu_speed_bin_override: u32 = (!((0 as u32)));
    #[unsafe(no_mangle)]
    pub static mut adreno_wake_nice: i32 = ((7 as i32)).wrapping_neg();
    #[unsafe(no_mangle)]
    pub static mut adreno_wake_timeout: u32 = (((100 as i32)) as u32);
    pub static adreno_input_ids: [input_device_id; 2] = unsafe { { let mut __init: [input_device_id; 2] = core::mem::zeroed();
__init[0].flags = (((16 as i32)) as u64);
__init[0].evbit[0] = (8 as u64);
__init[0].absbit[0] = (27021597764222976 as u64);
__init } };
    pub static mut adreno_input_handler: input_handler = unsafe { { let mut __init: input_handler = core::mem::zeroed();
__init.event = Some(adreno_input_event);
__init.connect = Some(adreno_input_connect);
__init.disconnect = Some(adreno_input_disconnect);
__init.name = ((b"kgsl\0".as_ptr()) as *const u8);
__init.id_table = (((&raw const (adreno_input_ids))) as *const input_device_id);
__init } };
    pub static mut adreno_gpulist: [*const adreno_gpu_core; 58] = unsafe { { let mut __init: [*const adreno_gpu_core; 58] = core::mem::zeroed();
__init[0] = (((&raw const (adreno_gpu_core_a306))) as *const adreno_gpu_core);
__init[1] = (((&raw const (adreno_gpu_core_a306a))) as *const adreno_gpu_core);
__init[2] = (((&raw const (adreno_gpu_core_a304))) as *const adreno_gpu_core);
__init[3] = (((&raw const (adreno_gpu_core_a405))) as *const adreno_gpu_core);
__init[4] = (((&raw const (adreno_gpu_core_a418))) as *const adreno_gpu_core);
__init[5] = (((&raw const (adreno_gpu_core_a420))) as *const adreno_gpu_core);
__init[6] = (((&raw const (adreno_gpu_core_a430))) as *const adreno_gpu_core);
__init[7] = (((&raw const (adreno_gpu_core_a530v1))) as *const adreno_gpu_core);
__init[8] = (((&raw const (adreno_gpu_core_a530v2).base)) as *const adreno_gpu_core);
__init[9] = (((&raw const (adreno_gpu_core_a530v3).base)) as *const adreno_gpu_core);
__init[10] = (((&raw const (adreno_gpu_core_a505).base)) as *const adreno_gpu_core);
__init[11] = (((&raw const (adreno_gpu_core_a506).base)) as *const adreno_gpu_core);
__init[12] = (((&raw const (adreno_gpu_core_a510).base)) as *const adreno_gpu_core);
__init[13] = (((&raw const (adreno_gpu_core_a540v1))) as *const adreno_gpu_core);
__init[14] = (((&raw const (adreno_gpu_core_a540v2).base)) as *const adreno_gpu_core);
__init[15] = (((&raw const (adreno_gpu_core_a512).base)) as *const adreno_gpu_core);
__init[16] = (((&raw const (adreno_gpu_core_a508).base)) as *const adreno_gpu_core);
__init[17] = (((&raw const (adreno_gpu_core_a630v1))) as *const adreno_gpu_core);
__init[18] = (((&raw const (adreno_gpu_core_a630v2).base)) as *const adreno_gpu_core);
__init[19] = (((&raw const (adreno_gpu_core_a615).base)) as *const adreno_gpu_core);
__init[20] = (((&raw const (adreno_gpu_core_a618).base)) as *const adreno_gpu_core);
__init[21] = (((&raw const (adreno_gpu_core_a619).base)) as *const adreno_gpu_core);
__init[22] = (((&raw const (adreno_gpu_core_a619_variant).base)) as *const adreno_gpu_core);
__init[23] = (((&raw const (adreno_gpu_core_a620).base)) as *const adreno_gpu_core);
__init[24] = (((&raw const (adreno_gpu_core_a621).base)) as *const adreno_gpu_core);
__init[25] = (((&raw const (adreno_gpu_core_a635).base)) as *const adreno_gpu_core);
__init[26] = (((&raw const (adreno_gpu_core_a640).base)) as *const adreno_gpu_core);
__init[27] = (((&raw const (adreno_gpu_core_a650).base)) as *const adreno_gpu_core);
__init[28] = (((&raw const (adreno_gpu_core_a650v2).base)) as *const adreno_gpu_core);
__init[29] = (((&raw const (adreno_gpu_core_a660).base)) as *const adreno_gpu_core);
__init[30] = (((&raw const (adreno_gpu_core_a660v2).base)) as *const adreno_gpu_core);
__init[31] = (((&raw const (adreno_gpu_core_a663).base)) as *const adreno_gpu_core);
__init[32] = (((&raw const (adreno_gpu_core_a680).base)) as *const adreno_gpu_core);
__init[33] = (((&raw const (adreno_gpu_core_a612).base)) as *const adreno_gpu_core);
__init[34] = (((&raw const (adreno_gpu_core_a616).base)) as *const adreno_gpu_core);
__init[35] = (((&raw const (adreno_gpu_core_a610).base)) as *const adreno_gpu_core);
__init[36] = (((&raw const (adreno_gpu_core_a611).base)) as *const adreno_gpu_core);
__init[37] = (((&raw const (adreno_gpu_core_a660_shima).base)) as *const adreno_gpu_core);
__init[38] = (((&raw const (adreno_gpu_core_gen6_3_26_0).base)) as *const adreno_gpu_core);
__init[39] = (((&raw const (adreno_gpu_core_a702).base)) as *const adreno_gpu_core);
__init[40] = (((&raw const (adreno_gpu_core_gen7_0_0).base)) as *const adreno_gpu_core);
__init[41] = (((&raw const (adreno_gpu_core_gen7_0_1).base)) as *const adreno_gpu_core);
__init[42] = (((&raw const (adreno_gpu_core_a662).base)) as *const adreno_gpu_core);
__init[43] = (((&raw const (adreno_gpu_core_gen7_2_0).base)) as *const adreno_gpu_core);
__init[44] = (((&raw const (adreno_gpu_core_gen7_2_1).base)) as *const adreno_gpu_core);
__init[45] = (((&raw const (adreno_gpu_core_gen7_3_0).base)) as *const adreno_gpu_core);
__init[46] = (((&raw const (adreno_gpu_core_gen7_4_0).base)) as *const adreno_gpu_core);
__init[47] = (((&raw const (adreno_gpu_core_gen7_6_0).base)) as *const adreno_gpu_core);
__init[48] = (((&raw const (adreno_gpu_core_gen7_9_0).base)) as *const adreno_gpu_core);
__init[49] = (((&raw const (adreno_gpu_core_gen7_9_1).base)) as *const adreno_gpu_core);
__init[50] = (((&raw const (adreno_gpu_core_gen7_14_0).base)) as *const adreno_gpu_core);
__init[51] = (((&raw const (adreno_gpu_core_gen7_11_0).base)) as *const adreno_gpu_core);
__init[52] = (((&raw const (adreno_gpu_core_gen7_17_0).base)) as *const adreno_gpu_core);
__init[53] = (((&raw const (adreno_gpu_core_gen8_0_0).base)) as *const adreno_gpu_core);
__init[54] = (((&raw const (adreno_gpu_core_gen8_0_1).base)) as *const adreno_gpu_core);
__init[55] = (((&raw const (adreno_gpu_core_gen8_3_0).base)) as *const adreno_gpu_core);
__init[56] = (((&raw const (adreno_gpu_core_gen8_4_0).base)) as *const adreno_gpu_core);
__init[57] = (((&raw const (adreno_gpu_core_gen8_6_0).base)) as *const adreno_gpu_core);
__init } };
    pub static adreno_gpu_core_a306: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((307 as i32)) as u32);
__init.core = (((4 as i32)) as u32);
__init.major = (0 as u32);
__init.minor = (((5 as i32)) as u32);
__init.patchid = (((!((0 as i32)))) as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a306a: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((308 as i32)) as u32);
__init.core = (((4 as i32)) as u32);
__init.major = (0 as u32);
__init.minor = (((5 as i32)) as u32);
__init.patchid = (((!((0 as i32)))) as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a304: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((304 as i32)) as u32);
__init.core = (((4 as i32)) as u32);
__init.major = (0 as u32);
__init.minor = (((5 as i32)) as u32);
__init.patchid = (((!((0 as i32)))) as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a405: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((405 as i32)) as u32);
__init.core = (((4 as i32)) as u32);
__init.major = (0 as u32);
__init.minor = (((5 as i32)) as u32);
__init.patchid = (((!((0 as i32)))) as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a418: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((418 as i32)) as u32);
__init.core = (((4 as i32)) as u32);
__init.major = (((1 as i32)) as u32);
__init.minor = (((8 as i32)) as u32);
__init.patchid = (((!((0 as i32)))) as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a420: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((420 as i32)) as u32);
__init.core = (((4 as i32)) as u32);
__init.major = (((2 as i32)) as u32);
__init.minor = (0 as u32);
__init.patchid = (((!((0 as i32)))) as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a430: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((430 as i32)) as u32);
__init.core = (((4 as i32)) as u32);
__init.major = (((3 as i32)) as u32);
__init.minor = (0 as u32);
__init.patchid = (((!((0 as i32)))) as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a530v1: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((530 as i32)) as u32);
__init.core = (((5 as i32)) as u32);
__init.major = (((3 as i32)) as u32);
__init.minor = (0 as u32);
__init.patchid = (0 as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a530v2: adreno_a5xx_core = unsafe { { let mut __init: adreno_a5xx_core = core::mem::zeroed();
__init.base.gpurev = (((530 as i32)) as u32);
__init.base.core = (((5 as i32)) as u32);
__init.base.major = (((3 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((1 as i32)) as u32);
__init.base.features = (15 as u64);
__init.base.gpudev = (((&raw const (adreno_a5xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a5xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((1048576 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.gpmu_tsens = (((393223 as i32)) as u32);
__init.max_power = (((5448 as i32)) as u32);
__init.pm4fw_name = ((b"a530_pm4.fw\0".as_ptr()) as *const u8);
__init.pfpfw_name = ((b"a530_pfp.fw\0".as_ptr()) as *const u8);
__init.gpmufw_name = ((b"a530_gpmu.fw2\0".as_ptr()) as *const u8);
__init.regfw_name = ((b"a530v2_seq.fw2\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a530_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a530_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((92 as u64)) as u32);
__init.vbif = (((&raw const (a530_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init.highest_bank_bit = (((15 as i32)) as u32);
__init } };
    pub static a530_hwcg_regs: [kgsl_regmap_list; 92] = unsafe { { let mut __init: [kgsl_regmap_list; 92] = core::mem::zeroed();
__init[0].offset = (((104 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((105 as i32)) as u32);
__init[1].val = (((35791394 as i32)) as u32);
__init[2].offset = (((106 as i32)) as u32);
__init[2].val = (((35791394 as i32)) as u32);
__init[3].offset = (((107 as i32)) as u32);
__init[3].val = (((35791394 as i32)) as u32);
__init[4].offset = (((108 as i32)) as u32);
__init[4].val = (((35791392 as i32)) as u32);
__init[5].offset = (((109 as i32)) as u32);
__init[5].val = (((35791392 as i32)) as u32);
__init[6].offset = (((110 as i32)) as u32);
__init[6].val = (((35791392 as i32)) as u32);
__init[7].offset = (((111 as i32)) as u32);
__init[7].val = (((35791392 as i32)) as u32);
__init[8].offset = (((112 as i32)) as u32);
__init[8].val = (((62415 as i32)) as u32);
__init[9].offset = (((113 as i32)) as u32);
__init[9].val = (((62415 as i32)) as u32);
__init[10].offset = (((114 as i32)) as u32);
__init[10].val = (((62415 as i32)) as u32);
__init[11].offset = (((115 as i32)) as u32);
__init[11].val = (((62415 as i32)) as u32);
__init[12].offset = (((116 as i32)) as u32);
__init[12].val = (((128 as i32)) as u32);
__init[13].offset = (((117 as i32)) as u32);
__init[13].val = (((128 as i32)) as u32);
__init[14].offset = (((118 as i32)) as u32);
__init[14].val = (((128 as i32)) as u32);
__init[15].offset = (((119 as i32)) as u32);
__init[15].val = (((128 as i32)) as u32);
__init[16].offset = (((74 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((75 as i32)) as u32);
__init[17].val = (((572662306 as i32)) as u32);
__init[18].offset = (((76 as i32)) as u32);
__init[18].val = (((572662306 as i32)) as u32);
__init[19].offset = (((77 as i32)) as u32);
__init[19].val = (((572662306 as i32)) as u32);
__init[20].offset = (((78 as i32)) as u32);
__init[20].val = (((572662306 as i32)) as u32);
__init[21].offset = (((79 as i32)) as u32);
__init[21].val = (((572662306 as i32)) as u32);
__init[22].offset = (((80 as i32)) as u32);
__init[22].val = (((572662306 as i32)) as u32);
__init[23].offset = (((81 as i32)) as u32);
__init[23].val = (((572662306 as i32)) as u32);
__init[24].offset = (((82 as i32)) as u32);
__init[24].val = (((8738 as i32)) as u32);
__init[25].offset = (((83 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((84 as i32)) as u32);
__init[26].val = (((8738 as i32)) as u32);
__init[27].offset = (((85 as i32)) as u32);
__init[27].val = (((8738 as i32)) as u32);
__init[28].offset = (((176 as i32)) as u32);
__init[28].val = (((2004318071 as i32)) as u32);
__init[29].offset = (((177 as i32)) as u32);
__init[29].val = (((2004318071 as i32)) as u32);
__init[30].offset = (((178 as i32)) as u32);
__init[30].val = (((2004318071 as i32)) as u32);
__init[31].offset = (((179 as i32)) as u32);
__init[31].val = (((2004318071 as i32)) as u32);
__init[32].offset = (((180 as i32)) as u32);
__init[32].val = (((2004318071 as i32)) as u32);
__init[33].offset = (((181 as i32)) as u32);
__init[33].val = (((2004318071 as i32)) as u32);
__init[34].offset = (((182 as i32)) as u32);
__init[34].val = (((2004318071 as i32)) as u32);
__init[35].offset = (((183 as i32)) as u32);
__init[35].val = (((2004318071 as i32)) as u32);
__init[36].offset = (((184 as i32)) as u32);
__init[36].val = (((30583 as i32)) as u32);
__init[37].offset = (((185 as i32)) as u32);
__init[37].val = (((30583 as i32)) as u32);
__init[38].offset = (((186 as i32)) as u32);
__init[38].val = (((30583 as i32)) as u32);
__init[39].offset = (((187 as i32)) as u32);
__init[39].val = (((30583 as i32)) as u32);
__init[40].offset = (((164 as i32)) as u32);
__init[40].val = (((286331153 as i32)) as u32);
__init[41].offset = (((165 as i32)) as u32);
__init[41].val = (((286331153 as i32)) as u32);
__init[42].offset = (((166 as i32)) as u32);
__init[42].val = (((286331153 as i32)) as u32);
__init[43].offset = (((167 as i32)) as u32);
__init[43].val = (((286331153 as i32)) as u32);
__init[44].offset = (((168 as i32)) as u32);
__init[44].val = (((286331153 as i32)) as u32);
__init[45].offset = (((169 as i32)) as u32);
__init[45].val = (((286331153 as i32)) as u32);
__init[46].offset = (((170 as i32)) as u32);
__init[46].val = (((286331153 as i32)) as u32);
__init[47].offset = (((171 as i32)) as u32);
__init[47].val = (((286331153 as i32)) as u32);
__init[48].offset = (((172 as i32)) as u32);
__init[48].val = (((4369 as i32)) as u32);
__init[49].offset = (((173 as i32)) as u32);
__init[49].val = (((4369 as i32)) as u32);
__init[50].offset = (((174 as i32)) as u32);
__init[50].val = (((4369 as i32)) as u32);
__init[51].offset = (((175 as i32)) as u32);
__init[51].val = (((4369 as i32)) as u32);
__init[52].offset = (((90 as i32)) as u32);
__init[52].val = (((572662306 as i32)) as u32);
__init[53].offset = (((91 as i32)) as u32);
__init[53].val = (((572662306 as i32)) as u32);
__init[54].offset = (((92 as i32)) as u32);
__init[54].val = (((572662306 as i32)) as u32);
__init[55].offset = (((93 as i32)) as u32);
__init[55].val = (((2236962 as i32)) as u32);
__init[56].offset = (((94 as i32)) as u32);
__init[56].val = (((4473924 as i32)) as u32);
__init[57].offset = (((95 as i32)) as u32);
__init[57].val = (((2 as i32)) as u32);
__init[58].offset = (((120 as i32)) as u32);
__init[58].val = (((572662306 as i32)) as u32);
__init[59].offset = (((121 as i32)) as u32);
__init[59].val = (((572662306 as i32)) as u32);
__init[60].offset = (((122 as i32)) as u32);
__init[60].val = (((572662306 as i32)) as u32);
__init[61].offset = (((123 as i32)) as u32);
__init[61].val = (((572662306 as i32)) as u32);
__init[62].offset = (((124 as i32)) as u32);
__init[62].val = (((2236962 as i32)) as u32);
__init[63].offset = (((125 as i32)) as u32);
__init[63].val = (((2236962 as i32)) as u32);
__init[64].offset = (((126 as i32)) as u32);
__init[64].val = (((2236962 as i32)) as u32);
__init[65].offset = (((127 as i32)) as u32);
__init[65].val = (((2236962 as i32)) as u32);
__init[66].offset = (((130 as i32)) as u32);
__init[66].val = (((139808 as i32)) as u32);
__init[67].offset = (((131 as i32)) as u32);
__init[67].val = (((139808 as i32)) as u32);
__init[68].offset = (((132 as i32)) as u32);
__init[68].val = (((139808 as i32)) as u32);
__init[69].offset = (((133 as i32)) as u32);
__init[69].val = (((139808 as i32)) as u32);
__init[70].offset = (((138 as i32)) as u32);
__init[70].val = (((89268770 as i32)) as u32);
__init[71].offset = (((139 as i32)) as u32);
__init[71].val = (((5264725 as i32)) as u32);
__init[72].offset = (((134 as i32)) as u32);
__init[72].val = (((67372036 as i32)) as u32);
__init[73].offset = (((135 as i32)) as u32);
__init[73].val = (((67372036 as i32)) as u32);
__init[74].offset = (((136 as i32)) as u32);
__init[74].val = (((67372036 as i32)) as u32);
__init[75].offset = (((137 as i32)) as u32);
__init[75].val = (((67372036 as i32)) as u32);
__init[76].offset = (((128 as i32)) as u32);
__init[76].val = (((121913412 as i32)) as u32);
__init[77].offset = (((140 as i32)) as u32);
__init[77].val = (((2 as i32)) as u32);
__init[78].offset = (((141 as i32)) as u32);
__init[78].val = (((2 as i32)) as u32);
__init[79].offset = (((142 as i32)) as u32);
__init[79].val = (((2 as i32)) as u32);
__init[80].offset = (((143 as i32)) as u32);
__init[80].val = (((2 as i32)) as u32);
__init[81].offset = (((129 as i32)) as u32);
__init[81].val = (((65553 as i32)) as u32);
__init[82].offset = (((99 as i32)) as u32);
__init[82].val = (((69345826 as i32)) as u32);
__init[83].offset = (((96 as i32)) as u32);
__init[83].val = (((35791394 as i32)) as u32);
__init[84].offset = (((145 as i32)) as u32);
__init[84].val = (((8738 as i32)) as u32);
__init[85].offset = (((100 as i32)) as u32);
__init[85].val = (0 as u32);
__init[86].offset = (((98 as i32)) as u32);
__init[86].val = (((68173828 as i32)) as u32);
__init[87].offset = (((144 as i32)) as u32);
__init[87].val = (0 as u32);
__init[88].offset = (((102 as i32)) as u32);
__init[88].val = (0 as u32);
__init[89].offset = (((101 as i32)) as u32);
__init[89].val = (((16384 as i32)) as u32);
__init[90].offset = (((97 as i32)) as u32);
__init[90].val = (((512 as i32)) as u32);
__init[91].offset = (((146 as i32)) as u32);
__init[91].val = (((8738 as i32)) as u32);
__init } };
    pub static a530_vbif_regs: [kgsl_regmap_list; 1] = unsafe { { let mut __init: [kgsl_regmap_list; 1] = core::mem::zeroed();
__init[0].offset = (((12361 as i32)) as u32);
__init[0].val = (((3 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a530v3: adreno_a5xx_core = unsafe { { let mut __init: adreno_a5xx_core = core::mem::zeroed();
__init.base.gpurev = (((530 as i32)) as u32);
__init.base.core = (((5 as i32)) as u32);
__init.base.major = (((3 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (15 as u64);
__init.base.gpudev = (((&raw const (adreno_a5xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a5xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((1048576 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.gpmu_tsens = (((393223 as i32)) as u32);
__init.max_power = (((5448 as i32)) as u32);
__init.pm4fw_name = ((b"a530_pm4.fw\0".as_ptr()) as *const u8);
__init.pfpfw_name = ((b"a530_pfp.fw\0".as_ptr()) as *const u8);
__init.gpmufw_name = ((b"a530v3_gpmu.fw2\0".as_ptr()) as *const u8);
__init.regfw_name = ((b"a530v3_seq.fw2\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a530_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a530_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((92 as u64)) as u32);
__init.vbif = (((&raw const (a530_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init.highest_bank_bit = (((15 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a505: adreno_a5xx_core = unsafe { { let mut __init: adreno_a5xx_core = core::mem::zeroed();
__init.base.gpurev = (((505 as i32)) as u32);
__init.base.core = (((5 as i32)) as u32);
__init.base.major = (0 as u32);
__init.base.minor = (((5 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (4 as u64);
__init.base.gpudev = (((&raw const (adreno_a5xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a5xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((139264 as i32)) as u64);
__init.base.bus_width = (((16 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.pm4fw_name = ((b"a530_pm4.fw\0".as_ptr()) as *const u8);
__init.pfpfw_name = ((b"a530_pfp.fw\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a50x_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((38 as u64)) as u32);
__init.vbif = (((&raw const (a530_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init } };
    pub static a50x_hwcg_regs: [kgsl_regmap_list; 38] = unsafe { { let mut __init: [kgsl_regmap_list; 38] = core::mem::zeroed();
__init[0].offset = (((104 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((108 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((112 as i32)) as u32);
__init[2].val = (((62415 as i32)) as u32);
__init[3].offset = (((116 as i32)) as u32);
__init[3].val = (((128 as i32)) as u32);
__init[4].offset = (((74 as i32)) as u32);
__init[4].val = (((572662306 as i32)) as u32);
__init[5].offset = (((78 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((82 as i32)) as u32);
__init[6].val = (((8738 as i32)) as u32);
__init[7].offset = (((176 as i32)) as u32);
__init[7].val = (((2004318071 as i32)) as u32);
__init[8].offset = (((180 as i32)) as u32);
__init[8].val = (((2004318071 as i32)) as u32);
__init[9].offset = (((184 as i32)) as u32);
__init[9].val = (((30583 as i32)) as u32);
__init[10].offset = (((164 as i32)) as u32);
__init[10].val = (((286331153 as i32)) as u32);
__init[11].offset = (((168 as i32)) as u32);
__init[11].val = (((286331153 as i32)) as u32);
__init[12].offset = (((172 as i32)) as u32);
__init[12].val = (((4369 as i32)) as u32);
__init[13].offset = (((91 as i32)) as u32);
__init[13].val = (((572662306 as i32)) as u32);
__init[14].offset = (((92 as i32)) as u32);
__init[14].val = (((572662306 as i32)) as u32);
__init[15].offset = (((93 as i32)) as u32);
__init[15].val = (((2236962 as i32)) as u32);
__init[16].offset = (((90 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((94 as i32)) as u32);
__init[17].val = (((16777204 as i32)) as u32);
__init[18].offset = (((95 as i32)) as u32);
__init[18].val = (((2 as i32)) as u32);
__init[19].offset = (((120 as i32)) as u32);
__init[19].val = (((572662306 as i32)) as u32);
__init[20].offset = (((124 as i32)) as u32);
__init[20].val = (((2236962 as i32)) as u32);
__init[21].offset = (((130 as i32)) as u32);
__init[21].val = (((139808 as i32)) as u32);
__init[22].offset = (((138 as i32)) as u32);
__init[22].val = (((89268770 as i32)) as u32);
__init[23].offset = (((139 as i32)) as u32);
__init[23].val = (((5264725 as i32)) as u32);
__init[24].offset = (((134 as i32)) as u32);
__init[24].val = (((67372036 as i32)) as u32);
__init[25].offset = (((128 as i32)) as u32);
__init[25].val = (((121913412 as i32)) as u32);
__init[26].offset = (((140 as i32)) as u32);
__init[26].val = (((2 as i32)) as u32);
__init[27].offset = (((129 as i32)) as u32);
__init[27].val = (((65553 as i32)) as u32);
__init[28].offset = (((99 as i32)) as u32);
__init[28].val = (((69345826 as i32)) as u32);
__init[29].offset = (((96 as i32)) as u32);
__init[29].val = (((35791394 as i32)) as u32);
__init[30].offset = (((145 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((100 as i32)) as u32);
__init[31].val = (0 as u32);
__init[32].offset = (((98 as i32)) as u32);
__init[32].val = (((68173828 as i32)) as u32);
__init[33].offset = (((144 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((102 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((101 as i32)) as u32);
__init[35].val = (((16384 as i32)) as u32);
__init[36].offset = (((97 as i32)) as u32);
__init[36].val = (((512 as i32)) as u32);
__init[37].offset = (((146 as i32)) as u32);
__init[37].val = (((8738 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a506: adreno_a5xx_core = unsafe { { let mut __init: adreno_a5xx_core = core::mem::zeroed();
__init.base.gpurev = (((506 as i32)) as u32);
__init.base.core = (((5 as i32)) as u32);
__init.base.major = (0 as u32);
__init.base.minor = (((6 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (22 as u64);
__init.base.gpudev = (((&raw const (adreno_a5xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a5xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((139264 as i32)) as u64);
__init.base.bus_width = (((16 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.pm4fw_name = ((b"a530_pm4.fw\0".as_ptr()) as *const u8);
__init.pfpfw_name = ((b"a530_pfp.fw\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a506_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a50x_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((38 as u64)) as u32);
__init.vbif = (((&raw const (a530_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a510: adreno_a5xx_core = unsafe { { let mut __init: adreno_a5xx_core = core::mem::zeroed();
__init.base.gpurev = (((510 as i32)) as u32);
__init.base.core = (((5 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.gpudev = (((&raw const (adreno_a5xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a5xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((262144 as i32)) as u64);
__init.base.bus_width = (((16 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.pm4fw_name = ((b"a530_pm4.fw\0".as_ptr()) as *const u8);
__init.pfpfw_name = ((b"a530_pfp.fw\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a510_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((56 as u64)) as u32);
__init.vbif = (((&raw const (a530_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init } };
    pub static a510_hwcg_regs: [kgsl_regmap_list; 56] = unsafe { { let mut __init: [kgsl_regmap_list; 56] = core::mem::zeroed();
__init[0].offset = (((104 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((105 as i32)) as u32);
__init[1].val = (((35791394 as i32)) as u32);
__init[2].offset = (((108 as i32)) as u32);
__init[2].val = (((35791392 as i32)) as u32);
__init[3].offset = (((109 as i32)) as u32);
__init[3].val = (((35791392 as i32)) as u32);
__init[4].offset = (((112 as i32)) as u32);
__init[4].val = (((62415 as i32)) as u32);
__init[5].offset = (((113 as i32)) as u32);
__init[5].val = (((62415 as i32)) as u32);
__init[6].offset = (((116 as i32)) as u32);
__init[6].val = (((128 as i32)) as u32);
__init[7].offset = (((117 as i32)) as u32);
__init[7].val = (((128 as i32)) as u32);
__init[8].offset = (((74 as i32)) as u32);
__init[8].val = (((572662306 as i32)) as u32);
__init[9].offset = (((75 as i32)) as u32);
__init[9].val = (((572662306 as i32)) as u32);
__init[10].offset = (((78 as i32)) as u32);
__init[10].val = (((572662306 as i32)) as u32);
__init[11].offset = (((79 as i32)) as u32);
__init[11].val = (((572662306 as i32)) as u32);
__init[12].offset = (((82 as i32)) as u32);
__init[12].val = (((8738 as i32)) as u32);
__init[13].offset = (((83 as i32)) as u32);
__init[13].val = (((8738 as i32)) as u32);
__init[14].offset = (((176 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((177 as i32)) as u32);
__init[15].val = (((2004318071 as i32)) as u32);
__init[16].offset = (((180 as i32)) as u32);
__init[16].val = (((2004318071 as i32)) as u32);
__init[17].offset = (((181 as i32)) as u32);
__init[17].val = (((2004318071 as i32)) as u32);
__init[18].offset = (((184 as i32)) as u32);
__init[18].val = (((30583 as i32)) as u32);
__init[19].offset = (((185 as i32)) as u32);
__init[19].val = (((30583 as i32)) as u32);
__init[20].offset = (((164 as i32)) as u32);
__init[20].val = (((286331153 as i32)) as u32);
__init[21].offset = (((165 as i32)) as u32);
__init[21].val = (((286331153 as i32)) as u32);
__init[22].offset = (((168 as i32)) as u32);
__init[22].val = (((286331153 as i32)) as u32);
__init[23].offset = (((169 as i32)) as u32);
__init[23].val = (((286331153 as i32)) as u32);
__init[24].offset = (((172 as i32)) as u32);
__init[24].val = (((4369 as i32)) as u32);
__init[25].offset = (((173 as i32)) as u32);
__init[25].val = (((4369 as i32)) as u32);
__init[26].offset = (((90 as i32)) as u32);
__init[26].val = (((572662306 as i32)) as u32);
__init[27].offset = (((91 as i32)) as u32);
__init[27].val = (((572662306 as i32)) as u32);
__init[28].offset = (((92 as i32)) as u32);
__init[28].val = (((572662306 as i32)) as u32);
__init[29].offset = (((93 as i32)) as u32);
__init[29].val = (((2236962 as i32)) as u32);
__init[30].offset = (((94 as i32)) as u32);
__init[30].val = (((4473924 as i32)) as u32);
__init[31].offset = (((95 as i32)) as u32);
__init[31].val = (((2 as i32)) as u32);
__init[32].offset = (((120 as i32)) as u32);
__init[32].val = (((572662306 as i32)) as u32);
__init[33].offset = (((121 as i32)) as u32);
__init[33].val = (((572662306 as i32)) as u32);
__init[34].offset = (((124 as i32)) as u32);
__init[34].val = (((2236962 as i32)) as u32);
__init[35].offset = (((125 as i32)) as u32);
__init[35].val = (((2236962 as i32)) as u32);
__init[36].offset = (((130 as i32)) as u32);
__init[36].val = (((139808 as i32)) as u32);
__init[37].offset = (((131 as i32)) as u32);
__init[37].val = (((139808 as i32)) as u32);
__init[38].offset = (((138 as i32)) as u32);
__init[38].val = (((89268770 as i32)) as u32);
__init[39].offset = (((139 as i32)) as u32);
__init[39].val = (((5264725 as i32)) as u32);
__init[40].offset = (((134 as i32)) as u32);
__init[40].val = (((67372036 as i32)) as u32);
__init[41].offset = (((135 as i32)) as u32);
__init[41].val = (((67372036 as i32)) as u32);
__init[42].offset = (((128 as i32)) as u32);
__init[42].val = (((121913412 as i32)) as u32);
__init[43].offset = (((140 as i32)) as u32);
__init[43].val = (((2 as i32)) as u32);
__init[44].offset = (((141 as i32)) as u32);
__init[44].val = (((2 as i32)) as u32);
__init[45].offset = (((129 as i32)) as u32);
__init[45].val = (((65553 as i32)) as u32);
__init[46].offset = (((99 as i32)) as u32);
__init[46].val = (((69345826 as i32)) as u32);
__init[47].offset = (((96 as i32)) as u32);
__init[47].val = (((35791394 as i32)) as u32);
__init[48].offset = (((145 as i32)) as u32);
__init[48].val = (((8738 as i32)) as u32);
__init[49].offset = (((100 as i32)) as u32);
__init[49].val = (0 as u32);
__init[50].offset = (((98 as i32)) as u32);
__init[50].val = (((68173828 as i32)) as u32);
__init[51].offset = (((144 as i32)) as u32);
__init[51].val = (0 as u32);
__init[52].offset = (((102 as i32)) as u32);
__init[52].val = (0 as u32);
__init[53].offset = (((101 as i32)) as u32);
__init[53].val = (((16384 as i32)) as u32);
__init[54].offset = (((97 as i32)) as u32);
__init[54].val = (((512 as i32)) as u32);
__init[55].offset = (((146 as i32)) as u32);
__init[55].val = (((8738 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a540v1: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((540 as i32)) as u32);
__init.core = (((5 as i32)) as u32);
__init.major = (((4 as i32)) as u32);
__init.minor = (0 as u32);
__init.patchid = (0 as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a540v2: adreno_a5xx_core = unsafe { { let mut __init: adreno_a5xx_core = core::mem::zeroed();
__init.base.gpurev = (((540 as i32)) as u32);
__init.base.core = (((5 as i32)) as u32);
__init.base.major = (((4 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (7 as u64);
__init.base.gpudev = (((&raw const (adreno_a5xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a5xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((1048576 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.gpmu_tsens = (((786445 as i32)) as u32);
__init.max_power = (((5448 as i32)) as u32);
__init.pm4fw_name = ((b"a530_pm4.fw\0".as_ptr()) as *const u8);
__init.pfpfw_name = ((b"a530_pfp.fw\0".as_ptr()) as *const u8);
__init.gpmufw_name = ((b"a540_gpmu.fw2\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a540_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a540_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((95 as u64)) as u32);
__init.vbif = (((&raw const (a540_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((2 as u64)) as u32);
__init.highest_bank_bit = (((15 as i32)) as u32);
__init } };
    pub static a540_hwcg_regs: [kgsl_regmap_list; 95] = unsafe { { let mut __init: [kgsl_regmap_list; 95] = core::mem::zeroed();
__init[0].offset = (((104 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((105 as i32)) as u32);
__init[1].val = (((35791394 as i32)) as u32);
__init[2].offset = (((106 as i32)) as u32);
__init[2].val = (((35791394 as i32)) as u32);
__init[3].offset = (((107 as i32)) as u32);
__init[3].val = (((35791394 as i32)) as u32);
__init[4].offset = (((108 as i32)) as u32);
__init[4].val = (((35791392 as i32)) as u32);
__init[5].offset = (((109 as i32)) as u32);
__init[5].val = (((35791392 as i32)) as u32);
__init[6].offset = (((110 as i32)) as u32);
__init[6].val = (((35791392 as i32)) as u32);
__init[7].offset = (((111 as i32)) as u32);
__init[7].val = (((35791392 as i32)) as u32);
__init[8].offset = (((112 as i32)) as u32);
__init[8].val = (((62415 as i32)) as u32);
__init[9].offset = (((113 as i32)) as u32);
__init[9].val = (((62415 as i32)) as u32);
__init[10].offset = (((114 as i32)) as u32);
__init[10].val = (((62415 as i32)) as u32);
__init[11].offset = (((115 as i32)) as u32);
__init[11].val = (((62415 as i32)) as u32);
__init[12].offset = (((116 as i32)) as u32);
__init[12].val = (((128 as i32)) as u32);
__init[13].offset = (((117 as i32)) as u32);
__init[13].val = (((128 as i32)) as u32);
__init[14].offset = (((118 as i32)) as u32);
__init[14].val = (((128 as i32)) as u32);
__init[15].offset = (((119 as i32)) as u32);
__init[15].val = (((128 as i32)) as u32);
__init[16].offset = (((74 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((75 as i32)) as u32);
__init[17].val = (((572662306 as i32)) as u32);
__init[18].offset = (((76 as i32)) as u32);
__init[18].val = (((572662306 as i32)) as u32);
__init[19].offset = (((77 as i32)) as u32);
__init[19].val = (((572662306 as i32)) as u32);
__init[20].offset = (((78 as i32)) as u32);
__init[20].val = (((572662306 as i32)) as u32);
__init[21].offset = (((79 as i32)) as u32);
__init[21].val = (((572662306 as i32)) as u32);
__init[22].offset = (((80 as i32)) as u32);
__init[22].val = (((572662306 as i32)) as u32);
__init[23].offset = (((81 as i32)) as u32);
__init[23].val = (((572662306 as i32)) as u32);
__init[24].offset = (((82 as i32)) as u32);
__init[24].val = (((8738 as i32)) as u32);
__init[25].offset = (((83 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((84 as i32)) as u32);
__init[26].val = (((8738 as i32)) as u32);
__init[27].offset = (((85 as i32)) as u32);
__init[27].val = (((8738 as i32)) as u32);
__init[28].offset = (((176 as i32)) as u32);
__init[28].val = (((2004318071 as i32)) as u32);
__init[29].offset = (((177 as i32)) as u32);
__init[29].val = (((2004318071 as i32)) as u32);
__init[30].offset = (((178 as i32)) as u32);
__init[30].val = (((2004318071 as i32)) as u32);
__init[31].offset = (((179 as i32)) as u32);
__init[31].val = (((2004318071 as i32)) as u32);
__init[32].offset = (((180 as i32)) as u32);
__init[32].val = (((2004318071 as i32)) as u32);
__init[33].offset = (((181 as i32)) as u32);
__init[33].val = (((2004318071 as i32)) as u32);
__init[34].offset = (((182 as i32)) as u32);
__init[34].val = (((2004318071 as i32)) as u32);
__init[35].offset = (((183 as i32)) as u32);
__init[35].val = (((2004318071 as i32)) as u32);
__init[36].offset = (((184 as i32)) as u32);
__init[36].val = (((30583 as i32)) as u32);
__init[37].offset = (((185 as i32)) as u32);
__init[37].val = (((30583 as i32)) as u32);
__init[38].offset = (((186 as i32)) as u32);
__init[38].val = (((30583 as i32)) as u32);
__init[39].offset = (((187 as i32)) as u32);
__init[39].val = (((30583 as i32)) as u32);
__init[40].offset = (((164 as i32)) as u32);
__init[40].val = (((286331153 as i32)) as u32);
__init[41].offset = (((165 as i32)) as u32);
__init[41].val = (((286331153 as i32)) as u32);
__init[42].offset = (((166 as i32)) as u32);
__init[42].val = (((286331153 as i32)) as u32);
__init[43].offset = (((167 as i32)) as u32);
__init[43].val = (((286331153 as i32)) as u32);
__init[44].offset = (((168 as i32)) as u32);
__init[44].val = (((286331153 as i32)) as u32);
__init[45].offset = (((169 as i32)) as u32);
__init[45].val = (((286331153 as i32)) as u32);
__init[46].offset = (((170 as i32)) as u32);
__init[46].val = (((286331153 as i32)) as u32);
__init[47].offset = (((171 as i32)) as u32);
__init[47].val = (((286331153 as i32)) as u32);
__init[48].offset = (((172 as i32)) as u32);
__init[48].val = (((4369 as i32)) as u32);
__init[49].offset = (((173 as i32)) as u32);
__init[49].val = (((4369 as i32)) as u32);
__init[50].offset = (((174 as i32)) as u32);
__init[50].val = (((4369 as i32)) as u32);
__init[51].offset = (((175 as i32)) as u32);
__init[51].val = (((4369 as i32)) as u32);
__init[52].offset = (((90 as i32)) as u32);
__init[52].val = (((572662306 as i32)) as u32);
__init[53].offset = (((91 as i32)) as u32);
__init[53].val = (((572662306 as i32)) as u32);
__init[54].offset = (((92 as i32)) as u32);
__init[54].val = (((572662306 as i32)) as u32);
__init[55].offset = (((93 as i32)) as u32);
__init[55].val = (((2236962 as i32)) as u32);
__init[56].offset = (((94 as i32)) as u32);
__init[56].val = (((4473924 as i32)) as u32);
__init[57].offset = (((95 as i32)) as u32);
__init[57].val = (((2 as i32)) as u32);
__init[58].offset = (((120 as i32)) as u32);
__init[58].val = (((572662306 as i32)) as u32);
__init[59].offset = (((121 as i32)) as u32);
__init[59].val = (((572662306 as i32)) as u32);
__init[60].offset = (((122 as i32)) as u32);
__init[60].val = (((572662306 as i32)) as u32);
__init[61].offset = (((123 as i32)) as u32);
__init[61].val = (((572662306 as i32)) as u32);
__init[62].offset = (((124 as i32)) as u32);
__init[62].val = (((2236962 as i32)) as u32);
__init[63].offset = (((125 as i32)) as u32);
__init[63].val = (((2236962 as i32)) as u32);
__init[64].offset = (((126 as i32)) as u32);
__init[64].val = (((2236962 as i32)) as u32);
__init[65].offset = (((127 as i32)) as u32);
__init[65].val = (((2236962 as i32)) as u32);
__init[66].offset = (((130 as i32)) as u32);
__init[66].val = (((139808 as i32)) as u32);
__init[67].offset = (((131 as i32)) as u32);
__init[67].val = (((139808 as i32)) as u32);
__init[68].offset = (((132 as i32)) as u32);
__init[68].val = (((139808 as i32)) as u32);
__init[69].offset = (((133 as i32)) as u32);
__init[69].val = (((139808 as i32)) as u32);
__init[70].offset = (((138 as i32)) as u32);
__init[70].val = (((89268770 as i32)) as u32);
__init[71].offset = (((139 as i32)) as u32);
__init[71].val = (((5264725 as i32)) as u32);
__init[72].offset = (((134 as i32)) as u32);
__init[72].val = (((67372036 as i32)) as u32);
__init[73].offset = (((135 as i32)) as u32);
__init[73].val = (((67372036 as i32)) as u32);
__init[74].offset = (((136 as i32)) as u32);
__init[74].val = (((67372036 as i32)) as u32);
__init[75].offset = (((137 as i32)) as u32);
__init[75].val = (((67372036 as i32)) as u32);
__init[76].offset = (((128 as i32)) as u32);
__init[76].val = (((121913412 as i32)) as u32);
__init[77].offset = (((140 as i32)) as u32);
__init[77].val = (((2 as i32)) as u32);
__init[78].offset = (((141 as i32)) as u32);
__init[78].val = (((2 as i32)) as u32);
__init[79].offset = (((142 as i32)) as u32);
__init[79].val = (((2 as i32)) as u32);
__init[80].offset = (((143 as i32)) as u32);
__init[80].val = (((2 as i32)) as u32);
__init[81].offset = (((129 as i32)) as u32);
__init[81].val = (((65553 as i32)) as u32);
__init[82].offset = (((99 as i32)) as u32);
__init[82].val = (((69345826 as i32)) as u32);
__init[83].offset = (((96 as i32)) as u32);
__init[83].val = (((35791394 as i32)) as u32);
__init[84].offset = (((145 as i32)) as u32);
__init[84].val = (((8738 as i32)) as u32);
__init[85].offset = (((100 as i32)) as u32);
__init[85].val = (0 as u32);
__init[86].offset = (((98 as i32)) as u32);
__init[86].val = (((68173828 as i32)) as u32);
__init[87].offset = (((144 as i32)) as u32);
__init[87].val = (0 as u32);
__init[88].offset = (((102 as i32)) as u32);
__init[88].val = (0 as u32);
__init[89].offset = (((101 as i32)) as u32);
__init[89].val = (((16384 as i32)) as u32);
__init[90].offset = (((97 as i32)) as u32);
__init[90].val = (((512 as i32)) as u32);
__init[91].offset = (((146 as i32)) as u32);
__init[91].val = (((8738 as i32)) as u32);
__init[92].offset = (((202 as i32)) as u32);
__init[92].val = (((546 as i32)) as u32);
__init[93].offset = (((201 as i32)) as u32);
__init[93].val = (((1904 as i32)) as u32);
__init[94].offset = (((202 as i32)) as u32);
__init[94].val = (((4 as i32)) as u32);
__init } };
    pub static a540_vbif_regs: [kgsl_regmap_list; 2] = unsafe { { let mut __init: [kgsl_regmap_list; 2] = core::mem::zeroed();
__init[0].offset = (((12361 as i32)) as u32);
__init[0].val = (((3 as i32)) as u32);
__init[1].offset = (((12330 as i32)) as u32);
__init[1].val = (((9 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a512: adreno_a5xx_core = unsafe { { let mut __init: adreno_a5xx_core = core::mem::zeroed();
__init.base.gpurev = (((512 as i32)) as u32);
__init.base.core = (((5 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (((2 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (22 as u64);
__init.base.gpudev = (((&raw const (adreno_a5xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a5xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((278528 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.pm4fw_name = ((b"a530_pm4.fw\0".as_ptr()) as *const u8);
__init.pfpfw_name = ((b"a530_pfp.fw\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a512_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a512_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((56 as u64)) as u32);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static a512_hwcg_regs: [kgsl_regmap_list; 56] = unsafe { { let mut __init: [kgsl_regmap_list; 56] = core::mem::zeroed();
__init[0].offset = (((104 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((105 as i32)) as u32);
__init[1].val = (((35791394 as i32)) as u32);
__init[2].offset = (((108 as i32)) as u32);
__init[2].val = (((35791392 as i32)) as u32);
__init[3].offset = (((109 as i32)) as u32);
__init[3].val = (((35791392 as i32)) as u32);
__init[4].offset = (((112 as i32)) as u32);
__init[4].val = (((62415 as i32)) as u32);
__init[5].offset = (((113 as i32)) as u32);
__init[5].val = (((62415 as i32)) as u32);
__init[6].offset = (((116 as i32)) as u32);
__init[6].val = (((128 as i32)) as u32);
__init[7].offset = (((117 as i32)) as u32);
__init[7].val = (((128 as i32)) as u32);
__init[8].offset = (((74 as i32)) as u32);
__init[8].val = (((572662306 as i32)) as u32);
__init[9].offset = (((75 as i32)) as u32);
__init[9].val = (((572662306 as i32)) as u32);
__init[10].offset = (((78 as i32)) as u32);
__init[10].val = (((572662306 as i32)) as u32);
__init[11].offset = (((79 as i32)) as u32);
__init[11].val = (((572662306 as i32)) as u32);
__init[12].offset = (((82 as i32)) as u32);
__init[12].val = (((8738 as i32)) as u32);
__init[13].offset = (((83 as i32)) as u32);
__init[13].val = (((8738 as i32)) as u32);
__init[14].offset = (((176 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((177 as i32)) as u32);
__init[15].val = (((2004318071 as i32)) as u32);
__init[16].offset = (((180 as i32)) as u32);
__init[16].val = (((2004318071 as i32)) as u32);
__init[17].offset = (((181 as i32)) as u32);
__init[17].val = (((2004318071 as i32)) as u32);
__init[18].offset = (((184 as i32)) as u32);
__init[18].val = (((30583 as i32)) as u32);
__init[19].offset = (((185 as i32)) as u32);
__init[19].val = (((30583 as i32)) as u32);
__init[20].offset = (((164 as i32)) as u32);
__init[20].val = (((286331153 as i32)) as u32);
__init[21].offset = (((165 as i32)) as u32);
__init[21].val = (((286331153 as i32)) as u32);
__init[22].offset = (((168 as i32)) as u32);
__init[22].val = (((286331153 as i32)) as u32);
__init[23].offset = (((169 as i32)) as u32);
__init[23].val = (((286331153 as i32)) as u32);
__init[24].offset = (((172 as i32)) as u32);
__init[24].val = (((4369 as i32)) as u32);
__init[25].offset = (((173 as i32)) as u32);
__init[25].val = (((4369 as i32)) as u32);
__init[26].offset = (((90 as i32)) as u32);
__init[26].val = (((572662306 as i32)) as u32);
__init[27].offset = (((91 as i32)) as u32);
__init[27].val = (((572662306 as i32)) as u32);
__init[28].offset = (((92 as i32)) as u32);
__init[28].val = (((572662306 as i32)) as u32);
__init[29].offset = (((93 as i32)) as u32);
__init[29].val = (((2236962 as i32)) as u32);
__init[30].offset = (((94 as i32)) as u32);
__init[30].val = (((4473924 as i32)) as u32);
__init[31].offset = (((95 as i32)) as u32);
__init[31].val = (((2 as i32)) as u32);
__init[32].offset = (((120 as i32)) as u32);
__init[32].val = (((572662306 as i32)) as u32);
__init[33].offset = (((121 as i32)) as u32);
__init[33].val = (((572662306 as i32)) as u32);
__init[34].offset = (((124 as i32)) as u32);
__init[34].val = (((2236962 as i32)) as u32);
__init[35].offset = (((125 as i32)) as u32);
__init[35].val = (((2236962 as i32)) as u32);
__init[36].offset = (((130 as i32)) as u32);
__init[36].val = (((139808 as i32)) as u32);
__init[37].offset = (((131 as i32)) as u32);
__init[37].val = (((139808 as i32)) as u32);
__init[38].offset = (((138 as i32)) as u32);
__init[38].val = (((89268770 as i32)) as u32);
__init[39].offset = (((139 as i32)) as u32);
__init[39].val = (((5264725 as i32)) as u32);
__init[40].offset = (((134 as i32)) as u32);
__init[40].val = (((67372036 as i32)) as u32);
__init[41].offset = (((135 as i32)) as u32);
__init[41].val = (((67372036 as i32)) as u32);
__init[42].offset = (((128 as i32)) as u32);
__init[42].val = (((121913412 as i32)) as u32);
__init[43].offset = (((140 as i32)) as u32);
__init[43].val = (((2 as i32)) as u32);
__init[44].offset = (((141 as i32)) as u32);
__init[44].val = (((2 as i32)) as u32);
__init[45].offset = (((129 as i32)) as u32);
__init[45].val = (((65553 as i32)) as u32);
__init[46].offset = (((99 as i32)) as u32);
__init[46].val = (((69345826 as i32)) as u32);
__init[47].offset = (((96 as i32)) as u32);
__init[47].val = (((35791394 as i32)) as u32);
__init[48].offset = (((145 as i32)) as u32);
__init[48].val = (((8738 as i32)) as u32);
__init[49].offset = (((100 as i32)) as u32);
__init[49].val = (0 as u32);
__init[50].offset = (((98 as i32)) as u32);
__init[50].val = (((68173828 as i32)) as u32);
__init[51].offset = (((144 as i32)) as u32);
__init[51].val = (0 as u32);
__init[52].offset = (((102 as i32)) as u32);
__init[52].val = (0 as u32);
__init[53].offset = (((101 as i32)) as u32);
__init[53].val = (((16384 as i32)) as u32);
__init[54].offset = (((97 as i32)) as u32);
__init[54].val = (((512 as i32)) as u32);
__init[55].offset = (((146 as i32)) as u32);
__init[55].val = (((8738 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a508: adreno_a5xx_core = unsafe { { let mut __init: adreno_a5xx_core = core::mem::zeroed();
__init.base.gpurev = (((508 as i32)) as u32);
__init.base.core = (((5 as i32)) as u32);
__init.base.major = (0 as u32);
__init.base.minor = (((8 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (22 as u64);
__init.base.gpudev = (((&raw const (adreno_a5xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a5xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((139264 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.pm4fw_name = ((b"a530_pm4.fw\0".as_ptr()) as *const u8);
__init.pfpfw_name = ((b"a530_pfp.fw\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a508_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a50x_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((38 as u64)) as u32);
__init.vbif = (((&raw const (a530_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a630v1: adreno_gpu_core = unsafe { { let mut __init: adreno_gpu_core = core::mem::zeroed();
__init.gpurev = (((630 as i32)) as u32);
__init.core = (((6 as i32)) as u32);
__init.major = (((3 as i32)) as u32);
__init.minor = (0 as u32);
__init.patchid = (0 as u32);
__init.features = (1024 as u64);
__init } };
    pub static adreno_gpu_core_a630v2: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((630 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((3 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (198 as u64);
__init.base.gpudev = (((&raw const (adreno_a630_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a630_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((1048576 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.prim_fifo_threshold = (((98304 as i32)) as u32);
__init.gmu_major = (((1 as i32)) as u32);
__init.gmu_minor = (((3 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a630_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a630_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a630_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((105 as u64)) as u32);
__init.vbif = (((&raw const (a630_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((2 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((15 as i32)) as u32);
__init } };
    pub static a630_hwcg_regs: [kgsl_regmap_list; 105] = unsafe { { let mut __init: [kgsl_regmap_list; 105] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((177 as i32)) as u32);
__init[1].val = (((35791394 as i32)) as u32);
__init[2].offset = (((178 as i32)) as u32);
__init[2].val = (((35791394 as i32)) as u32);
__init[3].offset = (((179 as i32)) as u32);
__init[3].val = (((35791394 as i32)) as u32);
__init[4].offset = (((180 as i32)) as u32);
__init[4].val = (((33694240 as i32)) as u32);
__init[5].offset = (((181 as i32)) as u32);
__init[5].val = (((33694240 as i32)) as u32);
__init[6].offset = (((182 as i32)) as u32);
__init[6].val = (((33694240 as i32)) as u32);
__init[7].offset = (((183 as i32)) as u32);
__init[7].val = (((33694240 as i32)) as u32);
__init[8].offset = (((184 as i32)) as u32);
__init[8].val = (((128 as i32)) as u32);
__init[9].offset = (((185 as i32)) as u32);
__init[9].val = (((128 as i32)) as u32);
__init[10].offset = (((186 as i32)) as u32);
__init[10].val = (((128 as i32)) as u32);
__init[11].offset = (((187 as i32)) as u32);
__init[11].val = (((128 as i32)) as u32);
__init[12].offset = (((188 as i32)) as u32);
__init[12].val = (((62415 as i32)) as u32);
__init[13].offset = (((189 as i32)) as u32);
__init[13].val = (((62415 as i32)) as u32);
__init[14].offset = (((190 as i32)) as u32);
__init[14].val = (((62415 as i32)) as u32);
__init[15].offset = (((191 as i32)) as u32);
__init[15].val = (((62415 as i32)) as u32);
__init[16].offset = (((192 as i32)) as u32);
__init[16].val = (((35791394 as i32)) as u32);
__init[17].offset = (((193 as i32)) as u32);
__init[17].val = (((35791394 as i32)) as u32);
__init[18].offset = (((194 as i32)) as u32);
__init[18].val = (((35791394 as i32)) as u32);
__init[19].offset = (((195 as i32)) as u32);
__init[19].val = (((35791394 as i32)) as u32);
__init[20].offset = (((196 as i32)) as u32);
__init[20].val = (((572662306 as i32)) as u32);
__init[21].offset = (((197 as i32)) as u32);
__init[21].val = (((572662306 as i32)) as u32);
__init[22].offset = (((198 as i32)) as u32);
__init[22].val = (((572662306 as i32)) as u32);
__init[23].offset = (((199 as i32)) as u32);
__init[23].val = (((572662306 as i32)) as u32);
__init[24].offset = (((200 as i32)) as u32);
__init[24].val = (((572662306 as i32)) as u32);
__init[25].offset = (((201 as i32)) as u32);
__init[25].val = (((572662306 as i32)) as u32);
__init[26].offset = (((202 as i32)) as u32);
__init[26].val = (((572662306 as i32)) as u32);
__init[27].offset = (((203 as i32)) as u32);
__init[27].val = (((572662306 as i32)) as u32);
__init[28].offset = (((204 as i32)) as u32);
__init[28].val = (((139810 as i32)) as u32);
__init[29].offset = (((205 as i32)) as u32);
__init[29].val = (((139810 as i32)) as u32);
__init[30].offset = (((206 as i32)) as u32);
__init[30].val = (((139810 as i32)) as u32);
__init[31].offset = (((207 as i32)) as u32);
__init[31].val = (((139810 as i32)) as u32);
__init[32].offset = (((224 as i32)) as u32);
__init[32].val = (((2004318071 as i32)) as u32);
__init[33].offset = (((225 as i32)) as u32);
__init[33].val = (((2004318071 as i32)) as u32);
__init[34].offset = (((226 as i32)) as u32);
__init[34].val = (((2004318071 as i32)) as u32);
__init[35].offset = (((227 as i32)) as u32);
__init[35].val = (((2004318071 as i32)) as u32);
__init[36].offset = (((228 as i32)) as u32);
__init[36].val = (((2004318071 as i32)) as u32);
__init[37].offset = (((229 as i32)) as u32);
__init[37].val = (((2004318071 as i32)) as u32);
__init[38].offset = (((230 as i32)) as u32);
__init[38].val = (((2004318071 as i32)) as u32);
__init[39].offset = (((231 as i32)) as u32);
__init[39].val = (((2004318071 as i32)) as u32);
__init[40].offset = (((232 as i32)) as u32);
__init[40].val = (((2004318071 as i32)) as u32);
__init[41].offset = (((233 as i32)) as u32);
__init[41].val = (((2004318071 as i32)) as u32);
__init[42].offset = (((234 as i32)) as u32);
__init[42].val = (((2004318071 as i32)) as u32);
__init[43].offset = (((235 as i32)) as u32);
__init[43].val = (((2004318071 as i32)) as u32);
__init[44].offset = (((236 as i32)) as u32);
__init[44].val = (((489335 as i32)) as u32);
__init[45].offset = (((237 as i32)) as u32);
__init[45].val = (((489335 as i32)) as u32);
__init[46].offset = (((238 as i32)) as u32);
__init[46].val = (((489335 as i32)) as u32);
__init[47].offset = (((239 as i32)) as u32);
__init[47].val = (((489335 as i32)) as u32);
__init[48].offset = (((208 as i32)) as u32);
__init[48].val = (((286331153 as i32)) as u32);
__init[49].offset = (((209 as i32)) as u32);
__init[49].val = (((286331153 as i32)) as u32);
__init[50].offset = (((210 as i32)) as u32);
__init[50].val = (((286331153 as i32)) as u32);
__init[51].offset = (((211 as i32)) as u32);
__init[51].val = (((286331153 as i32)) as u32);
__init[52].offset = (((212 as i32)) as u32);
__init[52].val = (((286331153 as i32)) as u32);
__init[53].offset = (((213 as i32)) as u32);
__init[53].val = (((286331153 as i32)) as u32);
__init[54].offset = (((214 as i32)) as u32);
__init[54].val = (((286331153 as i32)) as u32);
__init[55].offset = (((215 as i32)) as u32);
__init[55].val = (((286331153 as i32)) as u32);
__init[56].offset = (((216 as i32)) as u32);
__init[56].val = (((286331153 as i32)) as u32);
__init[57].offset = (((217 as i32)) as u32);
__init[57].val = (((286331153 as i32)) as u32);
__init[58].offset = (((218 as i32)) as u32);
__init[58].val = (((286331153 as i32)) as u32);
__init[59].offset = (((219 as i32)) as u32);
__init[59].val = (((286331153 as i32)) as u32);
__init[60].offset = (((220 as i32)) as u32);
__init[60].val = (((69905 as i32)) as u32);
__init[61].offset = (((221 as i32)) as u32);
__init[61].val = (((69905 as i32)) as u32);
__init[62].offset = (((222 as i32)) as u32);
__init[62].val = (((69905 as i32)) as u32);
__init[63].offset = (((223 as i32)) as u32);
__init[63].val = (((69905 as i32)) as u32);
__init[64].offset = (((267 as i32)) as u32);
__init[64].val = (((572662306 as i32)) as u32);
__init[65].offset = (((268 as i32)) as u32);
__init[65].val = (((572662306 as i32)) as u32);
__init[66].offset = (((269 as i32)) as u32);
__init[66].val = (((572662306 as i32)) as u32);
__init[67].offset = (((270 as i32)) as u32);
__init[67].val = (((2236962 as i32)) as u32);
__init[68].offset = (((272 as i32)) as u32);
__init[68].val = (((4 as i32)) as u32);
__init[69].offset = (((271 as i32)) as u32);
__init[69].val = (((2 as i32)) as u32);
__init[70].offset = (((240 as i32)) as u32);
__init[70].val = (((572662306 as i32)) as u32);
__init[71].offset = (((241 as i32)) as u32);
__init[71].val = (((572662306 as i32)) as u32);
__init[72].offset = (((242 as i32)) as u32);
__init[72].val = (((572662306 as i32)) as u32);
__init[73].offset = (((243 as i32)) as u32);
__init[73].val = (((572662306 as i32)) as u32);
__init[74].offset = (((244 as i32)) as u32);
__init[74].val = (((8738 as i32)) as u32);
__init[75].offset = (((245 as i32)) as u32);
__init[75].val = (((8738 as i32)) as u32);
__init[76].offset = (((246 as i32)) as u32);
__init[76].val = (((8738 as i32)) as u32);
__init[77].offset = (((247 as i32)) as u32);
__init[77].val = (((8738 as i32)) as u32);
__init[78].offset = (((248 as i32)) as u32);
__init[78].val = (((8736 as i32)) as u32);
__init[79].offset = (((249 as i32)) as u32);
__init[79].val = (((8736 as i32)) as u32);
__init[80].offset = (((250 as i32)) as u32);
__init[80].val = (((8736 as i32)) as u32);
__init[81].offset = (((251 as i32)) as u32);
__init[81].val = (((8736 as i32)) as u32);
__init[82].offset = (((256 as i32)) as u32);
__init[82].val = (((265984 as i32)) as u32);
__init[83].offset = (((257 as i32)) as u32);
__init[83].val = (((265984 as i32)) as u32);
__init[84].offset = (((258 as i32)) as u32);
__init[84].val = (((265984 as i32)) as u32);
__init[85].offset = (((259 as i32)) as u32);
__init[85].val = (((265984 as i32)) as u32);
__init[86].offset = (((260 as i32)) as u32);
__init[86].val = (((84025378 as i32)) as u32);
__init[87].offset = (((261 as i32)) as u32);
__init[87].val = (((21845 as i32)) as u32);
__init[88].offset = (((262 as i32)) as u32);
__init[88].val = (((17 as i32)) as u32);
__init[89].offset = (((263 as i32)) as u32);
__init[89].val = (((4476996 as i32)) as u32);
__init[90].offset = (((264 as i32)) as u32);
__init[90].val = (((69345826 as i32)) as u32);
__init[91].offset = (((276 as i32)) as u32);
__init[91].val = (((2236962 as i32)) as u32);
__init[92].offset = (((273 as i32)) as u32);
__init[92].val = (((8738 as i32)) as u32);
__init[93].offset = (((266 as i32)) as u32);
__init[93].val = (0 as u32);
__init[94].offset = (((278 as i32)) as u32);
__init[94].val = (((68173828 as i32)) as u32);
__init[95].offset = (((275 as i32)) as u32);
__init[95].val = (0 as u32);
__init[96].offset = (((284 as i32)) as u32);
__init[96].val = (0 as u32);
__init[97].offset = (((265 as i32)) as u32);
__init[97].val = (((16384 as i32)) as u32);
__init[98].offset = (((277 as i32)) as u32);
__init[98].val = (((512 as i32)) as u32);
__init[99].offset = (((274 as i32)) as u32);
__init[99].val = (((8738 as i32)) as u32);
__init[100].offset = (((279 as i32)) as u32);
__init[100].val = (((2 as i32)) as u32);
__init[101].offset = (((283 as i32)) as u32);
__init[101].val = (((8738 as i32)) as u32);
__init[102].offset = (((280 as i32)) as u32);
__init[102].val = (((546 as i32)) as u32);
__init[103].offset = (((281 as i32)) as u32);
__init[103].val = (((273 as i32)) as u32);
__init[104].offset = (((282 as i32)) as u32);
__init[104].val = (((1365 as i32)) as u32);
__init } };
    pub static a630_vbif_regs: [kgsl_regmap_list; 2] = unsafe { { let mut __init: [kgsl_regmap_list; 2] = core::mem::zeroed();
__init[0].offset = (((12330 as i32)) as u32);
__init[0].val = (((9 as i32)) as u32);
__init[1].offset = (((16 as i32)) as u32);
__init[1].val = (((3 as i32)) as u32);
__init } };
    pub static a630_protected_regs: [adreno_protected_regs; 33] = unsafe { { let mut __init: [adreno_protected_regs; 33] = core::mem::zeroed();
__init[0].reg = (((2128 as i32)) as u32);
__init[0].start = (0 as u32);
__init[0].end = (((1279 as i32)) as u32);
__init[0].noaccess = (0 as u32);
__init[1].reg = (((2129 as i32)) as u32);
__init[1].start = (((1281 as i32)) as u32);
__init[1].end = (((1286 as i32)) as u32);
__init[1].noaccess = (0 as u32);
__init[2].reg = (((2130 as i32)) as u32);
__init[2].start = (((1291 as i32)) as u32);
__init[2].end = (((2047 as i32)) as u32);
__init[2].noaccess = (0 as u32);
__init[3].reg = (((2131 as i32)) as u32);
__init[3].start = (((1294 as i32)) as u32);
__init[3].end = (((1294 as i32)) as u32);
__init[3].noaccess = (((1 as i32)) as u32);
__init[4].reg = (((2132 as i32)) as u32);
__init[4].start = (((1296 as i32)) as u32);
__init[4].end = (((1296 as i32)) as u32);
__init[4].noaccess = (((1 as i32)) as u32);
__init[5].reg = (((2133 as i32)) as u32);
__init[5].start = (((1332 as i32)) as u32);
__init[5].end = (((1332 as i32)) as u32);
__init[5].noaccess = (((1 as i32)) as u32);
__init[6].reg = (((2134 as i32)) as u32);
__init[6].start = (((2048 as i32)) as u32);
__init[6].end = (((2178 as i32)) as u32);
__init[6].noaccess = (((1 as i32)) as u32);
__init[7].reg = (((2135 as i32)) as u32);
__init[7].start = (((2208 as i32)) as u32);
__init[7].end = (((2216 as i32)) as u32);
__init[7].noaccess = (((1 as i32)) as u32);
__init[8].reg = (((2136 as i32)) as u32);
__init[8].start = (((2219 as i32)) as u32);
__init[8].end = (((2255 as i32)) as u32);
__init[8].noaccess = (((1 as i32)) as u32);
__init[9].reg = (((2137 as i32)) as u32);
__init[9].start = (((2256 as i32)) as u32);
__init[9].end = (((2444 as i32)) as u32);
__init[9].noaccess = (0 as u32);
__init[10].reg = (((2138 as i32)) as u32);
__init[10].start = (((2304 as i32)) as u32);
__init[10].end = (((2381 as i32)) as u32);
__init[10].noaccess = (((1 as i32)) as u32);
__init[11].reg = (((2139 as i32)) as u32);
__init[11].start = (((2445 as i32)) as u32);
__init[11].end = (((3071 as i32)) as u32);
__init[11].noaccess = (((1 as i32)) as u32);
__init[12].reg = (((2140 as i32)) as u32);
__init[12].start = (((3584 as i32)) as u32);
__init[12].end = (((3585 as i32)) as u32);
__init[12].noaccess = (((1 as i32)) as u32);
__init[13].reg = (((2141 as i32)) as u32);
__init[13].start = (((3587 as i32)) as u32);
__init[13].end = (((3599 as i32)) as u32);
__init[13].noaccess = (((1 as i32)) as u32);
__init[14].reg = (((2142 as i32)) as u32);
__init[14].start = (((15360 as i32)) as u32);
__init[14].end = (((15555 as i32)) as u32);
__init[14].noaccess = (((1 as i32)) as u32);
__init[15].reg = (((2143 as i32)) as u32);
__init[15].start = (((15556 as i32)) as u32);
__init[15].end = (((23747 as i32)) as u32);
__init[15].noaccess = (0 as u32);
__init[16].reg = (((2144 as i32)) as u32);
__init[16].start = (((34352 as i32)) as u32);
__init[16].end = (((34815 as i32)) as u32);
__init[16].noaccess = (((1 as i32)) as u32);
__init[17].reg = (((2145 as i32)) as u32);
__init[17].start = (((36352 as i32)) as u32);
__init[17].end = (((36352 as i32)) as u32);
__init[17].noaccess = (((1 as i32)) as u32);
__init[18].reg = (((2146 as i32)) as u32);
__init[18].start = (((36360 as i32)) as u32);
__init[18].end = (((36360 as i32)) as u32);
__init[18].noaccess = (((1 as i32)) as u32);
__init[19].reg = (((2147 as i32)) as u32);
__init[19].start = (((36432 as i32)) as u32);
__init[19].end = (((36463 as i32)) as u32);
__init[19].noaccess = (((1 as i32)) as u32);
__init[20].reg = (((2148 as i32)) as u32);
__init[20].start = (((38436 as i32)) as u32);
__init[20].end = (((38911 as i32)) as u32);
__init[20].noaccess = (((1 as i32)) as u32);
__init[21].reg = (((2149 as i32)) as u32);
__init[21].start = (((40560 as i32)) as u32);
__init[21].end = (((40561 as i32)) as u32);
__init[21].noaccess = (((1 as i32)) as u32);
__init[22].reg = (((2150 as i32)) as u32);
__init[22].start = (((40568 as i32)) as u32);
__init[22].end = (((40959 as i32)) as u32);
__init[22].noaccess = (((1 as i32)) as u32);
__init[23].reg = (((2151 as i32)) as u32);
__init[23].start = (((42544 as i32)) as u32);
__init[23].end = (((43007 as i32)) as u32);
__init[23].noaccess = (((1 as i32)) as u32);
__init[24].reg = (((2152 as i32)) as u32);
__init[24].start = (((44546 as i32)) as u32);
__init[24].end = (((44546 as i32)) as u32);
__init[24].noaccess = (((1 as i32)) as u32);
__init[25].reg = (((2153 as i32)) as u32);
__init[25].start = (((44624 as i32)) as u32);
__init[25].end = (((45439 as i32)) as u32);
__init[25].noaccess = (((1 as i32)) as u32);
__init[26].reg = (((2154 as i32)) as u32);
__init[26].start = (((46596 as i32)) as u32);
__init[26].end = (((46596 as i32)) as u32);
__init[26].noaccess = (((1 as i32)) as u32);
__init[27].reg = (((2155 as i32)) as u32);
__init[27].start = (((48642 as i32)) as u32);
__init[27].end = (((48643 as i32)) as u32);
__init[27].noaccess = (((1 as i32)) as u32);
__init[28].reg = (((2156 as i32)) as u32);
__init[28].start = (((48672 as i32)) as u32);
__init[28].end = (((54783 as i32)) as u32);
__init[28].noaccess = (((1 as i32)) as u32);
__init[29].reg = (((2157 as i32)) as u32);
__init[29].start = (((61440 as i32)) as u32);
__init[29].end = (((64511 as i32)) as u32);
__init[29].noaccess = (((1 as i32)) as u32);
__init[30].reg = (((2158 as i32)) as u32);
__init[30].start = (((64512 as i32)) as u32);
__init[30].end = (((72703 as i32)) as u32);
__init[30].noaccess = (0 as u32);
__init[31].reg = (((2159 as i32)) as u32);
__init[31].start = (((72704 as i32)) as u32);
__init[31].end = (((72704 as i32)) as u32);
__init[31].noaccess = (((1 as i32)) as u32);
__init[32].reg = (0 as u32);
__init } };
    pub static adreno_gpu_core_a615: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((615 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (((5 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (198 as u64);
__init.base.gpudev = (((&raw const (adreno_a630_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((524288 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.prim_fifo_threshold = (((98304 as i32)) as u32);
__init.gmu_major = (((1 as i32)) as u32);
__init.gmu_minor = (((3 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a630_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a615_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a615_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((63 as u64)) as u32);
__init.vbif = (((&raw const (a615_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static a615_hwcg_regs: [kgsl_regmap_list; 63] = unsafe { { let mut __init: [kgsl_regmap_list; 63] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((184 as i32)) as u32);
__init[2].val = (((128 as i32)) as u32);
__init[3].offset = (((188 as i32)) as u32);
__init[3].val = (((62415 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((35791394 as i32)) as u32);
__init[5].offset = (((193 as i32)) as u32);
__init[5].val = (((35791394 as i32)) as u32);
__init[6].offset = (((196 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((197 as i32)) as u32);
__init[7].val = (((572662306 as i32)) as u32);
__init[8].offset = (((200 as i32)) as u32);
__init[8].val = (((572662306 as i32)) as u32);
__init[9].offset = (((201 as i32)) as u32);
__init[9].val = (((572662306 as i32)) as u32);
__init[10].offset = (((204 as i32)) as u32);
__init[10].val = (((139810 as i32)) as u32);
__init[11].offset = (((205 as i32)) as u32);
__init[11].val = (((139810 as i32)) as u32);
__init[12].offset = (((224 as i32)) as u32);
__init[12].val = (((2004318071 as i32)) as u32);
__init[13].offset = (((225 as i32)) as u32);
__init[13].val = (((2004318071 as i32)) as u32);
__init[14].offset = (((228 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((229 as i32)) as u32);
__init[15].val = (((2004318071 as i32)) as u32);
__init[16].offset = (((232 as i32)) as u32);
__init[16].val = (((2004318071 as i32)) as u32);
__init[17].offset = (((233 as i32)) as u32);
__init[17].val = (((2004318071 as i32)) as u32);
__init[18].offset = (((236 as i32)) as u32);
__init[18].val = (((489335 as i32)) as u32);
__init[19].offset = (((237 as i32)) as u32);
__init[19].val = (((489335 as i32)) as u32);
__init[20].offset = (((208 as i32)) as u32);
__init[20].val = (((286331153 as i32)) as u32);
__init[21].offset = (((209 as i32)) as u32);
__init[21].val = (((286331153 as i32)) as u32);
__init[22].offset = (((212 as i32)) as u32);
__init[22].val = (((286331153 as i32)) as u32);
__init[23].offset = (((213 as i32)) as u32);
__init[23].val = (((286331153 as i32)) as u32);
__init[24].offset = (((216 as i32)) as u32);
__init[24].val = (((286331153 as i32)) as u32);
__init[25].offset = (((217 as i32)) as u32);
__init[25].val = (((286331153 as i32)) as u32);
__init[26].offset = (((220 as i32)) as u32);
__init[26].val = (((69905 as i32)) as u32);
__init[27].offset = (((221 as i32)) as u32);
__init[27].val = (((69905 as i32)) as u32);
__init[28].offset = (((267 as i32)) as u32);
__init[28].val = (((572662306 as i32)) as u32);
__init[29].offset = (((268 as i32)) as u32);
__init[29].val = (((572662306 as i32)) as u32);
__init[30].offset = (((269 as i32)) as u32);
__init[30].val = (((572662306 as i32)) as u32);
__init[31].offset = (((270 as i32)) as u32);
__init[31].val = (((2236962 as i32)) as u32);
__init[32].offset = (((272 as i32)) as u32);
__init[32].val = (((4 as i32)) as u32);
__init[33].offset = (((271 as i32)) as u32);
__init[33].val = (((2 as i32)) as u32);
__init[34].offset = (((240 as i32)) as u32);
__init[34].val = (((572662306 as i32)) as u32);
__init[35].offset = (((244 as i32)) as u32);
__init[35].val = (((8738 as i32)) as u32);
__init[36].offset = (((248 as i32)) as u32);
__init[36].val = (((8736 as i32)) as u32);
__init[37].offset = (((249 as i32)) as u32);
__init[37].val = (((8736 as i32)) as u32);
__init[38].offset = (((250 as i32)) as u32);
__init[38].val = (((8736 as i32)) as u32);
__init[39].offset = (((251 as i32)) as u32);
__init[39].val = (((8736 as i32)) as u32);
__init[40].offset = (((256 as i32)) as u32);
__init[40].val = (((265984 as i32)) as u32);
__init[41].offset = (((257 as i32)) as u32);
__init[41].val = (((265984 as i32)) as u32);
__init[42].offset = (((258 as i32)) as u32);
__init[42].val = (((265984 as i32)) as u32);
__init[43].offset = (((259 as i32)) as u32);
__init[43].val = (((265984 as i32)) as u32);
__init[44].offset = (((260 as i32)) as u32);
__init[44].val = (((84025378 as i32)) as u32);
__init[45].offset = (((261 as i32)) as u32);
__init[45].val = (((21845 as i32)) as u32);
__init[46].offset = (((262 as i32)) as u32);
__init[46].val = (((17 as i32)) as u32);
__init[47].offset = (((263 as i32)) as u32);
__init[47].val = (((4476996 as i32)) as u32);
__init[48].offset = (((264 as i32)) as u32);
__init[48].val = (((69345826 as i32)) as u32);
__init[49].offset = (((276 as i32)) as u32);
__init[49].val = (((2236962 as i32)) as u32);
__init[50].offset = (((273 as i32)) as u32);
__init[50].val = (((8738 as i32)) as u32);
__init[51].offset = (((266 as i32)) as u32);
__init[51].val = (0 as u32);
__init[52].offset = (((278 as i32)) as u32);
__init[52].val = (((68173828 as i32)) as u32);
__init[53].offset = (((275 as i32)) as u32);
__init[53].val = (0 as u32);
__init[54].offset = (((284 as i32)) as u32);
__init[54].val = (0 as u32);
__init[55].offset = (((265 as i32)) as u32);
__init[55].val = (((16384 as i32)) as u32);
__init[56].offset = (((277 as i32)) as u32);
__init[56].val = (((512 as i32)) as u32);
__init[57].offset = (((274 as i32)) as u32);
__init[57].val = (((8738 as i32)) as u32);
__init[58].offset = (((279 as i32)) as u32);
__init[58].val = (((2 as i32)) as u32);
__init[59].offset = (((283 as i32)) as u32);
__init[59].val = (((8738 as i32)) as u32);
__init[60].offset = (((280 as i32)) as u32);
__init[60].val = (((546 as i32)) as u32);
__init[61].offset = (((281 as i32)) as u32);
__init[61].val = (((273 as i32)) as u32);
__init[62].offset = (((282 as i32)) as u32);
__init[62].val = (((1365 as i32)) as u32);
__init } };
    pub static a615_gbif_regs: [kgsl_regmap_list; 1] = unsafe { { let mut __init: [kgsl_regmap_list; 1] = core::mem::zeroed();
__init[0].offset = (((16 as i32)) as u32);
__init[0].val = (((3 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a618: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((618 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (((8 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (198 as u64);
__init.base.gpudev = (((&raw const (adreno_a630_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((524288 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.prim_fifo_threshold = (((98304 as i32)) as u32);
__init.gmu_major = (((1 as i32)) as u32);
__init.gmu_minor = (((7 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a630_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a615_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a615_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((63 as u64)) as u32);
__init.vbif = (((&raw const (a615_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init.hang_detect_cycles = (((4194303 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a619: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((619 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (((9 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (198 as u64);
__init.base.gpudev = (((&raw const (adreno_a630_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((524288 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((98304 as i32)) as u32);
__init.gmu_major = (((1 as i32)) as u32);
__init.gmu_minor = (((9 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a619_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a615_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a615_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((63 as u64)) as u32);
__init.vbif = (((&raw const (a615_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init.hang_detect_cycles = (((4194303 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a619_variant: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((619 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (((9 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-a619-holi\0".as_ptr()) as *const u8);
__init.base.features = (6 as u64);
__init.base.gpudev = (((&raw const (adreno_a619_holi_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((524288 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((98304 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen6_3_25_0_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a615_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((63 as u64)) as u32);
__init.vbif = (((&raw const (a615_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init.hang_detect_cycles = (((4194303 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.gx_cpr_toggle = ((1 as i32)) != 0;
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a620: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((620 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((2 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (2502 as u64);
__init.base.gpudev = (((&raw const (adreno_a630_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((524288 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((65536 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a650_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a650_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a620_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a620_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.hang_detect_cycles = (((262143 as i32)) as u32);
__init.protected_regs = (((&raw const (a620_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static a620_hwcg_regs: [kgsl_regmap_list; 49] = unsafe { { let mut __init: [kgsl_regmap_list; 49] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((184 as i32)) as u32);
__init[2].val = (((128 as i32)) as u32);
__init[3].offset = (((188 as i32)) as u32);
__init[3].val = (((62415 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((35791394 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((139810 as i32)) as u32);
__init[8].offset = (((208 as i32)) as u32);
__init[8].val = (((286331153 as i32)) as u32);
__init[9].offset = (((212 as i32)) as u32);
__init[9].val = (((286331153 as i32)) as u32);
__init[10].offset = (((216 as i32)) as u32);
__init[10].val = (((286331153 as i32)) as u32);
__init[11].offset = (((220 as i32)) as u32);
__init[11].val = (((69905 as i32)) as u32);
__init[12].offset = (((224 as i32)) as u32);
__init[12].val = (((2004318071 as i32)) as u32);
__init[13].offset = (((228 as i32)) as u32);
__init[13].val = (((2004318071 as i32)) as u32);
__init[14].offset = (((232 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((236 as i32)) as u32);
__init[15].val = (((489335 as i32)) as u32);
__init[16].offset = (((240 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((244 as i32)) as u32);
__init[17].val = (((16785954 as i32)) as u32);
__init[18].offset = (((248 as i32)) as u32);
__init[18].val = (((8736 as i32)) as u32);
__init[19].offset = (((256 as i32)) as u32);
__init[19].val = (((265984 as i32)) as u32);
__init[20].offset = (((260 as i32)) as u32);
__init[20].val = (((622993442 as i32)) as u32);
__init[21].offset = (((261 as i32)) as u32);
__init[21].val = (((21845 as i32)) as u32);
__init[22].offset = (((262 as i32)) as u32);
__init[22].val = (((17 as i32)) as u32);
__init[23].offset = (((263 as i32)) as u32);
__init[23].val = (((4476996 as i32)) as u32);
__init[24].offset = (((264 as i32)) as u32);
__init[24].val = (((69345826 as i32)) as u32);
__init[25].offset = (((273 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((276 as i32)) as u32);
__init[26].val = (((2236962 as i32)) as u32);
__init[27].offset = (((279 as i32)) as u32);
__init[27].val = (((2 as i32)) as u32);
__init[28].offset = (((283 as i32)) as u32);
__init[28].val = (((8738 as i32)) as u32);
__init[29].offset = (((265 as i32)) as u32);
__init[29].val = (((16384 as i32)) as u32);
__init[30].offset = (((274 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((277 as i32)) as u32);
__init[31].val = (((512 as i32)) as u32);
__init[32].offset = (((284 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].offset = (((266 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((275 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((278 as i32)) as u32);
__init[35].val = (((68173828 as i32)) as u32);
__init[36].offset = (((285 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].offset = (((288 as i32)) as u32);
__init[37].val = (((546 as i32)) as u32);
__init[38].offset = (((289 as i32)) as u32);
__init[38].val = (((273 as i32)) as u32);
__init[39].offset = (((290 as i32)) as u32);
__init[39].val = (((1911 as i32)) as u32);
__init[40].offset = (((267 as i32)) as u32);
__init[40].val = (((572662306 as i32)) as u32);
__init[41].offset = (((272 as i32)) as u32);
__init[41].val = (((4 as i32)) as u32);
__init[42].offset = (((271 as i32)) as u32);
__init[42].val = (((2 as i32)) as u32);
__init[43].offset = (((1331 as i32)) as u32);
__init[43].val = (((386 as i32)) as u32);
__init[44].offset = (((68 as i32)) as u32);
__init[44].val = (0 as u32);
__init[45].offset = (((66 as i32)) as u32);
__init[45].val = (0 as u32);
__init[46].offset = (((280 as i32)) as u32);
__init[46].val = (((546 as i32)) as u32);
__init[47].offset = (((281 as i32)) as u32);
__init[47].val = (((273 as i32)) as u32);
__init[48].offset = (((282 as i32)) as u32);
__init[48].val = (((1365 as i32)) as u32);
__init } };
    pub static a650_gbif_regs: [kgsl_regmap_list; 5] = unsafe { { let mut __init: [kgsl_regmap_list; 5] = core::mem::zeroed();
__init[0].offset = (((15363 as i32)) as u32);
__init[0].val = (((464416 as i32)) as u32);
__init[1].offset = (((15364 as i32)) as u32);
__init[1].val = (((464416 as i32)) as u32);
__init[2].offset = (((15365 as i32)) as u32);
__init[2].val = (((464416 as i32)) as u32);
__init[3].offset = (((15366 as i32)) as u32);
__init[3].val = (((464416 as i32)) as u32);
__init[4].offset = (((17 as i32)) as u32);
__init[4].val = (((3 as i32)) as u32);
__init } };
    pub static a620_protected_regs: [adreno_protected_regs; 41] = unsafe { { let mut __init: [adreno_protected_regs; 41] = core::mem::zeroed();
__init[0].reg = (((2128 as i32)) as u32);
__init[0].start = (0 as u32);
__init[0].end = (((1279 as i32)) as u32);
__init[0].noaccess = (0 as u32);
__init[1].reg = (((2129 as i32)) as u32);
__init[1].start = (((1281 as i32)) as u32);
__init[1].end = (((1286 as i32)) as u32);
__init[1].noaccess = (0 as u32);
__init[2].reg = (((2130 as i32)) as u32);
__init[2].start = (((1291 as i32)) as u32);
__init[2].end = (((2047 as i32)) as u32);
__init[2].noaccess = (0 as u32);
__init[3].reg = (((2131 as i32)) as u32);
__init[3].start = (((1294 as i32)) as u32);
__init[3].end = (((1294 as i32)) as u32);
__init[3].noaccess = (((1 as i32)) as u32);
__init[4].reg = (((2132 as i32)) as u32);
__init[4].start = (((1296 as i32)) as u32);
__init[4].end = (((1296 as i32)) as u32);
__init[4].noaccess = (((1 as i32)) as u32);
__init[5].reg = (((2133 as i32)) as u32);
__init[5].start = (((1332 as i32)) as u32);
__init[5].end = (((1332 as i32)) as u32);
__init[5].noaccess = (((1 as i32)) as u32);
__init[6].reg = (((2134 as i32)) as u32);
__init[6].start = (((2048 as i32)) as u32);
__init[6].end = (((2178 as i32)) as u32);
__init[6].noaccess = (((1 as i32)) as u32);
__init[7].reg = (((2135 as i32)) as u32);
__init[7].start = (((2208 as i32)) as u32);
__init[7].end = (((2216 as i32)) as u32);
__init[7].noaccess = (((1 as i32)) as u32);
__init[8].reg = (((2136 as i32)) as u32);
__init[8].start = (((2219 as i32)) as u32);
__init[8].end = (((2255 as i32)) as u32);
__init[8].noaccess = (((1 as i32)) as u32);
__init[9].reg = (((2137 as i32)) as u32);
__init[9].start = (((2256 as i32)) as u32);
__init[9].end = (((2444 as i32)) as u32);
__init[9].noaccess = (0 as u32);
__init[10].reg = (((2138 as i32)) as u32);
__init[10].start = (((2304 as i32)) as u32);
__init[10].end = (((2381 as i32)) as u32);
__init[10].noaccess = (((1 as i32)) as u32);
__init[11].reg = (((2139 as i32)) as u32);
__init[11].start = (((2445 as i32)) as u32);
__init[11].end = (((3071 as i32)) as u32);
__init[11].noaccess = (((1 as i32)) as u32);
__init[12].reg = (((2140 as i32)) as u32);
__init[12].start = (((3584 as i32)) as u32);
__init[12].end = (((3585 as i32)) as u32);
__init[12].noaccess = (((1 as i32)) as u32);
__init[13].reg = (((2141 as i32)) as u32);
__init[13].start = (((3587 as i32)) as u32);
__init[13].end = (((3599 as i32)) as u32);
__init[13].noaccess = (((1 as i32)) as u32);
__init[14].reg = (((2142 as i32)) as u32);
__init[14].start = (((15360 as i32)) as u32);
__init[14].end = (((15555 as i32)) as u32);
__init[14].noaccess = (((1 as i32)) as u32);
__init[15].reg = (((2143 as i32)) as u32);
__init[15].start = (((15556 as i32)) as u32);
__init[15].end = (((23747 as i32)) as u32);
__init[15].noaccess = (0 as u32);
__init[16].reg = (((2144 as i32)) as u32);
__init[16].start = (((34352 as i32)) as u32);
__init[16].end = (((34815 as i32)) as u32);
__init[16].noaccess = (((1 as i32)) as u32);
__init[17].reg = (((2145 as i32)) as u32);
__init[17].start = (((36352 as i32)) as u32);
__init[17].end = (((36352 as i32)) as u32);
__init[17].noaccess = (((1 as i32)) as u32);
__init[18].reg = (((2146 as i32)) as u32);
__init[18].start = (((36360 as i32)) as u32);
__init[18].end = (((36360 as i32)) as u32);
__init[18].noaccess = (((1 as i32)) as u32);
__init[19].reg = (((2147 as i32)) as u32);
__init[19].start = (((36432 as i32)) as u32);
__init[19].end = (((36463 as i32)) as u32);
__init[19].noaccess = (((1 as i32)) as u32);
__init[20].reg = (((2148 as i32)) as u32);
__init[20].start = (((36480 as i32)) as u32);
__init[20].end = (((37119 as i32)) as u32);
__init[20].noaccess = (((1 as i32)) as u32);
__init[21].reg = (((2149 as i32)) as u32);
__init[21].start = (((38436 as i32)) as u32);
__init[21].end = (((38911 as i32)) as u32);
__init[21].noaccess = (((1 as i32)) as u32);
__init[22].reg = (((2150 as i32)) as u32);
__init[22].start = (((40544 as i32)) as u32);
__init[22].end = (((40561 as i32)) as u32);
__init[22].noaccess = (((1 as i32)) as u32);
__init[23].reg = (((2151 as i32)) as u32);
__init[23].start = (((40568 as i32)) as u32);
__init[23].end = (((40959 as i32)) as u32);
__init[23].noaccess = (((1 as i32)) as u32);
__init[24].reg = (((2152 as i32)) as u32);
__init[24].start = (((42544 as i32)) as u32);
__init[24].end = (((43007 as i32)) as u32);
__init[24].noaccess = (((1 as i32)) as u32);
__init[25].reg = (((2153 as i32)) as u32);
__init[25].start = (((44546 as i32)) as u32);
__init[25].end = (((44546 as i32)) as u32);
__init[25].noaccess = (((1 as i32)) as u32);
__init[26].reg = (((2154 as i32)) as u32);
__init[26].start = (((44624 as i32)) as u32);
__init[26].end = (((45439 as i32)) as u32);
__init[26].noaccess = (((1 as i32)) as u32);
__init[27].reg = (((2155 as i32)) as u32);
__init[27].start = (((46596 as i32)) as u32);
__init[27].end = (((46596 as i32)) as u32);
__init[27].noaccess = (((1 as i32)) as u32);
__init[28].reg = (((2156 as i32)) as u32);
__init[28].start = (((46600 as i32)) as u32);
__init[28].end = (((46607 as i32)) as u32);
__init[28].noaccess = (((1 as i32)) as u32);
__init[29].reg = (((2157 as i32)) as u32);
__init[29].start = (((48642 as i32)) as u32);
__init[29].end = (((48643 as i32)) as u32);
__init[29].noaccess = (((1 as i32)) as u32);
__init[30].reg = (((2158 as i32)) as u32);
__init[30].start = (((48672 as i32)) as u32);
__init[30].end = (((54783 as i32)) as u32);
__init[30].noaccess = (((1 as i32)) as u32);
__init[31].reg = (((2159 as i32)) as u32);
__init[31].start = (((61440 as i32)) as u32);
__init[31].end = (((64511 as i32)) as u32);
__init[31].noaccess = (((1 as i32)) as u32);
__init[32].reg = (((2160 as i32)) as u32);
__init[32].start = (((64512 as i32)) as u32);
__init[32].end = (((72703 as i32)) as u32);
__init[32].noaccess = (0 as u32);
__init[33].reg = (((2161 as i32)) as u32);
__init[33].start = (((99328 as i32)) as u32);
__init[33].end = (((107519 as i32)) as u32);
__init[33].noaccess = (((1 as i32)) as u32);
__init[34].reg = (((2162 as i32)) as u32);
__init[34].start = (((108544 as i32)) as u32);
__init[34].end = (((116735 as i32)) as u32);
__init[34].noaccess = (((1 as i32)) as u32);
__init[35].reg = (((2163 as i32)) as u32);
__init[35].start = (((116736 as i32)) as u32);
__init[35].end = (((124927 as i32)) as u32);
__init[35].noaccess = (((1 as i32)) as u32);
__init[36].reg = (((2164 as i32)) as u32);
__init[36].start = (((128000 as i32)) as u32);
__init[36].end = (((129091 as i32)) as u32);
__init[36].noaccess = (((1 as i32)) as u32);
__init[37].reg = (((2165 as i32)) as u32);
__init[37].start = (((129092 as i32)) as u32);
__init[37].end = (((129215 as i32)) as u32);
__init[37].noaccess = (0 as u32);
__init[38].reg = (((2166 as i32)) as u32);
__init[38].start = (((129159 as i32)) as u32);
__init[38].end = (((129186 as i32)) as u32);
__init[38].noaccess = (((1 as i32)) as u32);
__init[39].reg = (((2175 as i32)) as u32);
__init[39].start = (((129216 as i32)) as u32);
__init[39].end = (((129216 as i32)) as u32);
__init[39].noaccess = (((1 as i32)) as u32);
__init[40].reg = (0 as u32);
__init } };
    pub static adreno_gpu_core_a621: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((621 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((2 as i32)) as u32);
__init.base.minor = (((1 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-a621\0".as_ptr()) as *const u8);
__init.base.features = (39366 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_hwsched_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((524288 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((65536 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a650_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a621_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a620_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a620_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.pdc_in_aop = ((1 as i32)) != 0;
__init.hang_detect_cycles = (((262143 as i32)) as u32);
__init.protected_regs = (((&raw const (a620_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((13 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init } };
    pub static adreno_gpu_core_a635: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((635 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((3 as i32)) as u32);
__init.base.minor = (((5 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (2178 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((524288 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((2097152 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a660_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a660_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a660_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a660_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((262143 as i32)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.protected_regs = (((&raw const (a660_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((15 as i32)) as u32);
__init.pdc_in_aop = ((1 as i32)) != 0;
__init.ctxt_record_size = (((2555904 as i32)) as u64);
__init } };
    pub static a660_hwcg_regs: [kgsl_regmap_list; 49] = unsafe { { let mut __init: [kgsl_regmap_list; 49] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((184 as i32)) as u32);
__init[2].val = (((128 as i32)) as u32);
__init[3].offset = (((188 as i32)) as u32);
__init[3].val = (((62415 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((572662306 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((139810 as i32)) as u32);
__init[8].offset = (((208 as i32)) as u32);
__init[8].val = (((286331153 as i32)) as u32);
__init[9].offset = (((212 as i32)) as u32);
__init[9].val = (((286331153 as i32)) as u32);
__init[10].offset = (((216 as i32)) as u32);
__init[10].val = (((286331153 as i32)) as u32);
__init[11].offset = (((220 as i32)) as u32);
__init[11].val = (((69905 as i32)) as u32);
__init[12].offset = (((224 as i32)) as u32);
__init[12].val = (((2004318071 as i32)) as u32);
__init[13].offset = (((228 as i32)) as u32);
__init[13].val = (((2004318071 as i32)) as u32);
__init[14].offset = (((232 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((236 as i32)) as u32);
__init[15].val = (((489335 as i32)) as u32);
__init[16].offset = (((240 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((244 as i32)) as u32);
__init[17].val = (((16785954 as i32)) as u32);
__init[18].offset = (((248 as i32)) as u32);
__init[18].val = (((8736 as i32)) as u32);
__init[19].offset = (((256 as i32)) as u32);
__init[19].val = (((265984 as i32)) as u32);
__init[20].offset = (((260 as i32)) as u32);
__init[20].val = (((622993442 as i32)) as u32);
__init[21].offset = (((261 as i32)) as u32);
__init[21].val = (((21845 as i32)) as u32);
__init[22].offset = (((262 as i32)) as u32);
__init[22].val = (((17 as i32)) as u32);
__init[23].offset = (((263 as i32)) as u32);
__init[23].val = (((4476996 as i32)) as u32);
__init[24].offset = (((264 as i32)) as u32);
__init[24].val = (((69345826 as i32)) as u32);
__init[25].offset = (((273 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((276 as i32)) as u32);
__init[26].val = (((2236962 as i32)) as u32);
__init[27].offset = (((279 as i32)) as u32);
__init[27].val = (((2 as i32)) as u32);
__init[28].offset = (((283 as i32)) as u32);
__init[28].val = (((8738 as i32)) as u32);
__init[29].offset = (((265 as i32)) as u32);
__init[29].val = (((16384 as i32)) as u32);
__init[30].offset = (((274 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((277 as i32)) as u32);
__init[31].val = (((512 as i32)) as u32);
__init[32].offset = (((284 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].offset = (((266 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((275 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((278 as i32)) as u32);
__init[35].val = (((68173828 as i32)) as u32);
__init[36].offset = (((285 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].offset = (((288 as i32)) as u32);
__init[37].val = (((546 as i32)) as u32);
__init[38].offset = (((289 as i32)) as u32);
__init[38].val = (((273 as i32)) as u32);
__init[39].offset = (((290 as i32)) as u32);
__init[39].val = (0 as u32);
__init[40].offset = (((267 as i32)) as u32);
__init[40].val = (((572662306 as i32)) as u32);
__init[41].offset = (((272 as i32)) as u32);
__init[41].val = (((4 as i32)) as u32);
__init[42].offset = (((271 as i32)) as u32);
__init[42].val = (((2 as i32)) as u32);
__init[43].offset = (((1331 as i32)) as u32);
__init[43].val = (((386 as i32)) as u32);
__init[44].offset = (((68 as i32)) as u32);
__init[44].val = (0 as u32);
__init[45].offset = (((66 as i32)) as u32);
__init[45].val = (0 as u32);
__init[46].offset = (((280 as i32)) as u32);
__init[46].val = (((546 as i32)) as u32);
__init[47].offset = (((281 as i32)) as u32);
__init[47].val = (((273 as i32)) as u32);
__init[48].offset = (((282 as i32)) as u32);
__init[48].val = (((1365 as i32)) as u32);
__init } };
    pub static a660_protected_regs: [adreno_protected_regs; 43] = unsafe { { let mut __init: [adreno_protected_regs; 43] = core::mem::zeroed();
__init[0].reg = (((2128 as i32)) as u32);
__init[0].start = (0 as u32);
__init[0].end = (((1279 as i32)) as u32);
__init[0].noaccess = (0 as u32);
__init[1].reg = (((2129 as i32)) as u32);
__init[1].start = (((1281 as i32)) as u32);
__init[1].end = (((1286 as i32)) as u32);
__init[1].noaccess = (0 as u32);
__init[2].reg = (((2130 as i32)) as u32);
__init[2].start = (((1291 as i32)) as u32);
__init[2].end = (((2047 as i32)) as u32);
__init[2].noaccess = (0 as u32);
__init[3].reg = (((2131 as i32)) as u32);
__init[3].start = (((1294 as i32)) as u32);
__init[3].end = (((1294 as i32)) as u32);
__init[3].noaccess = (((1 as i32)) as u32);
__init[4].reg = (((2132 as i32)) as u32);
__init[4].start = (((1296 as i32)) as u32);
__init[4].end = (((1296 as i32)) as u32);
__init[4].noaccess = (((1 as i32)) as u32);
__init[5].reg = (((2133 as i32)) as u32);
__init[5].start = (((1332 as i32)) as u32);
__init[5].end = (((1332 as i32)) as u32);
__init[5].noaccess = (((1 as i32)) as u32);
__init[6].reg = (((2134 as i32)) as u32);
__init[6].start = (((2048 as i32)) as u32);
__init[6].end = (((2178 as i32)) as u32);
__init[6].noaccess = (((1 as i32)) as u32);
__init[7].reg = (((2135 as i32)) as u32);
__init[7].start = (((2208 as i32)) as u32);
__init[7].end = (((2216 as i32)) as u32);
__init[7].noaccess = (((1 as i32)) as u32);
__init[8].reg = (((2136 as i32)) as u32);
__init[8].start = (((2219 as i32)) as u32);
__init[8].end = (((2255 as i32)) as u32);
__init[8].noaccess = (((1 as i32)) as u32);
__init[9].reg = (((2137 as i32)) as u32);
__init[9].start = (((2256 as i32)) as u32);
__init[9].end = (((2444 as i32)) as u32);
__init[9].noaccess = (0 as u32);
__init[10].reg = (((2138 as i32)) as u32);
__init[10].start = (((2304 as i32)) as u32);
__init[10].end = (((2381 as i32)) as u32);
__init[10].noaccess = (((1 as i32)) as u32);
__init[11].reg = (((2139 as i32)) as u32);
__init[11].start = (((2445 as i32)) as u32);
__init[11].end = (((3071 as i32)) as u32);
__init[11].noaccess = (((1 as i32)) as u32);
__init[12].reg = (((2140 as i32)) as u32);
__init[12].start = (((3584 as i32)) as u32);
__init[12].end = (((3585 as i32)) as u32);
__init[12].noaccess = (((1 as i32)) as u32);
__init[13].reg = (((2141 as i32)) as u32);
__init[13].start = (((3587 as i32)) as u32);
__init[13].end = (((3599 as i32)) as u32);
__init[13].noaccess = (((1 as i32)) as u32);
__init[14].reg = (((2142 as i32)) as u32);
__init[14].start = (((15360 as i32)) as u32);
__init[14].end = (((15555 as i32)) as u32);
__init[14].noaccess = (((1 as i32)) as u32);
__init[15].reg = (((2143 as i32)) as u32);
__init[15].start = (((15556 as i32)) as u32);
__init[15].end = (((23747 as i32)) as u32);
__init[15].noaccess = (0 as u32);
__init[16].reg = (((2144 as i32)) as u32);
__init[16].start = (((34352 as i32)) as u32);
__init[16].end = (((34815 as i32)) as u32);
__init[16].noaccess = (((1 as i32)) as u32);
__init[17].reg = (((2145 as i32)) as u32);
__init[17].start = (((36352 as i32)) as u32);
__init[17].end = (((36352 as i32)) as u32);
__init[17].noaccess = (((1 as i32)) as u32);
__init[18].reg = (((2146 as i32)) as u32);
__init[18].start = (((36360 as i32)) as u32);
__init[18].end = (((36360 as i32)) as u32);
__init[18].noaccess = (((1 as i32)) as u32);
__init[19].reg = (((2147 as i32)) as u32);
__init[19].start = (((36432 as i32)) as u32);
__init[19].end = (((36463 as i32)) as u32);
__init[19].noaccess = (((1 as i32)) as u32);
__init[20].reg = (((2148 as i32)) as u32);
__init[20].start = (((36480 as i32)) as u32);
__init[20].end = (((37119 as i32)) as u32);
__init[20].noaccess = (((1 as i32)) as u32);
__init[21].reg = (((2149 as i32)) as u32);
__init[21].start = (((38436 as i32)) as u32);
__init[21].end = (((38911 as i32)) as u32);
__init[21].noaccess = (((1 as i32)) as u32);
__init[22].reg = (((2150 as i32)) as u32);
__init[22].start = (((40544 as i32)) as u32);
__init[22].end = (((40561 as i32)) as u32);
__init[22].noaccess = (((1 as i32)) as u32);
__init[23].reg = (((2151 as i32)) as u32);
__init[23].start = (((40568 as i32)) as u32);
__init[23].end = (((40959 as i32)) as u32);
__init[23].noaccess = (((1 as i32)) as u32);
__init[24].reg = (((2152 as i32)) as u32);
__init[24].start = (((42544 as i32)) as u32);
__init[24].end = (((43007 as i32)) as u32);
__init[24].noaccess = (((1 as i32)) as u32);
__init[25].reg = (((2153 as i32)) as u32);
__init[25].start = (((44546 as i32)) as u32);
__init[25].end = (((44546 as i32)) as u32);
__init[25].noaccess = (((1 as i32)) as u32);
__init[26].reg = (((2154 as i32)) as u32);
__init[26].start = (((44624 as i32)) as u32);
__init[26].end = (((44927 as i32)) as u32);
__init[26].noaccess = (((1 as i32)) as u32);
__init[27].reg = (((2155 as i32)) as u32);
__init[27].start = (((46596 as i32)) as u32);
__init[27].end = (((46596 as i32)) as u32);
__init[27].noaccess = (((1 as i32)) as u32);
__init[28].reg = (((2156 as i32)) as u32);
__init[28].start = (((46600 as i32)) as u32);
__init[28].end = (((46606 as i32)) as u32);
__init[28].noaccess = (((1 as i32)) as u32);
__init[29].reg = (((2157 as i32)) as u32);
__init[29].start = (((48642 as i32)) as u32);
__init[29].end = (((48643 as i32)) as u32);
__init[29].noaccess = (((1 as i32)) as u32);
__init[30].reg = (((2158 as i32)) as u32);
__init[30].start = (((48672 as i32)) as u32);
__init[30].end = (((49023 as i32)) as u32);
__init[30].noaccess = (((1 as i32)) as u32);
__init[31].reg = (((2159 as i32)) as u32);
__init[31].start = (((53248 as i32)) as u32);
__init[31].end = (((54783 as i32)) as u32);
__init[31].noaccess = (((1 as i32)) as u32);
__init[32].reg = (((2160 as i32)) as u32);
__init[32].start = (((61440 as i32)) as u32);
__init[32].end = (((64511 as i32)) as u32);
__init[32].noaccess = (((1 as i32)) as u32);
__init[33].reg = (((2161 as i32)) as u32);
__init[33].start = (((64512 as i32)) as u32);
__init[33].end = (((72703 as i32)) as u32);
__init[33].noaccess = (0 as u32);
__init[34].reg = (((2162 as i32)) as u32);
__init[34].start = (((99328 as i32)) as u32);
__init[34].end = (((107519 as i32)) as u32);
__init[34].noaccess = (((1 as i32)) as u32);
__init[35].reg = (((2163 as i32)) as u32);
__init[35].start = (((107520 as i32)) as u32);
__init[35].end = (((115711 as i32)) as u32);
__init[35].noaccess = (((1 as i32)) as u32);
__init[36].reg = (((2164 as i32)) as u32);
__init[36].start = (((115712 as i32)) as u32);
__init[36].end = (((123903 as i32)) as u32);
__init[36].noaccess = (((1 as i32)) as u32);
__init[37].reg = (((2165 as i32)) as u32);
__init[37].start = (((128000 as i32)) as u32);
__init[37].end = (((129091 as i32)) as u32);
__init[37].noaccess = (((1 as i32)) as u32);
__init[38].reg = (((2166 as i32)) as u32);
__init[38].start = (((129092 as i32)) as u32);
__init[38].end = (((129215 as i32)) as u32);
__init[38].noaccess = (0 as u32);
__init[39].reg = (((2167 as i32)) as u32);
__init[39].start = (((129120 as i32)) as u32);
__init[39].end = (((129120 as i32)) as u32);
__init[39].noaccess = (((1 as i32)) as u32);
__init[40].reg = (((2168 as i32)) as u32);
__init[40].start = (((129159 as i32)) as u32);
__init[40].end = (((129186 as i32)) as u32);
__init[40].noaccess = (((1 as i32)) as u32);
__init[41].reg = (((2175 as i32)) as u32);
__init[41].start = (((129216 as i32)) as u32);
__init[41].end = (((129216 as i32)) as u32);
__init[41].noaccess = (((1 as i32)) as u32);
__init[42].reg = (0 as u32);
__init } };
    pub static adreno_gpu_core_a640: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((640 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((4 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (8390 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((1048576 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((2097152 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a640_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a640_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a640_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a640_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((15 as i32)) as u32);
__init } };
    pub static a640_hwcg_regs: [kgsl_regmap_list; 49] = unsafe { { let mut __init: [kgsl_regmap_list; 49] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((184 as i32)) as u32);
__init[2].val = (((128 as i32)) as u32);
__init[3].offset = (((188 as i32)) as u32);
__init[3].val = (((62415 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((35791394 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((139810 as i32)) as u32);
__init[8].offset = (((208 as i32)) as u32);
__init[8].val = (((286331153 as i32)) as u32);
__init[9].offset = (((212 as i32)) as u32);
__init[9].val = (((286331153 as i32)) as u32);
__init[10].offset = (((216 as i32)) as u32);
__init[10].val = (((286331153 as i32)) as u32);
__init[11].offset = (((220 as i32)) as u32);
__init[11].val = (((69905 as i32)) as u32);
__init[12].offset = (((224 as i32)) as u32);
__init[12].val = (((2004318071 as i32)) as u32);
__init[13].offset = (((228 as i32)) as u32);
__init[13].val = (((2004318071 as i32)) as u32);
__init[14].offset = (((232 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((236 as i32)) as u32);
__init[15].val = (((489335 as i32)) as u32);
__init[16].offset = (((240 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((244 as i32)) as u32);
__init[17].val = (((16785954 as i32)) as u32);
__init[18].offset = (((248 as i32)) as u32);
__init[18].val = (((8736 as i32)) as u32);
__init[19].offset = (((256 as i32)) as u32);
__init[19].val = (((265984 as i32)) as u32);
__init[20].offset = (((260 as i32)) as u32);
__init[20].val = (((86122530 as i32)) as u32);
__init[21].offset = (((261 as i32)) as u32);
__init[21].val = (((21845 as i32)) as u32);
__init[22].offset = (((262 as i32)) as u32);
__init[22].val = (((17 as i32)) as u32);
__init[23].offset = (((263 as i32)) as u32);
__init[23].val = (((4476996 as i32)) as u32);
__init[24].offset = (((264 as i32)) as u32);
__init[24].val = (((69345826 as i32)) as u32);
__init[25].offset = (((273 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((276 as i32)) as u32);
__init[26].val = (((2236962 as i32)) as u32);
__init[27].offset = (((279 as i32)) as u32);
__init[27].val = (((2 as i32)) as u32);
__init[28].offset = (((283 as i32)) as u32);
__init[28].val = (((8738 as i32)) as u32);
__init[29].offset = (((265 as i32)) as u32);
__init[29].val = (((16384 as i32)) as u32);
__init[30].offset = (((274 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((277 as i32)) as u32);
__init[31].val = (((512 as i32)) as u32);
__init[32].offset = (((284 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].offset = (((266 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((275 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((278 as i32)) as u32);
__init[35].val = (((68173828 as i32)) as u32);
__init[36].offset = (((285 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].offset = (((288 as i32)) as u32);
__init[37].val = (((546 as i32)) as u32);
__init[38].offset = (((289 as i32)) as u32);
__init[38].val = (((273 as i32)) as u32);
__init[39].offset = (((290 as i32)) as u32);
__init[39].val = (0 as u32);
__init[40].offset = (((267 as i32)) as u32);
__init[40].val = (((572662306 as i32)) as u32);
__init[41].offset = (((272 as i32)) as u32);
__init[41].val = (((4 as i32)) as u32);
__init[42].offset = (((271 as i32)) as u32);
__init[42].val = (((2 as i32)) as u32);
__init[43].offset = (((1331 as i32)) as u32);
__init[43].val = (((386 as i32)) as u32);
__init[44].offset = (((68 as i32)) as u32);
__init[44].val = (0 as u32);
__init[45].offset = (((66 as i32)) as u32);
__init[45].val = (0 as u32);
__init[46].offset = (((280 as i32)) as u32);
__init[46].val = (((546 as i32)) as u32);
__init[47].offset = (((281 as i32)) as u32);
__init[47].val = (((273 as i32)) as u32);
__init[48].offset = (((282 as i32)) as u32);
__init[48].val = (((1365 as i32)) as u32);
__init } };
    pub static a640_vbif_regs: [kgsl_regmap_list; 5] = unsafe { { let mut __init: [kgsl_regmap_list; 5] = core::mem::zeroed();
__init[0].offset = (((15363 as i32)) as u32);
__init[0].val = (((464416 as i32)) as u32);
__init[1].offset = (((15364 as i32)) as u32);
__init[1].val = (((464416 as i32)) as u32);
__init[2].offset = (((15365 as i32)) as u32);
__init[2].val = (((464416 as i32)) as u32);
__init[3].offset = (((15366 as i32)) as u32);
__init[3].val = (((464416 as i32)) as u32);
__init[4].offset = (((17 as i32)) as u32);
__init[4].val = (((3 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a650: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((650 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((5 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (0 as u32);
__init.base.features = (10434 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((1179648 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((3145728 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a650_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a650_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a650_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a650_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.pdc_in_aop = ((1 as i32)) != 0;
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (a620_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((16 as i32)) as u32);
__init } };
    pub static a650_hwcg_regs: [kgsl_regmap_list; 49] = unsafe { { let mut __init: [kgsl_regmap_list; 49] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((184 as i32)) as u32);
__init[2].val = (((128 as i32)) as u32);
__init[3].offset = (((188 as i32)) as u32);
__init[3].val = (((62415 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((35791394 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((139810 as i32)) as u32);
__init[8].offset = (((208 as i32)) as u32);
__init[8].val = (((286331153 as i32)) as u32);
__init[9].offset = (((212 as i32)) as u32);
__init[9].val = (((286331153 as i32)) as u32);
__init[10].offset = (((216 as i32)) as u32);
__init[10].val = (((286331153 as i32)) as u32);
__init[11].offset = (((220 as i32)) as u32);
__init[11].val = (((69905 as i32)) as u32);
__init[12].offset = (((224 as i32)) as u32);
__init[12].val = (((2004318071 as i32)) as u32);
__init[13].offset = (((228 as i32)) as u32);
__init[13].val = (((2004318071 as i32)) as u32);
__init[14].offset = (((232 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((236 as i32)) as u32);
__init[15].val = (((489335 as i32)) as u32);
__init[16].offset = (((240 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((244 as i32)) as u32);
__init[17].val = (((16785954 as i32)) as u32);
__init[18].offset = (((248 as i32)) as u32);
__init[18].val = (((8736 as i32)) as u32);
__init[19].offset = (((256 as i32)) as u32);
__init[19].val = (((265984 as i32)) as u32);
__init[20].offset = (((260 as i32)) as u32);
__init[20].val = (((622993442 as i32)) as u32);
__init[21].offset = (((261 as i32)) as u32);
__init[21].val = (((21845 as i32)) as u32);
__init[22].offset = (((262 as i32)) as u32);
__init[22].val = (((17 as i32)) as u32);
__init[23].offset = (((263 as i32)) as u32);
__init[23].val = (((4476996 as i32)) as u32);
__init[24].offset = (((264 as i32)) as u32);
__init[24].val = (((69345826 as i32)) as u32);
__init[25].offset = (((273 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((276 as i32)) as u32);
__init[26].val = (((2236962 as i32)) as u32);
__init[27].offset = (((279 as i32)) as u32);
__init[27].val = (((2 as i32)) as u32);
__init[28].offset = (((283 as i32)) as u32);
__init[28].val = (((8738 as i32)) as u32);
__init[29].offset = (((265 as i32)) as u32);
__init[29].val = (((16384 as i32)) as u32);
__init[30].offset = (((274 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((277 as i32)) as u32);
__init[31].val = (((512 as i32)) as u32);
__init[32].offset = (((284 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].offset = (((266 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((275 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((278 as i32)) as u32);
__init[35].val = (((68173828 as i32)) as u32);
__init[36].offset = (((285 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].offset = (((288 as i32)) as u32);
__init[37].val = (((546 as i32)) as u32);
__init[38].offset = (((289 as i32)) as u32);
__init[38].val = (((273 as i32)) as u32);
__init[39].offset = (((290 as i32)) as u32);
__init[39].val = (((1911 as i32)) as u32);
__init[40].offset = (((267 as i32)) as u32);
__init[40].val = (((572662306 as i32)) as u32);
__init[41].offset = (((272 as i32)) as u32);
__init[41].val = (((4 as i32)) as u32);
__init[42].offset = (((271 as i32)) as u32);
__init[42].val = (((2 as i32)) as u32);
__init[43].offset = (((1331 as i32)) as u32);
__init[43].val = (((386 as i32)) as u32);
__init[44].offset = (((68 as i32)) as u32);
__init[44].val = (0 as u32);
__init[45].offset = (((66 as i32)) as u32);
__init[45].val = (0 as u32);
__init[46].offset = (((280 as i32)) as u32);
__init[46].val = (((546 as i32)) as u32);
__init[47].offset = (((281 as i32)) as u32);
__init[47].val = (((273 as i32)) as u32);
__init[48].offset = (((282 as i32)) as u32);
__init[48].val = (((1365 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a650v2: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((650 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((5 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (10702 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((1179648 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((3145728 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a650_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a650_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a650_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a650_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.pdc_in_aop = ((1 as i32)) != 0;
__init.hang_detect_cycles = (((262143 as i32)) as u32);
__init.protected_regs = (((&raw const (a620_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((16 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a660: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((660 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((6 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (0 as u32);
__init.base.features = (10438 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((1572864 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((3145728 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a660_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a660_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a660_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a660_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.protected_regs = (((&raw const (a660_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.pdc_in_aop = ((1 as i32)) != 0;
__init.ctxt_record_size = (((2555904 as i32)) as u64);
__init } };
    pub static adreno_gpu_core_a660v2: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((660 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((6 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (10694 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((1572864 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((3145728 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a660_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a660_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a660_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a660_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.protected_regs = (((&raw const (a660_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.pdc_in_aop = ((1 as i32)) != 0;
__init.ctxt_record_size = (((2555904 as i32)) as u64);
__init } };
    pub static adreno_gpu_core_a663: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((663 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((6 as i32)) as u32);
__init.base.minor = (((3 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (2438 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_perfcounters))) as *const adreno_perfcounters);
__init.base.gmem_size = (((1572864 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((3145728 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a660_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a663_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a663_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a663_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((54 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.protected_regs = (((&raw const (a663_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((13 as i32)) as u32);
__init.pdc_in_aop = ((1 as i32)) != 0;
__init.ctxt_record_size = (((2555904 as i32)) as u64);
__init } };
    pub static a663_hwcg_regs: [kgsl_regmap_list; 54] = unsafe { { let mut __init: [kgsl_regmap_list; 54] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((184 as i32)) as u32);
__init[2].val = (((128 as i32)) as u32);
__init[3].offset = (((188 as i32)) as u32);
__init[3].val = (((62415 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((572662306 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((139810 as i32)) as u32);
__init[8].offset = (((208 as i32)) as u32);
__init[8].val = (((286331153 as i32)) as u32);
__init[9].offset = (((212 as i32)) as u32);
__init[9].val = (((286331153 as i32)) as u32);
__init[10].offset = (((216 as i32)) as u32);
__init[10].val = (((286331153 as i32)) as u32);
__init[11].offset = (((220 as i32)) as u32);
__init[11].val = (((69905 as i32)) as u32);
__init[12].offset = (((224 as i32)) as u32);
__init[12].val = (((2004318071 as i32)) as u32);
__init[13].offset = (((228 as i32)) as u32);
__init[13].val = (((2004318071 as i32)) as u32);
__init[14].offset = (((232 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((236 as i32)) as u32);
__init[15].val = (((489335 as i32)) as u32);
__init[16].offset = (((240 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((244 as i32)) as u32);
__init[17].val = (((16785954 as i32)) as u32);
__init[18].offset = (((248 as i32)) as u32);
__init[18].val = (((8736 as i32)) as u32);
__init[19].offset = (((256 as i32)) as u32);
__init[19].val = (((265984 as i32)) as u32);
__init[20].offset = (((260 as i32)) as u32);
__init[20].val = (((622993442 as i32)) as u32);
__init[21].offset = (((261 as i32)) as u32);
__init[21].val = (((21845 as i32)) as u32);
__init[22].offset = (((262 as i32)) as u32);
__init[22].val = (((17 as i32)) as u32);
__init[23].offset = (((263 as i32)) as u32);
__init[23].val = (((4476996 as i32)) as u32);
__init[24].offset = (((264 as i32)) as u32);
__init[24].val = (((69345826 as i32)) as u32);
__init[25].offset = (((273 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((276 as i32)) as u32);
__init[26].val = (((2236962 as i32)) as u32);
__init[27].offset = (((279 as i32)) as u32);
__init[27].val = (((2 as i32)) as u32);
__init[28].offset = (((283 as i32)) as u32);
__init[28].val = (((8738 as i32)) as u32);
__init[29].offset = (((265 as i32)) as u32);
__init[29].val = (((16384 as i32)) as u32);
__init[30].offset = (((274 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((277 as i32)) as u32);
__init[31].val = (((512 as i32)) as u32);
__init[32].offset = (((284 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].offset = (((266 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((275 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((278 as i32)) as u32);
__init[35].val = (((68173828 as i32)) as u32);
__init[36].offset = (((285 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].offset = (((288 as i32)) as u32);
__init[37].val = (((546 as i32)) as u32);
__init[38].offset = (((289 as i32)) as u32);
__init[38].val = (((273 as i32)) as u32);
__init[39].offset = (((290 as i32)) as u32);
__init[39].val = (0 as u32);
__init[40].offset = (((267 as i32)) as u32);
__init[40].val = (((572662306 as i32)) as u32);
__init[41].offset = (((272 as i32)) as u32);
__init[41].val = (((4 as i32)) as u32);
__init[42].offset = (((271 as i32)) as u32);
__init[42].val = (((2 as i32)) as u32);
__init[43].offset = (((174 as i32)) as u32);
__init[43].val = (2326309506 as u32);
__init[44].offset = (((1331 as i32)) as u32);
__init[44].val = (((386 as i32)) as u32);
__init[45].offset = (((68 as i32)) as u32);
__init[45].val = (0 as u32);
__init[46].offset = (((66 as i32)) as u32);
__init[46].val = (0 as u32);
__init[47].offset = (((280 as i32)) as u32);
__init[47].val = (((546 as i32)) as u32);
__init[48].offset = (((281 as i32)) as u32);
__init[48].val = (((273 as i32)) as u32);
__init[49].offset = (((282 as i32)) as u32);
__init[49].val = (((1365 as i32)) as u32);
__init[50].offset = (((146185 as i32)) as u32);
__init[50].val = (((131584 as i32)) as u32);
__init[51].offset = (((146186 as i32)) as u32);
__init[51].val = (((65809 as i32)) as u32);
__init[52].offset = (((146187 as i32)) as u32);
__init[52].val = (((21845 as i32)) as u32);
__init[53].offset = (((129026 as i32)) as u32);
__init[53].val = (0 as u32);
__init } };
    pub static a663_protected_regs: [adreno_protected_regs; 36] = unsafe { { let mut __init: [adreno_protected_regs; 36] = core::mem::zeroed();
__init[0].reg = (((2128 as i32)) as u32);
__init[0].start = (0 as u32);
__init[0].end = (((1279 as i32)) as u32);
__init[0].noaccess = (0 as u32);
__init[1].reg = (((2129 as i32)) as u32);
__init[1].start = (((1281 as i32)) as u32);
__init[1].end = (((1286 as i32)) as u32);
__init[1].noaccess = (0 as u32);
__init[2].reg = (((2130 as i32)) as u32);
__init[2].start = (((1291 as i32)) as u32);
__init[2].end = (((2047 as i32)) as u32);
__init[2].noaccess = (0 as u32);
__init[3].reg = (((2131 as i32)) as u32);
__init[3].start = (((1294 as i32)) as u32);
__init[3].end = (((1294 as i32)) as u32);
__init[3].noaccess = (((1 as i32)) as u32);
__init[4].reg = (((2132 as i32)) as u32);
__init[4].start = (((1296 as i32)) as u32);
__init[4].end = (((1296 as i32)) as u32);
__init[4].noaccess = (((1 as i32)) as u32);
__init[5].reg = (((2133 as i32)) as u32);
__init[5].start = (((1332 as i32)) as u32);
__init[5].end = (((1332 as i32)) as u32);
__init[5].noaccess = (((1 as i32)) as u32);
__init[6].reg = (((2134 as i32)) as u32);
__init[6].start = (((2048 as i32)) as u32);
__init[6].end = (((2178 as i32)) as u32);
__init[6].noaccess = (((1 as i32)) as u32);
__init[7].reg = (((2135 as i32)) as u32);
__init[7].start = (((2208 as i32)) as u32);
__init[7].end = (((2216 as i32)) as u32);
__init[7].noaccess = (((1 as i32)) as u32);
__init[8].reg = (((2136 as i32)) as u32);
__init[8].start = (((2219 as i32)) as u32);
__init[8].end = (((2255 as i32)) as u32);
__init[8].noaccess = (((1 as i32)) as u32);
__init[9].reg = (((2137 as i32)) as u32);
__init[9].start = (((2256 as i32)) as u32);
__init[9].end = (((2444 as i32)) as u32);
__init[9].noaccess = (0 as u32);
__init[10].reg = (((2138 as i32)) as u32);
__init[10].start = (((2304 as i32)) as u32);
__init[10].end = (((2381 as i32)) as u32);
__init[10].noaccess = (((1 as i32)) as u32);
__init[11].reg = (((2139 as i32)) as u32);
__init[11].start = (((2445 as i32)) as u32);
__init[11].end = (((3071 as i32)) as u32);
__init[11].noaccess = (((1 as i32)) as u32);
__init[12].reg = (((2140 as i32)) as u32);
__init[12].start = (((3584 as i32)) as u32);
__init[12].end = (((3585 as i32)) as u32);
__init[12].noaccess = (((1 as i32)) as u32);
__init[13].reg = (((2141 as i32)) as u32);
__init[13].start = (((3587 as i32)) as u32);
__init[13].end = (((3599 as i32)) as u32);
__init[13].noaccess = (((1 as i32)) as u32);
__init[14].reg = (((2142 as i32)) as u32);
__init[14].start = (((15360 as i32)) as u32);
__init[14].end = (((15555 as i32)) as u32);
__init[14].noaccess = (((1 as i32)) as u32);
__init[15].reg = (((2143 as i32)) as u32);
__init[15].start = (((15556 as i32)) as u32);
__init[15].end = (((23747 as i32)) as u32);
__init[15].noaccess = (0 as u32);
__init[16].reg = (((2144 as i32)) as u32);
__init[16].start = (((34352 as i32)) as u32);
__init[16].end = (((34815 as i32)) as u32);
__init[16].noaccess = (((1 as i32)) as u32);
__init[17].reg = (((2145 as i32)) as u32);
__init[17].start = (((36352 as i32)) as u32);
__init[17].end = (((36352 as i32)) as u32);
__init[17].noaccess = (((1 as i32)) as u32);
__init[18].reg = (((2146 as i32)) as u32);
__init[18].start = (((36360 as i32)) as u32);
__init[18].end = (((36360 as i32)) as u32);
__init[18].noaccess = (((1 as i32)) as u32);
__init[19].reg = (((2147 as i32)) as u32);
__init[19].start = (((36432 as i32)) as u32);
__init[19].end = (((36463 as i32)) as u32);
__init[19].noaccess = (((1 as i32)) as u32);
__init[20].reg = (((2148 as i32)) as u32);
__init[20].start = (((36480 as i32)) as u32);
__init[20].end = (((37119 as i32)) as u32);
__init[20].noaccess = (((1 as i32)) as u32);
__init[21].reg = (((2149 as i32)) as u32);
__init[21].start = (((38436 as i32)) as u32);
__init[21].end = (((38911 as i32)) as u32);
__init[21].noaccess = (((1 as i32)) as u32);
__init[22].reg = (((2150 as i32)) as u32);
__init[22].start = (((40544 as i32)) as u32);
__init[22].end = (((40561 as i32)) as u32);
__init[22].noaccess = (((1 as i32)) as u32);
__init[23].reg = (((2151 as i32)) as u32);
__init[23].start = (((40568 as i32)) as u32);
__init[23].end = (((40959 as i32)) as u32);
__init[23].noaccess = (((1 as i32)) as u32);
__init[24].reg = (((2152 as i32)) as u32);
__init[24].start = (((42544 as i32)) as u32);
__init[24].end = (((43007 as i32)) as u32);
__init[24].noaccess = (((1 as i32)) as u32);
__init[25].reg = (((2153 as i32)) as u32);
__init[25].start = (((44546 as i32)) as u32);
__init[25].end = (((44546 as i32)) as u32);
__init[25].noaccess = (((1 as i32)) as u32);
__init[26].reg = (((2154 as i32)) as u32);
__init[26].start = (((44624 as i32)) as u32);
__init[26].end = (((44927 as i32)) as u32);
__init[26].noaccess = (((1 as i32)) as u32);
__init[27].reg = (((2155 as i32)) as u32);
__init[27].start = (((46596 as i32)) as u32);
__init[27].end = (((46596 as i32)) as u32);
__init[27].noaccess = (((1 as i32)) as u32);
__init[28].reg = (((2156 as i32)) as u32);
__init[28].start = (((46600 as i32)) as u32);
__init[28].end = (((46606 as i32)) as u32);
__init[28].noaccess = (((1 as i32)) as u32);
__init[29].reg = (((2157 as i32)) as u32);
__init[29].start = (((48642 as i32)) as u32);
__init[29].end = (((48643 as i32)) as u32);
__init[29].noaccess = (((1 as i32)) as u32);
__init[30].reg = (((2158 as i32)) as u32);
__init[30].start = (((48672 as i32)) as u32);
__init[30].end = (((49023 as i32)) as u32);
__init[30].noaccess = (((1 as i32)) as u32);
__init[31].reg = (((2159 as i32)) as u32);
__init[31].start = (((53248 as i32)) as u32);
__init[31].end = (((54783 as i32)) as u32);
__init[31].noaccess = (((1 as i32)) as u32);
__init[32].reg = (((2160 as i32)) as u32);
__init[32].start = (((61440 as i32)) as u32);
__init[32].end = (((64511 as i32)) as u32);
__init[32].noaccess = (((1 as i32)) as u32);
__init[33].reg = (((2161 as i32)) as u32);
__init[33].start = (((64512 as i32)) as u32);
__init[33].end = (((72703 as i32)) as u32);
__init[33].noaccess = (0 as u32);
__init[34].reg = (((2175 as i32)) as u32);
__init[34].start = (((72704 as i32)) as u32);
__init[34].end = (0 as u32);
__init[34].noaccess = (((1 as i32)) as u32);
__init[35].reg = (0 as u32);
__init } };
    pub static adreno_gpu_core_a680: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((680 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((8 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (198 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((2097152 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((4194304 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a640_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a640_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a680_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a640_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((16 as i32)) as u32);
__init } };
    pub static a680_hwcg_regs: [kgsl_regmap_list; 49] = unsafe { { let mut __init: [kgsl_regmap_list; 49] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((184 as i32)) as u32);
__init[2].val = (((128 as i32)) as u32);
__init[3].offset = (((188 as i32)) as u32);
__init[3].val = (((62415 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((572662306 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((139810 as i32)) as u32);
__init[8].offset = (((208 as i32)) as u32);
__init[8].val = (((286331153 as i32)) as u32);
__init[9].offset = (((212 as i32)) as u32);
__init[9].val = (((286331153 as i32)) as u32);
__init[10].offset = (((216 as i32)) as u32);
__init[10].val = (((286331153 as i32)) as u32);
__init[11].offset = (((220 as i32)) as u32);
__init[11].val = (((69905 as i32)) as u32);
__init[12].offset = (((224 as i32)) as u32);
__init[12].val = (0 as u32);
__init[13].offset = (((228 as i32)) as u32);
__init[13].val = (0 as u32);
__init[14].offset = (((232 as i32)) as u32);
__init[14].val = (0 as u32);
__init[15].offset = (((236 as i32)) as u32);
__init[15].val = (0 as u32);
__init[16].offset = (((240 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((244 as i32)) as u32);
__init[17].val = (((16785954 as i32)) as u32);
__init[18].offset = (((248 as i32)) as u32);
__init[18].val = (((8736 as i32)) as u32);
__init[19].offset = (((256 as i32)) as u32);
__init[19].val = (((265984 as i32)) as u32);
__init[20].offset = (((260 as i32)) as u32);
__init[20].val = (((86122530 as i32)) as u32);
__init[21].offset = (((261 as i32)) as u32);
__init[21].val = (((21845 as i32)) as u32);
__init[22].offset = (((262 as i32)) as u32);
__init[22].val = (((17 as i32)) as u32);
__init[23].offset = (((263 as i32)) as u32);
__init[23].val = (((4476996 as i32)) as u32);
__init[24].offset = (((264 as i32)) as u32);
__init[24].val = (((69345826 as i32)) as u32);
__init[25].offset = (((273 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((276 as i32)) as u32);
__init[26].val = (((2236962 as i32)) as u32);
__init[27].offset = (((279 as i32)) as u32);
__init[27].val = (((2 as i32)) as u32);
__init[28].offset = (((283 as i32)) as u32);
__init[28].val = (((8738 as i32)) as u32);
__init[29].offset = (((265 as i32)) as u32);
__init[29].val = (((16384 as i32)) as u32);
__init[30].offset = (((274 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((277 as i32)) as u32);
__init[31].val = (((512 as i32)) as u32);
__init[32].offset = (((284 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].offset = (((266 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((275 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((278 as i32)) as u32);
__init[35].val = (((68173828 as i32)) as u32);
__init[36].offset = (((285 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].offset = (((267 as i32)) as u32);
__init[37].val = (((572662306 as i32)) as u32);
__init[38].offset = (((272 as i32)) as u32);
__init[38].val = (((4 as i32)) as u32);
__init[39].offset = (((271 as i32)) as u32);
__init[39].val = (((2 as i32)) as u32);
__init[40].offset = (((174 as i32)) as u32);
__init[40].val = (2326309506 as u32);
__init[41].offset = (((1331 as i32)) as u32);
__init[41].val = (((386 as i32)) as u32);
__init[42].offset = (((68 as i32)) as u32);
__init[42].val = (0 as u32);
__init[43].offset = (((66 as i32)) as u32);
__init[43].val = (0 as u32);
__init[44].offset = (((280 as i32)) as u32);
__init[44].val = (((546 as i32)) as u32);
__init[45].offset = (((281 as i32)) as u32);
__init[45].val = (((273 as i32)) as u32);
__init[46].offset = (((282 as i32)) as u32);
__init[46].val = (((1365 as i32)) as u32);
__init[47].offset = (((108675 as i32)) as u32);
__init[47].val = (((1 as i32)) as u32);
__init[48].offset = (((108676 as i32)) as u32);
__init[48].val = (((1 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a612: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((612 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (((2 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (198 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_rgmu_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((135168 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.prim_fifo_threshold = (((524288 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a612_rgmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a612_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a612_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((46 as u64)) as u32);
__init.vbif = (((&raw const (a640_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((4194303 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static a612_hwcg_regs: [kgsl_regmap_list; 46] = unsafe { { let mut __init: [kgsl_regmap_list; 46] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((572662306 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((184 as i32)) as u32);
__init[2].val = (((129 as i32)) as u32);
__init[3].offset = (((188 as i32)) as u32);
__init[3].val = (((62415 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((572662306 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((139810 as i32)) as u32);
__init[8].offset = (((208 as i32)) as u32);
__init[8].val = (((286331153 as i32)) as u32);
__init[9].offset = (((212 as i32)) as u32);
__init[9].val = (((286331153 as i32)) as u32);
__init[10].offset = (((216 as i32)) as u32);
__init[10].val = (((286331153 as i32)) as u32);
__init[11].offset = (((220 as i32)) as u32);
__init[11].val = (((69905 as i32)) as u32);
__init[12].offset = (((224 as i32)) as u32);
__init[12].val = (((2004318071 as i32)) as u32);
__init[13].offset = (((228 as i32)) as u32);
__init[13].val = (((2004318071 as i32)) as u32);
__init[14].offset = (((232 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((236 as i32)) as u32);
__init[15].val = (((489335 as i32)) as u32);
__init[16].offset = (((240 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((244 as i32)) as u32);
__init[17].val = (((18883106 as i32)) as u32);
__init[18].offset = (((248 as i32)) as u32);
__init[18].val = (((8736 as i32)) as u32);
__init[19].offset = (((256 as i32)) as u32);
__init[19].val = (((265984 as i32)) as u32);
__init[20].offset = (((260 as i32)) as u32);
__init[20].val = (((89268258 as i32)) as u32);
__init[21].offset = (((261 as i32)) as u32);
__init[21].val = (((21845 as i32)) as u32);
__init[22].offset = (((262 as i32)) as u32);
__init[22].val = (((17 as i32)) as u32);
__init[23].offset = (((263 as i32)) as u32);
__init[23].val = (((4476996 as i32)) as u32);
__init[24].offset = (((264 as i32)) as u32);
__init[24].val = (((69345826 as i32)) as u32);
__init[25].offset = (((273 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((276 as i32)) as u32);
__init[26].val = (((35791394 as i32)) as u32);
__init[27].offset = (((279 as i32)) as u32);
__init[27].val = (((2 as i32)) as u32);
__init[28].offset = (((283 as i32)) as u32);
__init[28].val = (((8738 as i32)) as u32);
__init[29].offset = (((265 as i32)) as u32);
__init[29].val = (((16384 as i32)) as u32);
__init[30].offset = (((274 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((277 as i32)) as u32);
__init[31].val = (((512 as i32)) as u32);
__init[32].offset = (((284 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].offset = (((266 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((275 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((278 as i32)) as u32);
__init[35].val = (((68173828 as i32)) as u32);
__init[36].offset = (((285 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].offset = (((267 as i32)) as u32);
__init[37].val = (((572662306 as i32)) as u32);
__init[38].offset = (((272 as i32)) as u32);
__init[38].val = (((4 as i32)) as u32);
__init[39].offset = (((271 as i32)) as u32);
__init[39].val = (((2 as i32)) as u32);
__init[40].offset = (((1331 as i32)) as u32);
__init[40].val = (((386 as i32)) as u32);
__init[41].offset = (((68 as i32)) as u32);
__init[41].val = (0 as u32);
__init[42].offset = (((66 as i32)) as u32);
__init[42].val = (0 as u32);
__init[43].offset = (((280 as i32)) as u32);
__init[43].val = (((546 as i32)) as u32);
__init[44].offset = (((281 as i32)) as u32);
__init[44].val = (((273 as i32)) as u32);
__init[45].offset = (((282 as i32)) as u32);
__init[45].val = (((1365 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a616: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((616 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (((6 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (198 as u64);
__init.base.gpudev = (((&raw const (adreno_a630_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((524288 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.prim_fifo_threshold = (((98304 as i32)) as u32);
__init.gmu_major = (((1 as i32)) as u32);
__init.gmu_minor = (((3 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a630_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a615_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a615_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((63 as u64)) as u32);
__init.vbif = (((&raw const (a615_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((1 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a610: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((610 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (6 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((135168 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.prim_fifo_threshold = (((524288 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a610_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a612_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((46 as u64)) as u32);
__init.vbif = (((&raw const (a640_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((262143 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a611: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((611 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((1 as i32)) as u32);
__init.base.minor = (((1 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-a611\0".as_ptr()) as *const u8);
__init.base.features = (6 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((135168 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.prim_fifo_threshold = (((524288 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a610_zap.mbn\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a612_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((46 as u64)) as u32);
__init.vbif = (((&raw const (a640_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((262143 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a660_shima: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((660 as i32)) as u32);
__init.base.core = (((6 as i32)) as u32);
__init.base.major = (((6 as i32)) as u32);
__init.base.minor = (0 as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-a660-shima\0".as_ptr()) as *const u8);
__init.base.features = (2502 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((1572864 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((3145728 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a660_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a660_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a660_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a660_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((262143 as i32)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.protected_regs = (((&raw const (a660_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((15 as i32)) as u32);
__init.pdc_in_aop = ((1 as i32)) != 0;
__init.ctxt_record_size = (((2555904 as i32)) as u64);
__init } };
    pub static adreno_gpu_core_gen6_3_26_0: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((203264 as i32)) as u32);
__init.base.core = (((!((0 as i32)))) as u32);
__init.base.major = (((!((0 as i32)))) as u32);
__init.base.minor = (((!((0 as i32)))) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen6-3-26-0\0".as_ptr()) as *const u8);
__init.base.features = (134 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((1048576 as i32)) as u32);
__init.base.gmem_size = (((135168 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((524288 as i32)) as u32);
__init.sqefw_name = ((b"a630_sqe.fw\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen6_3_26_0_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a612_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((46 as u64)) as u32);
__init.vbif = (((&raw const (a640_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((4194303 as i32)) as u32);
__init.protected_regs = (((&raw const (a630_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((15 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_a702: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((702 as i32)) as u32);
__init.base.core = (((7 as i32)) as u32);
__init.base.major = (0 as u32);
__init.base.minor = (((2 as i32)) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.features = (2054 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gpudev))) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_legacy_perfcounters))) as *const adreno_perfcounters);
__init.base.gmem_size = (((131072 as i32)) as u64);
__init.base.bus_width = (((16 as i32)) as u32);
__init.base.snapshot_size = (((1048576 as i32)) as u32);
__init.prim_fifo_threshold = (((49152 as i32)) as u32);
__init.sqefw_name = ((b"a702_sqe.fw\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a702_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a702_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((55 as u64)) as u32);
__init.vbif = (((&raw const (a640_vbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((262143 as i32)) as u32);
__init.protected_regs = (((&raw const (a620_protected_regs))) as *const adreno_protected_regs);
__init.highest_bank_bit = (((14 as i32)) as u32);
__init } };
    pub static a702_hwcg_regs: [kgsl_regmap_list; 55] = unsafe { { let mut __init: [kgsl_regmap_list; 55] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((572662306 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((35791392 as i32)) as u32);
__init[2].offset = (((184 as i32)) as u32);
__init[2].val = (((129 as i32)) as u32);
__init[3].offset = (((188 as i32)) as u32);
__init[3].val = (((62415 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((572662306 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((139810 as i32)) as u32);
__init[8].offset = (((208 as i32)) as u32);
__init[8].val = (((286331153 as i32)) as u32);
__init[9].offset = (((212 as i32)) as u32);
__init[9].val = (((286331153 as i32)) as u32);
__init[10].offset = (((216 as i32)) as u32);
__init[10].val = (((286331153 as i32)) as u32);
__init[11].offset = (((220 as i32)) as u32);
__init[11].val = (((69905 as i32)) as u32);
__init[12].offset = (((224 as i32)) as u32);
__init[12].val = (((2004318071 as i32)) as u32);
__init[13].offset = (((228 as i32)) as u32);
__init[13].val = (((2004318071 as i32)) as u32);
__init[14].offset = (((232 as i32)) as u32);
__init[14].val = (((2004318071 as i32)) as u32);
__init[15].offset = (((236 as i32)) as u32);
__init[15].val = (((489335 as i32)) as u32);
__init[16].offset = (((240 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((244 as i32)) as u32);
__init[17].val = (((18883106 as i32)) as u32);
__init[18].offset = (((248 as i32)) as u32);
__init[18].val = (((8736 as i32)) as u32);
__init[19].offset = (((256 as i32)) as u32);
__init[19].val = (((265984 as i32)) as u32);
__init[20].offset = (((260 as i32)) as u32);
__init[20].val = (((89268258 as i32)) as u32);
__init[21].offset = (((261 as i32)) as u32);
__init[21].val = (((21845 as i32)) as u32);
__init[22].offset = (((262 as i32)) as u32);
__init[22].val = (((17 as i32)) as u32);
__init[23].offset = (((263 as i32)) as u32);
__init[23].val = (((4476996 as i32)) as u32);
__init[24].offset = (((264 as i32)) as u32);
__init[24].val = (((69345826 as i32)) as u32);
__init[25].offset = (((273 as i32)) as u32);
__init[25].val = (((8738 as i32)) as u32);
__init[26].offset = (((276 as i32)) as u32);
__init[26].val = (((35791394 as i32)) as u32);
__init[27].offset = (((279 as i32)) as u32);
__init[27].val = (((2 as i32)) as u32);
__init[28].offset = (((283 as i32)) as u32);
__init[28].val = (((8738 as i32)) as u32);
__init[29].offset = (((265 as i32)) as u32);
__init[29].val = (((16384 as i32)) as u32);
__init[30].offset = (((274 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((277 as i32)) as u32);
__init[31].val = (((512 as i32)) as u32);
__init[32].offset = (((284 as i32)) as u32);
__init[32].val = (0 as u32);
__init[33].offset = (((266 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((275 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((278 as i32)) as u32);
__init[35].val = (((68173828 as i32)) as u32);
__init[36].offset = (((285 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].offset = (((267 as i32)) as u32);
__init[37].val = (((572662306 as i32)) as u32);
__init[38].offset = (((272 as i32)) as u32);
__init[38].val = (((4 as i32)) as u32);
__init[39].offset = (((271 as i32)) as u32);
__init[39].val = (((2 as i32)) as u32);
__init[40].offset = (((1331 as i32)) as u32);
__init[40].val = (((386 as i32)) as u32);
__init[41].offset = (((68 as i32)) as u32);
__init[41].val = (0 as u32);
__init[42].offset = (((66 as i32)) as u32);
__init[42].val = (0 as u32);
__init[43].offset = (((280 as i32)) as u32);
__init[43].val = (((546 as i32)) as u32);
__init[44].offset = (((281 as i32)) as u32);
__init[44].val = (((273 as i32)) as u32);
__init[45].offset = (((282 as i32)) as u32);
__init[45].val = (((1365 as i32)) as u32);
__init[46].offset = (((291 as i32)) as u32);
__init[46].val = (((546 as i32)) as u32);
__init[47].offset = (((292 as i32)) as u32);
__init[47].val = (0 as u32);
__init[48].offset = (((293 as i32)) as u32);
__init[48].val = (0 as u32);
__init[49].offset = (((299 as i32)) as u32);
__init[49].val = (((2236962 as i32)) as u32);
__init[50].offset = (((297 as i32)) as u32);
__init[50].val = (0 as u32);
__init[51].offset = (((298 as i32)) as u32);
__init[51].val = (0 as u32);
__init[52].offset = (((294 as i32)) as u32);
__init[52].val = (((2 as i32)) as u32);
__init[53].offset = (((295 as i32)) as u32);
__init[53].val = (0 as u32);
__init[54].offset = (((296 as i32)) as u32);
__init[54].val = (0 as u32);
__init } };
    pub static adreno_gpu_core_gen7_0_0: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((458752 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (0 as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-0-0\0".as_ptr()) as *const u8);
__init.base.features = (14790 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((2097152 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((4194304 as i32)) as u32);
__init.gmu_fw_version = (((1073741824 as i32)) as u32);
__init.sqefw_name = ((b"a730_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70000.bin\0".as_ptr()) as *const u8);
__init.gmufw_bak_name = ((b"c500_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a730_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_0_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((53 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_0_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_0_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((4 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gen7_snapshot_block_list = (((&raw const (gen7_0_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.preempt_level = (((1 as i32)) as u32);
__init.ctxt_record_size = (((2928640 as i32)) as u64);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init } };
    pub static gen7_0_0_hwcg_regs: [kgsl_regmap_list; 53] = unsafe { { let mut __init: [kgsl_regmap_list; 53] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((33694242 as i32)) as u32);
__init[2].offset = (((188 as i32)) as u32);
__init[2].val = (((62415 as i32)) as u32);
__init[3].offset = (((184 as i32)) as u32);
__init[3].val = (((128 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((572662304 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((2236962 as i32)) as u32);
__init[8].offset = (((224 as i32)) as u32);
__init[8].val = (((2004318071 as i32)) as u32);
__init[9].offset = (((228 as i32)) as u32);
__init[9].val = (((2004318071 as i32)) as u32);
__init[10].offset = (((232 as i32)) as u32);
__init[10].val = (((2004318071 as i32)) as u32);
__init[11].offset = (((236 as i32)) as u32);
__init[11].val = (((489335 as i32)) as u32);
__init[12].offset = (((208 as i32)) as u32);
__init[12].val = (((286331153 as i32)) as u32);
__init[13].offset = (((212 as i32)) as u32);
__init[13].val = (((286331153 as i32)) as u32);
__init[14].offset = (((216 as i32)) as u32);
__init[14].val = (((286331153 as i32)) as u32);
__init[15].offset = (((220 as i32)) as u32);
__init[15].val = (((69905 as i32)) as u32);
__init[16].offset = (((267 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((272 as i32)) as u32);
__init[17].val = (((4 as i32)) as u32);
__init[18].offset = (((271 as i32)) as u32);
__init[18].val = (((2 as i32)) as u32);
__init[19].offset = (((240 as i32)) as u32);
__init[19].val = (((572662306 as i32)) as u32);
__init[20].offset = (((244 as i32)) as u32);
__init[20].val = (((16785954 as i32)) as u32);
__init[21].offset = (((248 as i32)) as u32);
__init[21].val = (((8736 as i32)) as u32);
__init[22].offset = (((256 as i32)) as u32);
__init[22].val = (((1140854528 as i32)) as u32);
__init[23].offset = (((260 as i32)) as u32);
__init[23].val = (((622993442 as i32)) as u32);
__init[24].offset = (((261 as i32)) as u32);
__init[24].val = (((5592405 as i32)) as u32);
__init[25].offset = (((262 as i32)) as u32);
__init[25].val = (((17 as i32)) as u32);
__init[26].offset = (((263 as i32)) as u32);
__init[26].val = (((4456516 as i32)) as u32);
__init[27].offset = (((264 as i32)) as u32);
__init[27].val = (((69345826 as i32)) as u32);
__init[28].offset = (((646 as i32)) as u32);
__init[28].val = (((546 as i32)) as u32);
__init[29].offset = (((645 as i32)) as u32);
__init[29].val = (((2236962 as i32)) as u32);
__init[30].offset = (((276 as i32)) as u32);
__init[30].val = (((35791395 as i32)) as u32);
__init[31].offset = (((273 as i32)) as u32);
__init[31].val = (((8738 as i32)) as u32);
__init[32].offset = (((648 as i32)) as u32);
__init[32].val = (((2236962 as i32)) as u32);
__init[33].offset = (((647 as i32)) as u32);
__init[33].val = (((8738 as i32)) as u32);
__init[34].offset = (((266 as i32)) as u32);
__init[34].val = (0 as u32);
__init[35].offset = (((278 as i32)) as u32);
__init[35].val = (((68173828 as i32)) as u32);
__init[36].offset = (((275 as i32)) as u32);
__init[36].val = (0 as u32);
__init[37].offset = (((265 as i32)) as u32);
__init[37].val = (((16384 as i32)) as u32);
__init[38].offset = (((277 as i32)) as u32);
__init[38].val = (((512 as i32)) as u32);
__init[39].offset = (((274 as i32)) as u32);
__init[39].val = (((8738 as i32)) as u32);
__init[40].offset = (((283 as i32)) as u32);
__init[40].val = (((8738 as i32)) as u32);
__init[41].offset = (((284 as i32)) as u32);
__init[41].val = (0 as u32);
__init[42].offset = (((285 as i32)) as u32);
__init[42].val = (0 as u32);
__init[43].offset = (((279 as i32)) as u32);
__init[43].val = (((2 as i32)) as u32);
__init[44].offset = (((644 as i32)) as u32);
__init[44].val = (((1431655762 as i32)) as u32);
__init[45].offset = (((608 as i32)) as u32);
__init[45].val = (((547 as i32)) as u32);
__init[46].offset = (((174 as i32)) as u32);
__init[46].val = (2326309506 as u32);
__init[47].offset = (((1331 as i32)) as u32);
__init[47].val = (((386 as i32)) as u32);
__init[48].offset = (((68 as i32)) as u32);
__init[48].val = (0 as u32);
__init[49].offset = (((66 as i32)) as u32);
__init[49].val = (0 as u32);
__init[50].offset = (((280 as i32)) as u32);
__init[50].val = (((546 as i32)) as u32);
__init[51].offset = (((281 as i32)) as u32);
__init[51].val = (((273 as i32)) as u32);
__init[52].offset = (((282 as i32)) as u32);
__init[52].val = (((1365 as i32)) as u32);
__init } };
    pub static gen7_0_0_ao_hwcg_regs: [kgsl_regmap_list; 3] = unsafe { { let mut __init: [kgsl_regmap_list; 3] = core::mem::zeroed();
__init[0].offset = (((146185 as i32)) as u32);
__init[0].val = (((131072 as i32)) as u32);
__init[1].offset = (((146186 as i32)) as u32);
__init[1].val = (((65809 as i32)) as u32);
__init[2].offset = (((146187 as i32)) as u32);
__init[2].val = (((21845 as i32)) as u32);
__init } };
    pub static gen7_0_0_gbif_cx_regs: [kgsl_regmap_list; 4] = unsafe { { let mut __init: [kgsl_regmap_list; 4] = core::mem::zeroed();
__init[0].offset = (((15363 as i32)) as u32);
__init[0].val = (((464416 as i32)) as u32);
__init[1].offset = (((15364 as i32)) as u32);
__init[1].val = (((464416 as i32)) as u32);
__init[2].offset = (((15365 as i32)) as u32);
__init[2].val = (((464416 as i32)) as u32);
__init[3].offset = (((15366 as i32)) as u32);
__init[3].val = (((464416 as i32)) as u32);
__init } };
    pub static gen7_0_0_protected_regs: [gen7_protected_regs; 47] = unsafe { { let mut __init: [gen7_protected_regs; 47] = core::mem::zeroed();
__init[0].reg = (((2128 as i32)) as u32);
__init[0].start = (0 as u32);
__init[0].end = (((1279 as i32)) as u32);
__init[0].noaccess = (0 as u32);
__init[1].reg = (((2129 as i32)) as u32);
__init[1].start = (((1291 as i32)) as u32);
__init[1].end = (((1379 as i32)) as u32);
__init[1].noaccess = (0 as u32);
__init[2].reg = (((2130 as i32)) as u32);
__init[2].start = (((1294 as i32)) as u32);
__init[2].end = (((1294 as i32)) as u32);
__init[2].noaccess = (((1 as i32)) as u32);
__init[3].reg = (((2131 as i32)) as u32);
__init[3].start = (((1296 as i32)) as u32);
__init[3].end = (((1296 as i32)) as u32);
__init[3].noaccess = (((1 as i32)) as u32);
__init[4].reg = (((2132 as i32)) as u32);
__init[4].start = (((1332 as i32)) as u32);
__init[4].end = (((1332 as i32)) as u32);
__init[4].noaccess = (((1 as i32)) as u32);
__init[5].reg = (((2133 as i32)) as u32);
__init[5].start = (((1531 as i32)) as u32);
__init[5].end = (((1688 as i32)) as u32);
__init[5].noaccess = (0 as u32);
__init[6].reg = (((2134 as i32)) as u32);
__init[6].start = (((1689 as i32)) as u32);
__init[6].end = (((2178 as i32)) as u32);
__init[6].noaccess = (((1 as i32)) as u32);
__init[7].reg = (((2135 as i32)) as u32);
__init[7].start = (((2208 as i32)) as u32);
__init[7].end = (((2216 as i32)) as u32);
__init[7].noaccess = (((1 as i32)) as u32);
__init[8].reg = (((2136 as i32)) as u32);
__init[8].start = (((2219 as i32)) as u32);
__init[8].end = (((2255 as i32)) as u32);
__init[8].noaccess = (((1 as i32)) as u32);
__init[9].reg = (((2137 as i32)) as u32);
__init[9].start = (((2256 as i32)) as u32);
__init[9].end = (((2624 as i32)) as u32);
__init[9].noaccess = (0 as u32);
__init[10].reg = (((2138 as i32)) as u32);
__init[10].start = (((2304 as i32)) as u32);
__init[10].end = (((2381 as i32)) as u32);
__init[10].noaccess = (((1 as i32)) as u32);
__init[11].reg = (((2139 as i32)) as u32);
__init[11].start = (((2445 as i32)) as u32);
__init[11].end = (((2623 as i32)) as u32);
__init[11].noaccess = (((1 as i32)) as u32);
__init[12].reg = (((2140 as i32)) as u32);
__init[12].start = (((2625 as i32)) as u32);
__init[12].end = (((3071 as i32)) as u32);
__init[12].noaccess = (((1 as i32)) as u32);
__init[13].reg = (((2141 as i32)) as u32);
__init[13].start = (((3568 as i32)) as u32);
__init[13].end = (((3569 as i32)) as u32);
__init[13].noaccess = (((1 as i32)) as u32);
__init[14].reg = (((2142 as i32)) as u32);
__init[14].start = (((3585 as i32)) as u32);
__init[14].end = (((3585 as i32)) as u32);
__init[14].noaccess = (((1 as i32)) as u32);
__init[15].reg = (((2143 as i32)) as u32);
__init[15].start = (((3591 as i32)) as u32);
__init[15].end = (((3599 as i32)) as u32);
__init[15].noaccess = (((1 as i32)) as u32);
__init[16].reg = (((2144 as i32)) as u32);
__init[16].start = (((15360 as i32)) as u32);
__init[16].end = (((15555 as i32)) as u32);
__init[16].noaccess = (((1 as i32)) as u32);
__init[17].reg = (((2145 as i32)) as u32);
__init[17].start = (((15556 as i32)) as u32);
__init[17].end = (((23747 as i32)) as u32);
__init[17].noaccess = (0 as u32);
__init[18].reg = (((2146 as i32)) as u32);
__init[18].start = (((34352 as i32)) as u32);
__init[18].end = (((34815 as i32)) as u32);
__init[18].noaccess = (((1 as i32)) as u32);
__init[19].reg = (((2147 as i32)) as u32);
__init[19].start = (((36352 as i32)) as u32);
__init[19].end = (((36352 as i32)) as u32);
__init[19].noaccess = (((1 as i32)) as u32);
__init[20].reg = (((2148 as i32)) as u32);
__init[20].start = (((36360 as i32)) as u32);
__init[20].end = (((36360 as i32)) as u32);
__init[20].noaccess = (((1 as i32)) as u32);
__init[21].reg = (((2149 as i32)) as u32);
__init[21].start = (((36432 as i32)) as u32);
__init[21].end = (((36463 as i32)) as u32);
__init[21].noaccess = (((1 as i32)) as u32);
__init[22].reg = (((2150 as i32)) as u32);
__init[22].start = (((36480 as i32)) as u32);
__init[22].end = (((37120 as i32)) as u32);
__init[22].noaccess = (((1 as i32)) as u32);
__init[23].reg = (((2151 as i32)) as u32);
__init[23].start = (((38436 as i32)) as u32);
__init[23].end = (((38911 as i32)) as u32);
__init[23].noaccess = (((1 as i32)) as u32);
__init[24].reg = (((2152 as i32)) as u32);
__init[24].start = (((40512 as i32)) as u32);
__init[24].end = (((40512 as i32)) as u32);
__init[24].noaccess = (((1 as i32)) as u32);
__init[25].reg = (((2153 as i32)) as u32);
__init[25].start = (((40548 as i32)) as u32);
__init[25].end = (((40561 as i32)) as u32);
__init[25].noaccess = (((1 as i32)) as u32);
__init[26].reg = (((2154 as i32)) as u32);
__init[26].start = (((40568 as i32)) as u32);
__init[26].end = (((40959 as i32)) as u32);
__init[26].noaccess = (((1 as i32)) as u32);
__init[27].reg = (((2155 as i32)) as u32);
__init[27].start = (((42544 as i32)) as u32);
__init[27].end = (((43007 as i32)) as u32);
__init[27].noaccess = (((1 as i32)) as u32);
__init[28].reg = (((2156 as i32)) as u32);
__init[28].start = (((44546 as i32)) as u32);
__init[28].end = (((44546 as i32)) as u32);
__init[28].noaccess = (((1 as i32)) as u32);
__init[29].reg = (((2157 as i32)) as u32);
__init[29].start = (((44624 as i32)) as u32);
__init[29].end = (((44639 as i32)) as u32);
__init[29].noaccess = (((1 as i32)) as u32);
__init[30].reg = (((2158 as i32)) as u32);
__init[30].start = (((44646 as i32)) as u32);
__init[30].end = (((44649 as i32)) as u32);
__init[30].noaccess = (((1 as i32)) as u32);
__init[31].reg = (((2159 as i32)) as u32);
__init[31].start = (((44655 as i32)) as u32);
__init[31].end = (((44658 as i32)) as u32);
__init[31].noaccess = (((1 as i32)) as u32);
__init[32].reg = (((2160 as i32)) as u32);
__init[32].start = (((46596 as i32)) as u32);
__init[32].end = (((46599 as i32)) as u32);
__init[32].noaccess = (((1 as i32)) as u32);
__init[33].reg = (((2161 as i32)) as u32);
__init[33].start = (((60416 as i32)) as u32);
__init[33].end = (((64511 as i32)) as u32);
__init[33].noaccess = (((1 as i32)) as u32);
__init[34].reg = (((2162 as i32)) as u32);
__init[34].start = (((64512 as i32)) as u32);
__init[34].end = (((72703 as i32)) as u32);
__init[34].noaccess = (0 as u32);
__init[35].reg = (((2163 as i32)) as u32);
__init[35].start = (((99328 as i32)) as u32);
__init[35].end = (((99402 as i32)) as u32);
__init[35].noaccess = (((1 as i32)) as u32);
__init[36].reg = (((2164 as i32)) as u32);
__init[36].start = (((99403 as i32)) as u32);
__init[36].end = (((99711 as i32)) as u32);
__init[36].noaccess = (0 as u32);
__init[37].reg = (((2165 as i32)) as u32);
__init[37].start = (((99404 as i32)) as u32);
__init[37].end = (((99411 as i32)) as u32);
__init[37].noaccess = (((1 as i32)) as u32);
__init[38].reg = (((2166 as i32)) as u32);
__init[38].start = (((99712 as i32)) as u32);
__init[38].end = (((107903 as i32)) as u32);
__init[38].noaccess = (((1 as i32)) as u32);
__init[39].reg = (((2167 as i32)) as u32);
__init[39].start = (((107904 as i32)) as u32);
__init[39].end = (((116095 as i32)) as u32);
__init[39].noaccess = (((1 as i32)) as u32);
__init[40].reg = (((2168 as i32)) as u32);
__init[40].start = (((116096 as i32)) as u32);
__init[40].end = (((124287 as i32)) as u32);
__init[40].noaccess = (((1 as i32)) as u32);
__init[41].reg = (((2169 as i32)) as u32);
__init[41].start = (((128000 as i32)) as u32);
__init[41].end = (((129091 as i32)) as u32);
__init[41].noaccess = (((1 as i32)) as u32);
__init[42].reg = (((2170 as i32)) as u32);
__init[42].start = (((129092 as i32)) as u32);
__init[42].end = (((129215 as i32)) as u32);
__init[42].noaccess = (0 as u32);
__init[43].reg = (((2171 as i32)) as u32);
__init[43].start = (((129120 as i32)) as u32);
__init[43].end = (((129120 as i32)) as u32);
__init[43].noaccess = (((1 as i32)) as u32);
__init[44].reg = (((2172 as i32)) as u32);
__init[44].start = (((129151 as i32)) as u32);
__init[44].end = (((129186 as i32)) as u32);
__init[44].noaccess = (((1 as i32)) as u32);
__init[45].reg = (((2175 as i32)) as u32);
__init[45].start = (((129216 as i32)) as u32);
__init[45].end = (((129216 as i32)) as u32);
__init[45].noaccess = (((1 as i32)) as u32);
__init[46].reg = (0 as u32);
__init } };
    pub static adreno_gpu_core_gen7_0_1: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((458753 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-0-1\0".as_ptr()) as *const u8);
__init.base.features = (14790 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((2097152 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((4194304 as i32)) as u32);
__init.gmu_fw_version = (((1073741824 as i32)) as u32);
__init.sqefw_name = ((b"a730_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70000.bin\0".as_ptr()) as *const u8);
__init.gmufw_bak_name = ((b"c500_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a730_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_0_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((53 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_0_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_0_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((4 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gen7_snapshot_block_list = (((&raw const (gen7_0_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.preempt_level = (((1 as i32)) as u32);
__init.ctxt_record_size = (((2928640 as i32)) as u64);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init } };
    pub static adreno_gpu_core_a662: adreno_a6xx_core = unsafe { { let mut __init: adreno_a6xx_core = core::mem::zeroed();
__init.base.gpurev = (((662 as i32)) as u32);
__init.base.core = (((!((0 as i32)))) as u32);
__init.base.major = (((!((0 as i32)))) as u32);
__init.base.minor = (((!((0 as i32)))) as u32);
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-a662\0".as_ptr()) as *const u8);
__init.base.features = (6598 as u64);
__init.base.gpudev = (((&raw const (adreno_a6xx_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_a6xx_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((1572864 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.prim_fifo_threshold = (((3145728 as i32)) as u32);
__init.gmu_major = (((2 as i32)) as u32);
__init.gmu_minor = (0 as u32);
__init.sqefw_name = ((b"a660_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"a662_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a662_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (a660_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.vbif = (((&raw const (a650_gbif_regs))) as *const kgsl_regmap_list);
__init.vbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((262143 as i32)) as u32);
__init.veto_fal10 = ((1 as i32)) != 0;
__init.protected_regs = (((&raw const (a660_protected_regs))) as *const adreno_protected_regs);
__init.disable_tseskip = ((1 as i32)) != 0;
__init.highest_bank_bit = (((15 as i32)) as u32);
__init.pdc_in_aop = ((1 as i32)) != 0;
__init.ctxt_record_size = (((2555904 as i32)) as u64);
__init } };
    pub static adreno_gpu_core_gen7_2_0: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((459264 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-2-0\0".as_ptr()) as *const u8);
__init.base.features = (4356550 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_hwsched_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((16777216 as i32)) as u32);
__init.base.gmem_size = (((3145728 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((8388608 as i32)) as u32);
__init.gmu_fw_version = (((1073807360 as i32)) as u32);
__init.sqefw_name = ((b"a740_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70200.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a740_zap.mbn\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_2_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((54 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_2_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_2_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen7_snapshot_block_list = (((&raw const (gen7_2_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.bcl_data = (((1 as i32)) as u32);
__init.preempt_level = (((1 as i32)) as u32);
__init.ctxt_record_size = (((4292608 as i32)) as u64);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init } };
    pub static gen7_2_0_hwcg_regs: [kgsl_regmap_list; 54] = unsafe { { let mut __init: [kgsl_regmap_list; 54] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((570565154 as i32)) as u32);
__init[2].offset = (((188 as i32)) as u32);
__init[2].val = (((3994575 as i32)) as u32);
__init[3].offset = (((184 as i32)) as u32);
__init[3].val = (((128 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((572662304 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((2236962 as i32)) as u32);
__init[8].offset = (((224 as i32)) as u32);
__init[8].val = (((2004318071 as i32)) as u32);
__init[9].offset = (((228 as i32)) as u32);
__init[9].val = (((2004318071 as i32)) as u32);
__init[10].offset = (((232 as i32)) as u32);
__init[10].val = (((2004318071 as i32)) as u32);
__init[11].offset = (((236 as i32)) as u32);
__init[11].val = (((489335 as i32)) as u32);
__init[12].offset = (((208 as i32)) as u32);
__init[12].val = (((286331153 as i32)) as u32);
__init[13].offset = (((212 as i32)) as u32);
__init[13].val = (((286331153 as i32)) as u32);
__init[14].offset = (((216 as i32)) as u32);
__init[14].val = (((286331153 as i32)) as u32);
__init[15].offset = (((220 as i32)) as u32);
__init[15].val = (((69905 as i32)) as u32);
__init[16].offset = (((267 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((268 as i32)) as u32);
__init[17].val = (((2236962 as i32)) as u32);
__init[18].offset = (((272 as i32)) as u32);
__init[18].val = (((1092 as i32)) as u32);
__init[19].offset = (((271 as i32)) as u32);
__init[19].val = (((546 as i32)) as u32);
__init[20].offset = (((240 as i32)) as u32);
__init[20].val = (((572662306 as i32)) as u32);
__init[21].offset = (((244 as i32)) as u32);
__init[21].val = (((16785954 as i32)) as u32);
__init[22].offset = (((248 as i32)) as u32);
__init[22].val = (((8736 as i32)) as u32);
__init[23].offset = (((256 as i32)) as u32);
__init[23].val = (((1140854528 as i32)) as u32);
__init[24].offset = (((260 as i32)) as u32);
__init[24].val = (((622993442 as i32)) as u32);
__init[25].offset = (((261 as i32)) as u32);
__init[25].val = (((5592405 as i32)) as u32);
__init[26].offset = (((262 as i32)) as u32);
__init[26].val = (((17 as i32)) as u32);
__init[27].offset = (((263 as i32)) as u32);
__init[27].val = (((4456516 as i32)) as u32);
__init[28].offset = (((264 as i32)) as u32);
__init[28].val = (((69345826 as i32)) as u32);
__init[29].offset = (((646 as i32)) as u32);
__init[29].val = (((546 as i32)) as u32);
__init[30].offset = (((645 as i32)) as u32);
__init[30].val = (((2236962 as i32)) as u32);
__init[31].offset = (((276 as i32)) as u32);
__init[31].val = (((35791395 as i32)) as u32);
__init[32].offset = (((273 as i32)) as u32);
__init[32].val = (((2236962 as i32)) as u32);
__init[33].offset = (((648 as i32)) as u32);
__init[33].val = (((2236962 as i32)) as u32);
__init[34].offset = (((647 as i32)) as u32);
__init[34].val = (((8738 as i32)) as u32);
__init[35].offset = (((266 as i32)) as u32);
__init[35].val = (0 as u32);
__init[36].offset = (((278 as i32)) as u32);
__init[36].val = (((68173828 as i32)) as u32);
__init[37].offset = (((275 as i32)) as u32);
__init[37].val = (0 as u32);
__init[38].offset = (((265 as i32)) as u32);
__init[38].val = (0 as u32);
__init[39].offset = (((277 as i32)) as u32);
__init[39].val = (((512 as i32)) as u32);
__init[40].offset = (((274 as i32)) as u32);
__init[40].val = (0 as u32);
__init[41].offset = (((283 as i32)) as u32);
__init[41].val = (((8738 as i32)) as u32);
__init[42].offset = (((284 as i32)) as u32);
__init[42].val = (0 as u32);
__init[43].offset = (((285 as i32)) as u32);
__init[43].val = (0 as u32);
__init[44].offset = (((644 as i32)) as u32);
__init[44].val = (((1431655762 as i32)) as u32);
__init[45].offset = (((303 as i32)) as u32);
__init[45].val = (0 as u32);
__init[46].offset = (((608 as i32)) as u32);
__init[46].val = (((546 as i32)) as u32);
__init[47].offset = (((174 as i32)) as u32);
__init[47].val = (2326309506 as u32);
__init[48].offset = (((1331 as i32)) as u32);
__init[48].val = (((386 as i32)) as u32);
__init[49].offset = (((68 as i32)) as u32);
__init[49].val = (0 as u32);
__init[50].offset = (((66 as i32)) as u32);
__init[50].val = (0 as u32);
__init[51].offset = (((280 as i32)) as u32);
__init[51].val = (((546 as i32)) as u32);
__init[52].offset = (((281 as i32)) as u32);
__init[52].val = (((273 as i32)) as u32);
__init[53].offset = (((282 as i32)) as u32);
__init[53].val = (((1365 as i32)) as u32);
__init } };
    pub static gen7_2_0_ao_hwcg_regs: [kgsl_regmap_list; 3] = unsafe { { let mut __init: [kgsl_regmap_list; 3] = core::mem::zeroed();
__init[0].offset = (((146185 as i32)) as u32);
__init[0].val = (((131586 as i32)) as u32);
__init[1].offset = (((146186 as i32)) as u32);
__init[1].val = (((65809 as i32)) as u32);
__init[2].offset = (((146187 as i32)) as u32);
__init[2].val = (((21845 as i32)) as u32);
__init } };
    pub static gen7_2_0_gbif_cx_regs: [kgsl_regmap_list; 5] = unsafe { { let mut __init: [kgsl_regmap_list; 5] = core::mem::zeroed();
__init[0].offset = (((15363 as i32)) as u32);
__init[0].val = (((464416 as i32)) as u32);
__init[1].offset = (((15364 as i32)) as u32);
__init[1].val = (((464416 as i32)) as u32);
__init[2].offset = (((15365 as i32)) as u32);
__init[2].val = (((464416 as i32)) as u32);
__init[3].offset = (((15366 as i32)) as u32);
__init[3].val = (((464416 as i32)) as u32);
__init[4].offset = (((128267 as i32)) as u32);
__init[4].val = (((51 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_gen7_2_1: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((459265 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-2-1\0".as_ptr()) as *const u8);
__init.base.features = (4356550 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_hwsched_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((16777216 as i32)) as u32);
__init.base.gmem_size = (((3145728 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((8388608 as i32)) as u32);
__init.gmu_fw_version = (((1073807360 as i32)) as u32);
__init.sqefw_name = ((b"a740_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70200.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a740_zap.mbn\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_2_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((54 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_2_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_2_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen7_snapshot_block_list = (((&raw const (gen7_2_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.bcl_data = (((1 as i32)) as u32);
__init.preempt_level = (((1 as i32)) as u32);
__init.ctxt_record_size = (((4292608 as i32)) as u64);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init } };
    pub static adreno_gpu_core_gen7_3_0: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((459520 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (0 as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-3-0\0".as_ptr()) as *const u8);
__init.base.features = (6598 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_no_cb_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((16777216 as i32)) as u32);
__init.base.gmem_size = (((524288 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.gmu_fw_version = (((1073741824 as i32)) as u32);
__init.sqefw_name = ((b"a710_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70000.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a710_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_3_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((49 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_0_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_3_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((4 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((15 as i32)) as u32);
__init.gen7_snapshot_block_list = (((&raw const (gen7_3_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.preempt_level = (((1 as i32)) as u32);
__init.ctxt_record_size = (((882688 as i32)) as u64);
__init } };
    pub static gen7_3_0_hwcg_regs: [kgsl_regmap_list; 49] = unsafe { { let mut __init: [kgsl_regmap_list; 49] = core::mem::zeroed();
__init[0].offset = (((176 as i32)) as u32);
__init[0].val = (((35791394 as i32)) as u32);
__init[1].offset = (((180 as i32)) as u32);
__init[1].val = (((33694242 as i32)) as u32);
__init[2].offset = (((188 as i32)) as u32);
__init[2].val = (((62415 as i32)) as u32);
__init[3].offset = (((184 as i32)) as u32);
__init[3].val = (((128 as i32)) as u32);
__init[4].offset = (((192 as i32)) as u32);
__init[4].val = (((572662304 as i32)) as u32);
__init[5].offset = (((196 as i32)) as u32);
__init[5].val = (((572662306 as i32)) as u32);
__init[6].offset = (((200 as i32)) as u32);
__init[6].val = (((572662306 as i32)) as u32);
__init[7].offset = (((204 as i32)) as u32);
__init[7].val = (((2236962 as i32)) as u32);
__init[8].offset = (((224 as i32)) as u32);
__init[8].val = (((2004318071 as i32)) as u32);
__init[9].offset = (((228 as i32)) as u32);
__init[9].val = (((2004318071 as i32)) as u32);
__init[10].offset = (((232 as i32)) as u32);
__init[10].val = (((2004318071 as i32)) as u32);
__init[11].offset = (((236 as i32)) as u32);
__init[11].val = (((489335 as i32)) as u32);
__init[12].offset = (((208 as i32)) as u32);
__init[12].val = (((286331153 as i32)) as u32);
__init[13].offset = (((212 as i32)) as u32);
__init[13].val = (((286331153 as i32)) as u32);
__init[14].offset = (((216 as i32)) as u32);
__init[14].val = (((286331153 as i32)) as u32);
__init[15].offset = (((220 as i32)) as u32);
__init[15].val = (((69905 as i32)) as u32);
__init[16].offset = (((267 as i32)) as u32);
__init[16].val = (((572662306 as i32)) as u32);
__init[17].offset = (((272 as i32)) as u32);
__init[17].val = (((4 as i32)) as u32);
__init[18].offset = (((271 as i32)) as u32);
__init[18].val = (((2 as i32)) as u32);
__init[19].offset = (((240 as i32)) as u32);
__init[19].val = (((572662306 as i32)) as u32);
__init[20].offset = (((244 as i32)) as u32);
__init[20].val = (((16785954 as i32)) as u32);
__init[21].offset = (((248 as i32)) as u32);
__init[21].val = (((8736 as i32)) as u32);
__init[22].offset = (((256 as i32)) as u32);
__init[22].val = (((1140854528 as i32)) as u32);
__init[23].offset = (((260 as i32)) as u32);
__init[23].val = (((622993442 as i32)) as u32);
__init[24].offset = (((261 as i32)) as u32);
__init[24].val = (((5592405 as i32)) as u32);
__init[25].offset = (((262 as i32)) as u32);
__init[25].val = (((17 as i32)) as u32);
__init[26].offset = (((263 as i32)) as u32);
__init[26].val = (((4456516 as i32)) as u32);
__init[27].offset = (((264 as i32)) as u32);
__init[27].val = (((69345826 as i32)) as u32);
__init[28].offset = (((646 as i32)) as u32);
__init[28].val = (((546 as i32)) as u32);
__init[29].offset = (((276 as i32)) as u32);
__init[29].val = (((35791395 as i32)) as u32);
__init[30].offset = (((273 as i32)) as u32);
__init[30].val = (((8738 as i32)) as u32);
__init[31].offset = (((266 as i32)) as u32);
__init[31].val = (0 as u32);
__init[32].offset = (((278 as i32)) as u32);
__init[32].val = (((68173828 as i32)) as u32);
__init[33].offset = (((275 as i32)) as u32);
__init[33].val = (0 as u32);
__init[34].offset = (((265 as i32)) as u32);
__init[34].val = (((16384 as i32)) as u32);
__init[35].offset = (((277 as i32)) as u32);
__init[35].val = (((512 as i32)) as u32);
__init[36].offset = (((274 as i32)) as u32);
__init[36].val = (((8738 as i32)) as u32);
__init[37].offset = (((283 as i32)) as u32);
__init[37].val = (((8738 as i32)) as u32);
__init[38].offset = (((284 as i32)) as u32);
__init[38].val = (0 as u32);
__init[39].offset = (((285 as i32)) as u32);
__init[39].val = (0 as u32);
__init[40].offset = (((279 as i32)) as u32);
__init[40].val = (((2 as i32)) as u32);
__init[41].offset = (((608 as i32)) as u32);
__init[41].val = (((547 as i32)) as u32);
__init[42].offset = (((174 as i32)) as u32);
__init[42].val = (2326309506 as u32);
__init[43].offset = (((1331 as i32)) as u32);
__init[43].val = (((386 as i32)) as u32);
__init[44].offset = (((68 as i32)) as u32);
__init[44].val = (0 as u32);
__init[45].offset = (((66 as i32)) as u32);
__init[45].val = (0 as u32);
__init[46].offset = (((280 as i32)) as u32);
__init[46].val = (((546 as i32)) as u32);
__init[47].offset = (((281 as i32)) as u32);
__init[47].val = (((273 as i32)) as u32);
__init[48].offset = (((282 as i32)) as u32);
__init[48].val = (((1365 as i32)) as u32);
__init } };
    pub static gen7_3_0_gbif_cx_regs: [kgsl_regmap_list; 4] = unsafe { { let mut __init: [kgsl_regmap_list; 4] = core::mem::zeroed();
__init[0].offset = (((15363 as i32)) as u32);
__init[0].val = (((464416 as i32)) as u32);
__init[1].offset = (((15364 as i32)) as u32);
__init[1].val = (((464416 as i32)) as u32);
__init[2].offset = (((15365 as i32)) as u32);
__init[2].val = (((464416 as i32)) as u32);
__init[3].offset = (((15366 as i32)) as u32);
__init[3].val = (((464416 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_gen7_4_0: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((459776 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-4-0\0".as_ptr()) as *const u8);
__init.base.features = (14790 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((2097152 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((4194304 as i32)) as u32);
__init.gmu_fw_version = (((1073741831 as i32)) as u32);
__init.sqefw_name = ((b"a730_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70000.bin\0".as_ptr()) as *const u8);
__init.gmufw_bak_name = ((b"c500_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a730_zap.mdt\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_0_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((53 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_0_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_0_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((4 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gen7_snapshot_block_list = (((&raw const (gen7_0_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.preempt_level = (((1 as i32)) as u32);
__init.ctxt_record_size = (((2928640 as i32)) as u64);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init } };
    pub static adreno_gpu_core_gen7_6_0: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((460288 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-6-0\0".as_ptr()) as *const u8);
__init.base.features = (4356550 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_hwsched_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((16777216 as i32)) as u32);
__init.base.gmem_size = (((3145728 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((4194304 as i32)) as u32);
__init.gmu_fw_version = (((1073807369 as i32)) as u32);
__init.sqefw_name = ((b"a740v3_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70200.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"a740v3_zap.mbn\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_2_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((54 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_2_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_2_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.bcl_data = (((1 as i32)) as u32);
__init.gen7_snapshot_block_list = (((&raw const (gen7_6_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.qos_value = (((&raw const (gen7_6_0_gbif_client_qos_values))) as *const u32);
__init.preempt_level = (((1 as i32)) as u32);
__init.ctxt_record_size = (((4292608 as i32)) as u64);
__init } };
    pub static gen7_6_0_gbif_client_qos_values: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((52626211 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_gen7_9_0: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((461056 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-9-0\0".as_ptr()) as *const u8);
__init.base.features = (5208518 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_9_0_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_9_0_hwsched_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((16777216 as i32)) as u32);
__init.base.gmem_size = (((3145728 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((8388608 as i32)) as u32);
__init.base.num_ddr_channels = (((4 as i32)) as u32);
__init.aqefw_name = ((b"gen70900_aqe.fw\0".as_ptr()) as *const u8);
__init.sqefw_name = ((b"gen70900_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70900.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen70900_zap.mbn\0".as_ptr()) as *const u8);
__init.ao_hwcg = (((&raw const (gen7_2_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_2_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_9_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen7_snapshot_block_list = (((&raw const (gen7_9_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.bcl_data = (((1 as i32)) as u32);
__init.acv_perfmode_vote = (((4 as u64)) as u32);
__init.acv_perfmode_ddr_freq = (((10687500 as u64)) as u32);
__init.ctxt_record_size = (((4308992 as i32)) as u64);
__init.preempt_level = (((1 as i32)) as u32);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init } };
    pub static gen7_9_0_protected_regs: [gen7_protected_regs; 49] = unsafe { { let mut __init: [gen7_protected_regs; 49] = core::mem::zeroed();
__init[0].reg = (((2128 as i32)) as u32);
__init[0].start = (0 as u32);
__init[0].end = (((1279 as i32)) as u32);
__init[0].noaccess = (0 as u32);
__init[1].reg = (((2129 as i32)) as u32);
__init[1].start = (((1291 as i32)) as u32);
__init[1].end = (((1379 as i32)) as u32);
__init[1].noaccess = (0 as u32);
__init[2].reg = (((2130 as i32)) as u32);
__init[2].start = (((1412 as i32)) as u32);
__init[2].end = (((1729 as i32)) as u32);
__init[2].noaccess = (0 as u32);
__init[3].reg = (((2131 as i32)) as u32);
__init[3].start = (((1798 as i32)) as u32);
__init[3].end = (((1798 as i32)) as u32);
__init[3].noaccess = (0 as u32);
__init[4].reg = (((2132 as i32)) as u32);
__init[4].start = (((1824 as i32)) as u32);
__init[4].end = (((1855 as i32)) as u32);
__init[4].noaccess = (0 as u32);
__init[5].reg = (((2133 as i32)) as u32);
__init[5].start = (((1888 as i32)) as u32);
__init[5].end = (((2047 as i32)) as u32);
__init[5].noaccess = (0 as u32);
__init[6].reg = (((2134 as i32)) as u32);
__init[6].start = (((2048 as i32)) as u32);
__init[6].end = (((2178 as i32)) as u32);
__init[6].noaccess = (((1 as i32)) as u32);
__init[7].reg = (((2135 as i32)) as u32);
__init[7].start = (((2208 as i32)) as u32);
__init[7].end = (((2216 as i32)) as u32);
__init[7].noaccess = (((1 as i32)) as u32);
__init[8].reg = (((2136 as i32)) as u32);
__init[8].start = (((2219 as i32)) as u32);
__init[8].end = (((2624 as i32)) as u32);
__init[8].noaccess = (0 as u32);
__init[9].reg = (((2137 as i32)) as u32);
__init[9].start = (((2304 as i32)) as u32);
__init[9].end = (((2381 as i32)) as u32);
__init[9].noaccess = (((1 as i32)) as u32);
__init[10].reg = (((2138 as i32)) as u32);
__init[10].start = (((2445 as i32)) as u32);
__init[10].end = (((2623 as i32)) as u32);
__init[10].noaccess = (((1 as i32)) as u32);
__init[11].reg = (((2139 as i32)) as u32);
__init[11].start = (((2625 as i32)) as u32);
__init[11].end = (((3071 as i32)) as u32);
__init[11].noaccess = (((1 as i32)) as u32);
__init[12].reg = (((2140 as i32)) as u32);
__init[12].start = (((3568 as i32)) as u32);
__init[12].end = (((3569 as i32)) as u32);
__init[12].noaccess = (((1 as i32)) as u32);
__init[13].reg = (((2141 as i32)) as u32);
__init[13].start = (((3585 as i32)) as u32);
__init[13].end = (((3585 as i32)) as u32);
__init[13].noaccess = (((1 as i32)) as u32);
__init[14].reg = (((2142 as i32)) as u32);
__init[14].start = (((3591 as i32)) as u32);
__init[14].end = (((3599 as i32)) as u32);
__init[14].noaccess = (((1 as i32)) as u32);
__init[15].reg = (((2143 as i32)) as u32);
__init[15].start = (((10304 as i32)) as u32);
__init[15].end = (((15555 as i32)) as u32);
__init[15].noaccess = (((1 as i32)) as u32);
__init[16].reg = (((2144 as i32)) as u32);
__init[16].start = (((15556 as i32)) as u32);
__init[16].end = (((23747 as i32)) as u32);
__init[16].noaccess = (0 as u32);
__init[17].reg = (((2145 as i32)) as u32);
__init[17].start = (((34352 as i32)) as u32);
__init[17].end = (((34815 as i32)) as u32);
__init[17].noaccess = (((1 as i32)) as u32);
__init[18].reg = (((2146 as i32)) as u32);
__init[18].start = (((36352 as i32)) as u32);
__init[18].end = (((36352 as i32)) as u32);
__init[18].noaccess = (((1 as i32)) as u32);
__init[19].reg = (((2147 as i32)) as u32);
__init[19].start = (((36360 as i32)) as u32);
__init[19].end = (((36360 as i32)) as u32);
__init[19].noaccess = (((1 as i32)) as u32);
__init[20].reg = (((2148 as i32)) as u32);
__init[20].start = (((36432 as i32)) as u32);
__init[20].end = (((36463 as i32)) as u32);
__init[20].noaccess = (((1 as i32)) as u32);
__init[21].reg = (((2149 as i32)) as u32);
__init[21].start = (((36473 as i32)) as u32);
__init[21].end = (((37120 as i32)) as u32);
__init[21].noaccess = (((1 as i32)) as u32);
__init[22].reg = (((2150 as i32)) as u32);
__init[22].start = (((38436 as i32)) as u32);
__init[22].end = (((38911 as i32)) as u32);
__init[22].noaccess = (((1 as i32)) as u32);
__init[23].reg = (((2151 as i32)) as u32);
__init[23].start = (((39691 as i32)) as u32);
__init[23].end = (((40447 as i32)) as u32);
__init[23].noaccess = (0 as u32);
__init[24].reg = (((2152 as i32)) as u32);
__init[24].start = (((40474 as i32)) as u32);
__init[24].end = (((40475 as i32)) as u32);
__init[24].noaccess = (((1 as i32)) as u32);
__init[25].reg = (((2153 as i32)) as u32);
__init[25].start = (((40512 as i32)) as u32);
__init[25].end = (((40512 as i32)) as u32);
__init[25].noaccess = (((1 as i32)) as u32);
__init[26].reg = (((2154 as i32)) as u32);
__init[26].start = (((40548 as i32)) as u32);
__init[26].end = (((40548 as i32)) as u32);
__init[26].noaccess = (((1 as i32)) as u32);
__init[27].reg = (((2155 as i32)) as u32);
__init[27].start = (((40560 as i32)) as u32);
__init[27].end = (((40561 as i32)) as u32);
__init[27].noaccess = (((1 as i32)) as u32);
__init[28].reg = (((2156 as i32)) as u32);
__init[28].start = (((40568 as i32)) as u32);
__init[28].end = (((40959 as i32)) as u32);
__init[28].noaccess = (((1 as i32)) as u32);
__init[29].reg = (((2157 as i32)) as u32);
__init[29].start = (((42544 as i32)) as u32);
__init[29].end = (((43007 as i32)) as u32);
__init[29].noaccess = (((1 as i32)) as u32);
__init[30].reg = (((2158 as i32)) as u32);
__init[30].start = (((44546 as i32)) as u32);
__init[30].end = (((44546 as i32)) as u32);
__init[30].noaccess = (((1 as i32)) as u32);
__init[31].reg = (((2159 as i32)) as u32);
__init[31].start = (((44624 as i32)) as u32);
__init[31].end = (((44639 as i32)) as u32);
__init[31].noaccess = (((1 as i32)) as u32);
__init[32].reg = (((2160 as i32)) as u32);
__init[32].start = (((44646 as i32)) as u32);
__init[32].end = (((44649 as i32)) as u32);
__init[32].noaccess = (((1 as i32)) as u32);
__init[33].reg = (((2161 as i32)) as u32);
__init[33].start = (((44655 as i32)) as u32);
__init[33].end = (((44658 as i32)) as u32);
__init[33].noaccess = (((1 as i32)) as u32);
__init[34].reg = (((2162 as i32)) as u32);
__init[34].start = (((46594 as i32)) as u32);
__init[34].end = (((46599 as i32)) as u32);
__init[34].noaccess = (((1 as i32)) as u32);
__init[35].reg = (((2163 as i32)) as u32);
__init[35].start = (((60416 as i32)) as u32);
__init[35].end = (((64511 as i32)) as u32);
__init[35].noaccess = (((1 as i32)) as u32);
__init[36].reg = (((2164 as i32)) as u32);
__init[36].start = (((64512 as i32)) as u32);
__init[36].end = (((72703 as i32)) as u32);
__init[36].noaccess = (0 as u32);
__init[37].reg = (((2165 as i32)) as u32);
__init[37].start = (((99328 as i32)) as u32);
__init[37].end = (((99711 as i32)) as u32);
__init[37].noaccess = (0 as u32);
__init[38].reg = (((2166 as i32)) as u32);
__init[38].start = (((99712 as i32)) as u32);
__init[38].end = (((107903 as i32)) as u32);
__init[38].noaccess = (((1 as i32)) as u32);
__init[39].reg = (((2167 as i32)) as u32);
__init[39].start = (((107904 as i32)) as u32);
__init[39].end = (((116095 as i32)) as u32);
__init[39].noaccess = (((1 as i32)) as u32);
__init[40].reg = (((2168 as i32)) as u32);
__init[40].start = (((116096 as i32)) as u32);
__init[40].end = (((124287 as i32)) as u32);
__init[40].noaccess = (((1 as i32)) as u32);
__init[41].reg = (((2169 as i32)) as u32);
__init[41].start = (((128000 as i32)) as u32);
__init[41].end = (((129091 as i32)) as u32);
__init[41].noaccess = (((1 as i32)) as u32);
__init[42].reg = (((2170 as i32)) as u32);
__init[42].start = (((129092 as i32)) as u32);
__init[42].end = (((129207 as i32)) as u32);
__init[42].noaccess = (0 as u32);
__init[43].reg = (((2171 as i32)) as u32);
__init[43].start = (((129151 as i32)) as u32);
__init[43].end = (((129186 as i32)) as u32);
__init[43].noaccess = (((1 as i32)) as u32);
__init[44].reg = (((2172 as i32)) as u32);
__init[44].start = (((129208 as i32)) as u32);
__init[44].end = (((137399 as i32)) as u32);
__init[44].noaccess = (((1 as i32)) as u32);
__init[45].reg = (((2173 as i32)) as u32);
__init[45].start = (((161792 as i32)) as u32);
__init[45].end = (((161919 as i32)) as u32);
__init[45].noaccess = (((1 as i32)) as u32);
__init[46].reg = (((2174 as i32)) as u32);
__init[46].start = (((161920 as i32)) as u32);
__init[46].end = (((162817 as i32)) as u32);
__init[46].noaccess = (0 as u32);
__init[47].reg = (((2175 as i32)) as u32);
__init[47].start = (((162818 as i32)) as u32);
__init[47].end = (((162818 as i32)) as u32);
__init[47].noaccess = (((1 as i32)) as u32);
__init[48].reg = (0 as u32);
__init } };
    pub static adreno_gpu_core_gen7_9_1: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((461057 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-9-1\0".as_ptr()) as *const u8);
__init.base.features = (5208518 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_9_0_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_9_0_hwsched_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((16777216 as i32)) as u32);
__init.base.gmem_size = (((3145728 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((8388608 as i32)) as u32);
__init.base.num_ddr_channels = (((4 as i32)) as u32);
__init.aqefw_name = ((b"gen70900_aqe.fw\0".as_ptr()) as *const u8);
__init.sqefw_name = ((b"gen70900_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70900.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen70900_zap.mbn\0".as_ptr()) as *const u8);
__init.ao_hwcg = (((&raw const (gen7_2_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_0_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((4 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_9_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen7_snapshot_block_list = (((&raw const (gen7_9_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.bcl_data = (((1 as i32)) as u32);
__init.acv_perfmode_vote = (((4 as u64)) as u32);
__init.acv_perfmode_ddr_freq = (((10687500 as u64)) as u32);
__init.ctxt_record_size = (((4308992 as i32)) as u64);
__init.preempt_level = (((1 as i32)) as u32);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init } };
    pub static adreno_gpu_core_gen7_14_0: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((462336 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-14-0\0".as_ptr()) as *const u8);
__init.base.features = (6598 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_no_cb_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (0 as u32);
__init.base.gmem_size = (((1048576 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((4194304 as i32)) as u32);
__init.sqefw_name = ((b"gen70e00_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gmu_gen70e00.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen70e00_zap.mbn\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_0_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((53 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_0_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_0_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((4 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((15 as i32)) as u32);
__init.gen7_snapshot_block_list = (((&raw const (gen7_14_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.preempt_level = (((1 as i32)) as u32);
__init.fast_bus_hint = ((0 as i32)) != 0;
__init } };
    pub static adreno_gpu_core_gen7_11_0: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((461568 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-11-0\0".as_ptr()) as *const u8);
__init.base.features = (4335814 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_hwsched_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((16777216 as i32)) as u32);
__init.base.gmem_size = (((1572864 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((4194304 as i32)) as u32);
__init.base.num_ddr_channels = (((4 as i32)) as u32);
__init.gmu_fw_version = (((1074069504 as i32)) as u32);
__init.sqefw_name = ((b"gen71100_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gen71100_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen71100_zap.mbn\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_2_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((54 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_2_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_2_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen7_snapshot_block_list = (((&raw const (gen7_11_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.preempt_level = (((1 as i32)) as u32);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init } };
    pub static adreno_gpu_core_gen7_17_0: adreno_gen7_core = unsafe { { let mut __init: adreno_gen7_core = core::mem::zeroed();
__init.base.gpurev = (((463104 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen7-17-0\0".as_ptr()) as *const u8);
__init.base.features = (6598 as u64);
__init.base.gpudev = (((&raw const (adreno_gen7_gmu_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen7_no_cb_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((16777216 as i32)) as u32);
__init.base.gmem_size = (((1048576 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((2097152 as i32)) as u32);
__init.sqefw_name = ((b"gen70e00_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gen71700_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen70e00_zap.mbn\0".as_ptr()) as *const u8);
__init.hwcg = (((&raw const (gen7_0_0_hwcg_regs))) as *const kgsl_regmap_list);
__init.hwcg_count = (((53 as u64)) as u32);
__init.ao_hwcg = (((&raw const (gen7_0_0_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen7_0_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((4 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen7_0_0_protected_regs))) as *const gen7_protected_regs);
__init.highest_bank_bit = (((15 as i32)) as u32);
__init.gen7_snapshot_block_list = (((&raw const (gen7_17_0_snapshot_block_list))) as *const gen7_snapshot_block_list);
__init.ctxt_record_size = (((1572864 as i32)) as u64);
__init.preempt_level = (((1 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_gen8_0_0: adreno_gen8_core = unsafe { { let mut __init: adreno_gen8_core = core::mem::zeroed();
__init.base.gpurev = (((524288 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen8-0-0\0".as_ptr()) as *const u8);
__init.base.features = (8223174 as u64);
__init.base.gpudev = (((&raw const (adreno_gen8_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen8_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((67108864 as i32)) as u32);
__init.base.gmem_size = (((12582912 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((8388608 as i32)) as u32);
__init.base.num_ddr_channels = (((4 as i32)) as u32);
__init.aqefw_name = ((b"gen80000_aqe.fw\0".as_ptr()) as *const u8);
__init.sqefw_name = ((b"gen80000_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gen80000_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen80000_zap.mbn\0".as_ptr()) as *const u8);
__init.ao_hwcg = (((&raw const (gen8_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen8_0_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((6 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen8_0_0_protected_regs))) as *const gen8_protected_regs);
__init.nonctxt_regs = (((&raw const (gen8_0_0_nonctxt_regs))) as *const gen8_nonctxt_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen8_snapshot_block_list = (((&raw const (gen8_0_0_snapshot_block_list))) as *const gen8_snapshot_block_list);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init.bcl_data = (((1 as i32)) as u32);
__init.acv_perfmode_ddr_freq = (((10687500 as u64)) as u32);
__init.noc_timeout_us = (((3410 as i32)) as u32);
__init.ctxt_record_size = (((13860864 as i32)) as u64);
__init.preempt_level = (((1 as i32)) as u32);
__init.cl_no_ft_timeout_ms = (((6500 as i32)) as u32);
__init.therm_profile = (((&raw const (therm_profile_8_0_0))) as *const hfi_therm_profile_ctrl);
__init } };
    pub static gen8_ao_hwcg_regs: [kgsl_regmap_list; 3] = unsafe { { let mut __init: [kgsl_regmap_list; 3] = core::mem::zeroed();
__init[0].offset = (((146185 as i32)) as u32);
__init[0].val = (((131072 as i32)) as u32);
__init[1].offset = (((146186 as i32)) as u32);
__init[1].val = (((65809 as i32)) as u32);
__init[2].offset = (((146187 as i32)) as u32);
__init[2].val = (((21845 as i32)) as u32);
__init } };
    pub static gen8_0_0_gbif_cx_regs: [kgsl_regmap_list; 6] = unsafe { { let mut __init: [kgsl_regmap_list; 6] = core::mem::zeroed();
__init[0].offset = (((15363 as i32)) as u32);
__init[0].val = (((466464 as i32)) as u32);
__init[1].offset = (((15364 as i32)) as u32);
__init[1].val = (((466464 as i32)) as u32);
__init[2].offset = (((15365 as i32)) as u32);
__init[2].val = (((466464 as i32)) as u32);
__init[3].offset = (((15366 as i32)) as u32);
__init[3].val = (((466464 as i32)) as u32);
__init[4].offset = (((15360 as i32)) as u32);
__init[4].val = (((537014272 as i32)) as u32);
__init[5].offset = (((128267 as i32)) as u32);
__init[5].val = (((51 as i32)) as u32);
__init } };
    pub static gen8_0_0_protected_regs: [gen8_protected_regs; 49] = unsafe { { let mut __init: [gen8_protected_regs; 49] = core::mem::zeroed();
__init[0].reg = (((2128 as i32)) as u32);
__init[0].start = (0 as u32);
__init[0].end = (((931 as i32)) as u32);
__init[0].noaccess = (0 as u32);
__init[1].reg = (((2129 as i32)) as u32);
__init[1].start = (((948 as i32)) as u32);
__init[1].end = (((1087 as i32)) as u32);
__init[1].noaccess = (0 as u32);
__init[2].reg = (((2130 as i32)) as u32);
__init[2].start = (((1088 as i32)) as u32);
__init[2].end = (((1119 as i32)) as u32);
__init[2].noaccess = (((1 as i32)) as u32);
__init[3].reg = (((2131 as i32)) as u32);
__init[3].start = (((1408 as i32)) as u32);
__init[3].end = (((1503 as i32)) as u32);
__init[3].noaccess = (0 as u32);
__init[4].reg = (((2132 as i32)) as u32);
__init[4].start = (((1504 as i32)) as u32);
__init[4].end = (((1791 as i32)) as u32);
__init[4].noaccess = (((1 as i32)) as u32);
__init[5].reg = (((2133 as i32)) as u32);
__init[5].start = (((1866 as i32)) as u32);
__init[5].end = (((1871 as i32)) as u32);
__init[5].noaccess = (0 as u32);
__init[6].reg = (((2134 as i32)) as u32);
__init[6].start = (((1881 as i32)) as u32);
__init[6].end = (((1919 as i32)) as u32);
__init[6].noaccess = (0 as u32);
__init[7].reg = (((2135 as i32)) as u32);
__init[7].start = (((1929 as i32)) as u32);
__init[7].end = (((1929 as i32)) as u32);
__init[7].noaccess = (0 as u32);
__init[8].reg = (((2136 as i32)) as u32);
__init[8].start = (((1932 as i32)) as u32);
__init[8].end = (((1951 as i32)) as u32);
__init[8].noaccess = (0 as u32);
__init[9].reg = (((2137 as i32)) as u32);
__init[9].start = (((2048 as i32)) as u32);
__init[9].end = (((2089 as i32)) as u32);
__init[9].noaccess = (((1 as i32)) as u32);
__init[10].reg = (((2138 as i32)) as u32);
__init[10].start = (((2103 as i32)) as u32);
__init[10].end = (((2278 as i32)) as u32);
__init[10].noaccess = (((1 as i32)) as u32);
__init[11].reg = (((2139 as i32)) as u32);
__init[11].start = (((2279 as i32)) as u32);
__init[11].end = (((2480 as i32)) as u32);
__init[11].noaccess = (0 as u32);
__init[12].reg = (((2140 as i32)) as u32);
__init[12].start = (((2284 as i32)) as u32);
__init[12].end = (((2479 as i32)) as u32);
__init[12].noaccess = (((1 as i32)) as u32);
__init[13].reg = (((2141 as i32)) as u32);
__init[13].start = (((2481 as i32)) as u32);
__init[13].end = (((3073 as i32)) as u32);
__init[13].noaccess = (((1 as i32)) as u32);
__init[14].reg = (((2142 as i32)) as u32);
__init[14].start = (((3296 as i32)) as u32);
__init[14].end = (((3297 as i32)) as u32);
__init[14].noaccess = (0 as u32);
__init[15].reg = (((2143 as i32)) as u32);
__init[15].start = (((3568 as i32)) as u32);
__init[15].end = (((3568 as i32)) as u32);
__init[15].noaccess = (0 as u32);
__init[16].reg = (((2144 as i32)) as u32);
__init[16].start = (((3569 as i32)) as u32);
__init[16].end = (((3569 as i32)) as u32);
__init[16].noaccess = (((1 as i32)) as u32);
__init[17].reg = (((2145 as i32)) as u32);
__init[17].start = (((3585 as i32)) as u32);
__init[17].end = (((3585 as i32)) as u32);
__init[17].noaccess = (((1 as i32)) as u32);
__init[18].reg = (((2146 as i32)) as u32);
__init[18].start = (((3587 as i32)) as u32);
__init[18].end = (((11778 as i32)) as u32);
__init[18].noaccess = (((1 as i32)) as u32);
__init[19].reg = (((2147 as i32)) as u32);
__init[19].start = (((15360 as i32)) as u32);
__init[19].end = (((15557 as i32)) as u32);
__init[19].noaccess = (((1 as i32)) as u32);
__init[20].reg = (((2148 as i32)) as u32);
__init[20].start = (((15558 as i32)) as u32);
__init[20].end = (((23749 as i32)) as u32);
__init[20].noaccess = (0 as u32);
__init[21].reg = (((2149 as i32)) as u32);
__init[21].start = (((34304 as i32)) as u32);
__init[21].end = (((34815 as i32)) as u32);
__init[21].noaccess = (((1 as i32)) as u32);
__init[22].reg = (((2150 as i32)) as u32);
__init[22].start = (((36352 as i32)) as u32);
__init[22].end = (((36607 as i32)) as u32);
__init[22].noaccess = (((1 as i32)) as u32);
__init[23].reg = (((2151 as i32)) as u32);
__init[23].start = (((36608 as i32)) as u32);
__init[23].end = (((36608 as i32)) as u32);
__init[23].noaccess = (0 as u32);
__init[24].reg = (((2152 as i32)) as u32);
__init[24].start = (((36609 as i32)) as u32);
__init[24].end = (((37055 as i32)) as u32);
__init[24].noaccess = (((1 as i32)) as u32);
__init[25].reg = (((2153 as i32)) as u32);
__init[25].start = (((38400 as i32)) as u32);
__init[25].end = (((38911 as i32)) as u32);
__init[25].noaccess = (((1 as i32)) as u32);
__init[26].reg = (((2154 as i32)) as u32);
__init[26].start = (((38938 as i32)) as u32);
__init[26].end = (((39679 as i32)) as u32);
__init[26].noaccess = (0 as u32);
__init[27].reg = (((2155 as i32)) as u32);
__init[27].start = (((40448 as i32)) as u32);
__init[27].end = (((40959 as i32)) as u32);
__init[27].noaccess = (((1 as i32)) as u32);
__init[28].reg = (((2156 as i32)) as u32);
__init[28].start = (((42496 as i32)) as u32);
__init[28].end = (((43007 as i32)) as u32);
__init[28].noaccess = (((1 as i32)) as u32);
__init[29].reg = (((2157 as i32)) as u32);
__init[29].start = (((44544 as i32)) as u32);
__init[29].end = (((44544 as i32)) as u32);
__init[29].noaccess = (((1 as i32)) as u32);
__init[30].reg = (((2158 as i32)) as u32);
__init[30].start = (((44546 as i32)) as u32);
__init[30].end = (((44550 as i32)) as u32);
__init[30].noaccess = (((1 as i32)) as u32);
__init[31].reg = (((2159 as i32)) as u32);
__init[31].start = (((44552 as i32)) as u32);
__init[31].end = (((44558 as i32)) as u32);
__init[31].noaccess = (((1 as i32)) as u32);
__init[32].reg = (((2160 as i32)) as u32);
__init[32].start = (((44560 as i32)) as u32);
__init[32].end = (((45439 as i32)) as u32);
__init[32].noaccess = (((1 as i32)) as u32);
__init[33].reg = (((2161 as i32)) as u32);
__init[33].start = (((46592 as i32)) as u32);
__init[33].end = (((54783 as i32)) as u32);
__init[33].noaccess = (((1 as i32)) as u32);
__init[34].reg = (((2162 as i32)) as u32);
__init[34].start = (((56320 as i32)) as u32);
__init[34].end = (((64511 as i32)) as u32);
__init[34].noaccess = (((1 as i32)) as u32);
__init[35].reg = (((2163 as i32)) as u32);
__init[35].start = (((64512 as i32)) as u32);
__init[35].end = (((72703 as i32)) as u32);
__init[35].noaccess = (0 as u32);
__init[36].reg = (((2164 as i32)) as u32);
__init[36].start = (((99328 as i32)) as u32);
__init[36].end = (((99391 as i32)) as u32);
__init[36].noaccess = (((1 as i32)) as u32);
__init[37].reg = (((2165 as i32)) as u32);
__init[37].start = (((99392 as i32)) as u32);
__init[37].end = (((99711 as i32)) as u32);
__init[37].noaccess = (0 as u32);
__init[38].reg = (((2166 as i32)) as u32);
__init[38].start = (((99712 as i32)) as u32);
__init[38].end = (((107903 as i32)) as u32);
__init[38].noaccess = (((1 as i32)) as u32);
__init[39].reg = (((2167 as i32)) as u32);
__init[39].start = (((111616 as i32)) as u32);
__init[39].end = (((119807 as i32)) as u32);
__init[39].noaccess = (((1 as i32)) as u32);
__init[40].reg = (((2168 as i32)) as u32);
__init[40].start = (((128000 as i32)) as u32);
__init[40].end = (((129143 as i32)) as u32);
__init[40].noaccess = (((1 as i32)) as u32);
__init[41].reg = (((2169 as i32)) as u32);
__init[41].start = (((129144 as i32)) as u32);
__init[41].end = (((131071 as i32)) as u32);
__init[41].noaccess = (0 as u32);
__init[42].reg = (((2170 as i32)) as u32);
__init[42].start = (((129328 as i32)) as u32);
__init[42].end = (((130137 as i32)) as u32);
__init[42].noaccess = (((1 as i32)) as u32);
__init[43].reg = (((2171 as i32)) as u32);
__init[43].start = (((131072 as i32)) as u32);
__init[43].end = (((139263 as i32)) as u32);
__init[43].noaccess = (((1 as i32)) as u32);
__init[44].reg = (((2172 as i32)) as u32);
__init[44].start = (((161792 as i32)) as u32);
__init[44].end = (((161919 as i32)) as u32);
__init[44].noaccess = (((1 as i32)) as u32);
__init[45].reg = (((2173 as i32)) as u32);
__init[45].start = (((161920 as i32)) as u32);
__init[45].end = (((162817 as i32)) as u32);
__init[45].noaccess = (0 as u32);
__init[46].reg = (((2174 as i32)) as u32);
__init[46].start = (((161922 as i32)) as u32);
__init[46].end = (((161923 as i32)) as u32);
__init[46].noaccess = (((1 as i32)) as u32);
__init[47].reg = (((2191 as i32)) as u32);
__init[47].start = (((162818 as i32)) as u32);
__init[47].end = (((162818 as i32)) as u32);
__init[47].noaccess = (((1 as i32)) as u32);
__init[48].reg = (0 as u32);
__init } };
    pub static gen8_0_0_nonctxt_regs: [gen8_nonctxt_regs; 42] = unsafe { { let mut __init: [gen8_nonctxt_regs; 42] = core::mem::zeroed();
__init[0].offset = (((2068 as i32)) as u32);
__init[0].val = (((257 as i32)) as u32);
__init[0].pipelines = (((1 as u64)) as u32);
__init[1].offset = (((34562 as i32)) as u32);
__init[1].val = (((2048 as i32)) as u32);
__init[1].pipelines = (((6 as u64)) as u32);
__init[2].offset = (((40458 as i32)) as u32);
__init[2].val = (((1 as i32)) as u32);
__init[2].pipelines = (((6 as u64)) as u32);
__init[3].offset = (((40461 as i32)) as u32);
__init[3].val = (((268500992 as i32)) as u32);
__init[3].pipelines = (((6 as u64)) as u32);
__init[4].offset = (((40548 as i32)) as u32);
__init[4].val = (((2 as i32)) as u32);
__init[4].pipelines = (((6 as u64)) as u32);
__init[5].offset = (((40528 as i32)) as u32);
__init[5].val = (((3 as i32)) as u32);
__init[5].pipelines = (((6 as u64)) as u32);
__init[6].offset = (((40736 as i32)) as u32);
__init[6].val = (((512 as i32)) as u32);
__init[6].pipelines = (((6 as u64)) as u32);
__init[7].offset = (((40482 as i32)) as u32);
__init[7].val = (((4194304 as i32)) as u32);
__init[7].pipelines = (((6 as u64)) as u32);
__init[8].offset = (((40483 as i32)) as u32);
__init[8].val = (((5242960 as i32)) as u32);
__init[8].pipelines = (((6 as u64)) as u32);
__init[9].offset = (((3602 as i32)) as u32);
__init[9].val = (((16924896 as i32)) as u32);
__init[9].pipelines = (((1 as u64)) as u32);
__init[10].offset = (((8 as i32)) as u32);
__init[10].val = (((571613714 as i32)) as u32);
__init[10].pipelines = (((1 as u64)) as u32);
__init[11].offset = (((36359 as i32)) as u32);
__init[11].val = (((104 as i32)) as u32);
__init[11].pipelines = (((2 as u64)) as u32);
__init[12].offset = (((36358 as i32)) as u32);
__init[12].val = (((8704 as i32)) as u32);
__init[12].pipelines = (((2 as u64)) as u32);
__init[13].offset = (((36361 as i32)) as u32);
__init[13].val = (((201326592 as i32)) as u32);
__init[13].pipelines = (((2 as u64)) as u32);
__init[14].offset = (((36609 as i32)) as u32);
__init[14].val = (((7 as i32)) as u32);
__init[14].pipelines = (((2 as u64)) as u32);
__init[15].offset = (((36610 as i32)) as u32);
__init[15].val = (((16384 as i32)) as u32);
__init[15].pipelines = (((2 as u64)) as u32);
__init[16].offset = (((1088 as i32)) as u32);
__init[16].val = (((1 as i32)) as u32);
__init[16].pipelines = (((1 as u64)) as u32);
__init[17].offset = (((1516 as i32)) as u32);
__init[17].val = (((1 as i32)) as u32);
__init[17].pipelines = (((1 as u64)) as u32);
__init[18].offset = (((16 as i32)) as u32);
__init[18].val = (((48 as i32)) as u32);
__init[18].pipelines = (((1 as u64)) as u32);
__init[19].offset = (((17 as i32)) as u32);
__init[19].val = (((48 as i32)) as u32);
__init[19].pipelines = (((1 as u64)) as u32);
__init[20].offset = (((157 as i32)) as u32);
__init[20].val = (((64 as i32)) as u32);
__init[20].pipelines = (((1 as u64)) as u32);
__init[21].offset = (((44559 as i32)) as u32);
__init[21].val = (((63 as i32)) as u32);
__init[21].pipelines = (((1 as u64)) as u32);
__init[22].offset = (((44552 as i32)) as u32);
__init[22].val = (((1140850688 as u64)) as u32);
__init[22].pipelines = (((1 as u64)) as u32);
__init[23].offset = (((44553 as i32)) as u32);
__init[23].val = (((12582912 as u64)) as u32);
__init[23].pipelines = (((1 as u64)) as u32);
__init[24].offset = (((44554 as i32)) as u32);
__init[24].val = (((3145728 as i32)) as u32);
__init[24].pipelines = (((1 as u64)) as u32);
__init[25].offset = (((44651 as i32)) as u32);
__init[25].val = (((128 as i32)) as u32);
__init[25].pipelines = (((1 as u64)) as u32);
__init[26].offset = (((46592 as i32)) as u32);
__init[26].val = (((269484032 as i32)) as u32);
__init[26].pipelines = (((1 as u64)) as u32);
__init[27].offset = (((46594 as i32)) as u32);
__init[27].val = (((1828 as i32)) as u32);
__init[27].pipelines = (((1 as u64)) as u32);
__init[28].offset = (((3585 as i32)) as u32);
__init[28].val = (((524288 as i32)) as u32);
__init[28].pipelines = (((1 as u64)) as u32);
__init[29].offset = (((3841 as i32)) as u32);
__init[29].val = (((4096 as i32)) as u32);
__init[29].pipelines = (((1 as u64)) as u32);
__init[30].offset = (((3842 as i32)) as u32);
__init[30].val = (((2048 as i32)) as u32);
__init[30].pipelines = (((1 as u64)) as u32);
__init[31].offset = (((3588 as i32)) as u32);
__init[31].val = (((524288 as i32)) as u32);
__init[31].pipelines = (((1 as u64)) as u32);
__init[32].offset = (((3606 as i32)) as u32);
__init[32].val = (((256 as u64)) as u32);
__init[32].pipelines = (((1 as u64)) as u32);
__init[33].offset = (((3600 as i32)) as u32);
__init[33].val = (((32 as i32)) as u32);
__init[33].pipelines = (((1 as u64)) as u32);
__init[34].offset = (((42496 as i32)) as u32);
__init[34].val = (((32768 as i32)) as u32);
__init[34].pipelines = (((6 as u64)) as u32);
__init[35].offset = (((42553 as i32)) as u32);
__init[35].val = (((5242960 as i32)) as u32);
__init[35].pipelines = (((6 as u64)) as u32);
__init[36].offset = (((42554 as i32)) as u32);
__init[36].val = (((6291552 as i32)) as u32);
__init[36].pipelines = (((6 as u64)) as u32);
__init[37].offset = (((42555 as i32)) as u32);
__init[37].val = (((2097184 as i32)) as u32);
__init[37].pipelines = (((6 as u64)) as u32);
__init[38].offset = (((42556 as i32)) as u32);
__init[38].val = (((1048608 as i32)) as u32);
__init[38].pipelines = (((6 as u64)) as u32);
__init[39].offset = (((38721 as i32)) as u32);
__init[39].val = (((1 as i32)) as u32);
__init[39].pipelines = (((6 as u64)) as u32);
__init[40].offset = (((3568 as i32)) as u32);
__init[40].val = (((2048 as u64)) as u32);
__init[40].pipelines = (((1 as u64)) as u32);
__init[41].offset = (0 as u32);
__init } };
    pub static therm_profile_8_0_0: hfi_therm_profile_ctrl = unsafe { { let mut __init: hfi_therm_profile_ctrl = core::mem::zeroed();
__init.feature_en = (((1 as i32)) as u16);
__init.feature_rev = (((1 as i32)) as u16);
__init.tsens_en = (((255 as i32)) as u32);
__init.tj_limit = (((900 as i32)) as u32);
__init.tskin_addr = (0 as u32);
__init.tskin_limit = (0 as u32);
__init.tsens_cfg_cnt = (((1 as i32)) as u32);
__init.tsens_cfg.limit_u = (((1130 as i32)) as u32);
__init.tsens_cfg.limit_l = (((10 as i32)) as u32);
__init.tsens_cfg.margin_u = (((30 as i32)) as u32);
__init.tsens_cfg.margin_l = (((20 as i32)) as u32);
__init.throttle_cfg.throttle_hyst = (((250 as i32)) as u32);
__init.throttle_cfg.num_throttle_cnt = (((3 as i32)) as u32);
__init.throttle_cfg.throttle_lvls[0] = (((50 as i32)) as u32);
__init.throttle_cfg.throttle_lvls[1] = (((37 as i32)) as u32);
__init.throttle_cfg.throttle_lvls[2] = (((20 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_gen8_0_1: adreno_gen8_core = unsafe { { let mut __init: adreno_gen8_core = core::mem::zeroed();
__init.base.gpurev = (((524289 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen8-0-1\0".as_ptr()) as *const u8);
__init.base.features = (8223174 as u64);
__init.base.gpudev = (((&raw const (adreno_gen8_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen8_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((67108864 as i32)) as u32);
__init.base.gmem_size = (((12582912 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((8388608 as i32)) as u32);
__init.base.num_ddr_channels = (((4 as i32)) as u32);
__init.aqefw_name = ((b"gen80000_aqe.fw\0".as_ptr()) as *const u8);
__init.sqefw_name = ((b"gen80000_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gen80000_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen80000_zap.mbn\0".as_ptr()) as *const u8);
__init.ao_hwcg = (((&raw const (gen8_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen8_0_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((6 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen8_0_0_protected_regs))) as *const gen8_protected_regs);
__init.nonctxt_regs = (((&raw const (gen8_0_0_nonctxt_regs))) as *const gen8_nonctxt_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen8_snapshot_block_list = (((&raw const (gen8_0_0_snapshot_block_list))) as *const gen8_snapshot_block_list);
__init.fast_bus_hint = ((1 as i32)) != 0;
__init.bcl_data = (((1 as i32)) as u32);
__init.acv_perfmode_ddr_freq = (((10687500 as u64)) as u32);
__init.noc_timeout_us = (((3410 as i32)) as u32);
__init.ctxt_record_size = (((13860864 as i32)) as u64);
__init.preempt_level = (((1 as i32)) as u32);
__init.cl_no_ft_timeout_ms = (((6500 as i32)) as u32);
__init.therm_profile = (((&raw const (therm_profile_8_0_0))) as *const hfi_therm_profile_ctrl);
__init } };
    pub static adreno_gpu_core_gen8_3_0: adreno_gen8_core = unsafe { { let mut __init: adreno_gen8_core = core::mem::zeroed();
__init.base.gpurev = (((525056 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen8-3-0\0".as_ptr()) as *const u8);
__init.base.features = (4196546 as u64);
__init.base.gpudev = (((&raw const (adreno_gen8_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen8_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((67108864 as i32)) as u32);
__init.base.gmem_size = (((589824 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((8388608 as i32)) as u32);
__init.base.num_ddr_channels = (((2 as i32)) as u32);
__init.sqefw_name = ((b"gen80300_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gen80300_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen80300_zap.mbn\0".as_ptr()) as *const u8);
__init.ao_hwcg = (((&raw const (gen8_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen8_3_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen8_0_0_protected_regs))) as *const gen8_protected_regs);
__init.nonctxt_regs = (((&raw const (gen8_3_0_nonctxt_regs))) as *const gen8_nonctxt_regs);
__init.highest_bank_bit = (((15 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen8_snapshot_block_list = (((&raw const (gen8_3_0_snapshot_block_list))) as *const gen8_snapshot_block_list);
__init.ctxt_record_size = (((4667392 as i32)) as u64);
__init } };
    pub static gen8_3_0_gbif_cx_regs: [kgsl_regmap_list; 5] = unsafe { { let mut __init: [kgsl_regmap_list; 5] = core::mem::zeroed();
__init[0].offset = (((15363 as i32)) as u32);
__init[0].val = (((466464 as i32)) as u32);
__init[1].offset = (((15364 as i32)) as u32);
__init[1].val = (((466464 as i32)) as u32);
__init[2].offset = (((15365 as i32)) as u32);
__init[2].val = (((466464 as i32)) as u32);
__init[3].offset = (((15366 as i32)) as u32);
__init[3].val = (((466464 as i32)) as u32);
__init[4].offset = (((15360 as i32)) as u32);
__init[4].val = (((537014272 as i32)) as u32);
__init } };
    pub static gen8_3_0_nonctxt_regs: [gen8_nonctxt_regs; 40] = unsafe { { let mut __init: [gen8_nonctxt_regs; 40] = core::mem::zeroed();
__init[0].offset = (((2068 as i32)) as u32);
__init[0].val = (((257 as i32)) as u32);
__init[0].pipelines = (((1 as u64)) as u32);
__init[1].offset = (((34562 as i32)) as u32);
__init[1].val = (((16254976 as i32)) as u32);
__init[1].pipelines = (((6 as u64)) as u32);
__init[2].offset = (((40458 as i32)) as u32);
__init[2].val = (((1 as i32)) as u32);
__init[2].pipelines = (((6 as u64)) as u32);
__init[3].offset = (((40461 as i32)) as u32);
__init[3].val = (((268500992 as i32)) as u32);
__init[3].pipelines = (((6 as u64)) as u32);
__init[4].offset = (((40548 as i32)) as u32);
__init[4].val = (((2 as i32)) as u32);
__init[4].pipelines = (((6 as u64)) as u32);
__init[5].offset = (((40528 as i32)) as u32);
__init[5].val = (((3 as i32)) as u32);
__init[5].pipelines = (((6 as u64)) as u32);
__init[6].offset = (((40736 as i32)) as u32);
__init[6].val = (((512 as i32)) as u32);
__init[6].pipelines = (((6 as u64)) as u32);
__init[7].offset = (((40482 as i32)) as u32);
__init[7].val = (((5242880 as i32)) as u32);
__init[7].pipelines = (((6 as u64)) as u32);
__init[8].offset = (((40483 as i32)) as u32);
__init[8].val = (((5242960 as i32)) as u32);
__init[8].pipelines = (((6 as u64)) as u32);
__init[9].offset = (((36359 as i32)) as u32);
__init[9].val = (((104 as i32)) as u32);
__init[9].pipelines = (((2 as u64)) as u32);
__init[10].offset = (((36358 as i32)) as u32);
__init[10].val = (((8704 as i32)) as u32);
__init[10].pipelines = (((2 as u64)) as u32);
__init[11].offset = (((36609 as i32)) as u32);
__init[11].val = (((7 as i32)) as u32);
__init[11].pipelines = (((2 as u64)) as u32);
__init[12].offset = (((36610 as i32)) as u32);
__init[12].val = (((16384 as i32)) as u32);
__init[12].pipelines = (((2 as u64)) as u32);
__init[13].offset = (((1088 as i32)) as u32);
__init[13].val = (((1 as i32)) as u32);
__init[13].pipelines = (((1 as u64)) as u32);
__init[14].offset = (((1516 as i32)) as u32);
__init[14].val = (((1 as i32)) as u32);
__init[14].pipelines = (((1 as u64)) as u32);
__init[15].offset = (((16 as i32)) as u32);
__init[15].val = (((48 as i32)) as u32);
__init[15].pipelines = (((1 as u64)) as u32);
__init[16].offset = (((17 as i32)) as u32);
__init[16].val = (((48 as i32)) as u32);
__init[16].pipelines = (((1 as u64)) as u32);
__init[17].offset = (((3602 as i32)) as u32);
__init[17].val = (((16924896 as i32)) as u32);
__init[17].pipelines = (((1 as u64)) as u32);
__init[18].offset = (((8 as i32)) as u32);
__init[18].val = (((571613714 as i32)) as u32);
__init[18].pipelines = (((1 as u64)) as u32);
__init[19].offset = (((157 as i32)) as u32);
__init[19].val = (((64 as i32)) as u32);
__init[19].pipelines = (((1 as u64)) as u32);
__init[20].offset = (((44553 as i32)) as u32);
__init[20].val = (((12582912 as u64)) as u32);
__init[20].pipelines = (((1 as u64)) as u32);
__init[21].offset = (((44554 as i32)) as u32);
__init[21].val = (((3145728 as i32)) as u32);
__init[21].pipelines = (((1 as u64)) as u32);
__init[22].offset = (((44559 as i32)) as u32);
__init[22].val = (((63 as i32)) as u32);
__init[22].pipelines = (((1 as u64)) as u32);
__init[23].offset = (((44651 as i32)) as u32);
__init[23].val = (((128 as i32)) as u32);
__init[23].pipelines = (((1 as u64)) as u32);
__init[24].offset = (((46592 as i32)) as u32);
__init[24].val = (((268435456 as i32)) as u32);
__init[24].pipelines = (((1 as u64)) as u32);
__init[25].offset = (((46594 as i32)) as u32);
__init[25].val = (((1828 as i32)) as u32);
__init[25].pipelines = (((1 as u64)) as u32);
__init[26].offset = (((3585 as i32)) as u32);
__init[26].val = (((131072 as i32)) as u32);
__init[26].pipelines = (((1 as u64)) as u32);
__init[27].offset = (((3841 as i32)) as u32);
__init[27].val = (((4096 as i32)) as u32);
__init[27].pipelines = (((1 as u64)) as u32);
__init[28].offset = (((3842 as i32)) as u32);
__init[28].val = (((2048 as i32)) as u32);
__init[28].pipelines = (((1 as u64)) as u32);
__init[29].offset = (((3606 as i32)) as u32);
__init[29].val = (((256 as u64)) as u32);
__init[29].pipelines = (((1 as u64)) as u32);
__init[30].offset = (((3588 as i32)) as u32);
__init[30].val = (((524288 as i32)) as u32);
__init[30].pipelines = (((1 as u64)) as u32);
__init[31].offset = (((3600 as i32)) as u32);
__init[31].val = (((32 as i32)) as u32);
__init[31].pipelines = (((1 as u64)) as u32);
__init[32].offset = (((42496 as i32)) as u32);
__init[32].val = (((32768 as i32)) as u32);
__init[32].pipelines = (((6 as u64)) as u32);
__init[33].offset = (((42553 as i32)) as u32);
__init[33].val = (((5242960 as i32)) as u32);
__init[33].pipelines = (((6 as u64)) as u32);
__init[34].offset = (((42554 as i32)) as u32);
__init[34].val = (((6291552 as i32)) as u32);
__init[34].pipelines = (((6 as u64)) as u32);
__init[35].offset = (((42555 as i32)) as u32);
__init[35].val = (((2097184 as i32)) as u32);
__init[35].pipelines = (((6 as u64)) as u32);
__init[36].offset = (((42556 as i32)) as u32);
__init[36].val = (((1048608 as i32)) as u32);
__init[36].pipelines = (((6 as u64)) as u32);
__init[37].offset = (((38721 as i32)) as u32);
__init[37].val = (((1 as i32)) as u32);
__init[37].pipelines = (((6 as u64)) as u32);
__init[38].offset = (((36361 as i32)) as u32);
__init[38].val = (((9437184 as i32)) as u32);
__init[38].pipelines = (((2 as u64)) as u32);
__init[39].offset = (0 as u32);
__init } };
    pub static adreno_gpu_core_gen8_4_0: adreno_gen8_core = unsafe { { let mut __init: adreno_gen8_core = core::mem::zeroed();
__init.base.gpurev = (((525312 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen8-4-0\0".as_ptr()) as *const u8);
__init.base.features = (5011906 as u64);
__init.base.gpudev = (((&raw const (adreno_gen8_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen8_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((67108864 as i32)) as u32);
__init.base.gmem_size = (((12582912 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((8388608 as i32)) as u32);
__init.base.num_ddr_channels = (((4 as i32)) as u32);
__init.aqefw_name = ((b"gen80000_aqe.fw\0".as_ptr()) as *const u8);
__init.sqefw_name = ((b"gen80000_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gen80000_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen80000_zap.mbn\0".as_ptr()) as *const u8);
__init.ao_hwcg = (((&raw const (gen8_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen8_0_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((6 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen8_0_0_protected_regs))) as *const gen8_protected_regs);
__init.nonctxt_regs = (((&raw const (gen8_4_0_nonctxt_regs))) as *const gen8_nonctxt_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen8_snapshot_block_list = (((&raw const (gen8_0_0_snapshot_block_list))) as *const gen8_snapshot_block_list);
__init.qos_value = (((&raw const (gen8_4_0_gbif_client_qos_values))) as *const u32);
__init.acv_perfmode_ddr_freq = (((10687500 as u64)) as u32);
__init.bcl_data = (((1 as i32)) as u32);
__init.ctxt_record_size = (((13860864 as i32)) as u64);
__init.noc_timeout_us = (((3410 as i32)) as u32);
__init.cl_no_ft_timeout_ms = (((6500 as i32)) as u32);
__init } };
    pub static gen8_4_0_nonctxt_regs: [gen8_nonctxt_regs; 41] = unsafe { { let mut __init: [gen8_nonctxt_regs; 41] = core::mem::zeroed();
__init[0].offset = (((2068 as i32)) as u32);
__init[0].val = (((257 as i32)) as u32);
__init[0].pipelines = (((1 as u64)) as u32);
__init[1].offset = (((34562 as i32)) as u32);
__init[1].val = (((2048 as i32)) as u32);
__init[1].pipelines = (((6 as u64)) as u32);
__init[2].offset = (((40458 as i32)) as u32);
__init[2].val = (((1 as i32)) as u32);
__init[2].pipelines = (((6 as u64)) as u32);
__init[3].offset = (((40461 as i32)) as u32);
__init[3].val = (((268500992 as i32)) as u32);
__init[3].pipelines = (((6 as u64)) as u32);
__init[4].offset = (((40548 as i32)) as u32);
__init[4].val = (((2 as i32)) as u32);
__init[4].pipelines = (((6 as u64)) as u32);
__init[5].offset = (((40528 as i32)) as u32);
__init[5].val = (((3 as i32)) as u32);
__init[5].pipelines = (((6 as u64)) as u32);
__init[6].offset = (((40736 as i32)) as u32);
__init[6].val = (((512 as i32)) as u32);
__init[6].pipelines = (((6 as u64)) as u32);
__init[7].offset = (((40482 as i32)) as u32);
__init[7].val = (((4194304 as i32)) as u32);
__init[7].pipelines = (((6 as u64)) as u32);
__init[8].offset = (((40483 as i32)) as u32);
__init[8].val = (((5242960 as i32)) as u32);
__init[8].pipelines = (((6 as u64)) as u32);
__init[9].offset = (((3602 as i32)) as u32);
__init[9].val = (((16924896 as i32)) as u32);
__init[9].pipelines = (((1 as u64)) as u32);
__init[10].offset = (((36359 as i32)) as u32);
__init[10].val = (((104 as i32)) as u32);
__init[10].pipelines = (((2 as u64)) as u32);
__init[11].offset = (((36358 as i32)) as u32);
__init[11].val = (((8704 as i32)) as u32);
__init[11].pipelines = (((2 as u64)) as u32);
__init[12].offset = (((36361 as i32)) as u32);
__init[12].val = (((201326592 as i32)) as u32);
__init[12].pipelines = (((2 as u64)) as u32);
__init[13].offset = (((36609 as i32)) as u32);
__init[13].val = (((7 as i32)) as u32);
__init[13].pipelines = (((2 as u64)) as u32);
__init[14].offset = (((36610 as i32)) as u32);
__init[14].val = (((16384 as i32)) as u32);
__init[14].pipelines = (((2 as u64)) as u32);
__init[15].offset = (((1088 as i32)) as u32);
__init[15].val = (((1 as i32)) as u32);
__init[15].pipelines = (((1 as u64)) as u32);
__init[16].offset = (((1516 as i32)) as u32);
__init[16].val = (((1 as i32)) as u32);
__init[16].pipelines = (((1 as u64)) as u32);
__init[17].offset = (((16 as i32)) as u32);
__init[17].val = (((48 as i32)) as u32);
__init[17].pipelines = (((1 as u64)) as u32);
__init[18].offset = (((17 as i32)) as u32);
__init[18].val = (((48 as i32)) as u32);
__init[18].pipelines = (((1 as u64)) as u32);
__init[19].offset = (((157 as i32)) as u32);
__init[19].val = (((64 as i32)) as u32);
__init[19].pipelines = (((1 as u64)) as u32);
__init[20].offset = (((44559 as i32)) as u32);
__init[20].val = (((63 as i32)) as u32);
__init[20].pipelines = (((1 as u64)) as u32);
__init[21].offset = (((44552 as i32)) as u32);
__init[21].val = (((1140850688 as u64)) as u32);
__init[21].pipelines = (((1 as u64)) as u32);
__init[22].offset = (((44553 as i32)) as u32);
__init[22].val = (((12582912 as u64)) as u32);
__init[22].pipelines = (((1 as u64)) as u32);
__init[23].offset = (((44554 as i32)) as u32);
__init[23].val = (((3145728 as i32)) as u32);
__init[23].pipelines = (((1 as u64)) as u32);
__init[24].offset = (((44651 as i32)) as u32);
__init[24].val = (((128 as i32)) as u32);
__init[24].pipelines = (((1 as u64)) as u32);
__init[25].offset = (((46592 as i32)) as u32);
__init[25].val = (((268435456 as i32)) as u32);
__init[25].pipelines = (((1 as u64)) as u32);
__init[26].offset = (((46594 as i32)) as u32);
__init[26].val = (((1828 as i32)) as u32);
__init[26].pipelines = (((1 as u64)) as u32);
__init[27].offset = (((3585 as i32)) as u32);
__init[27].val = (((655360 as i32)) as u32);
__init[27].pipelines = (((1 as u64)) as u32);
__init[28].offset = (((3841 as i32)) as u32);
__init[28].val = (((4096 as i32)) as u32);
__init[28].pipelines = (((1 as u64)) as u32);
__init[29].offset = (((3842 as i32)) as u32);
__init[29].val = (((2048 as i32)) as u32);
__init[29].pipelines = (((1 as u64)) as u32);
__init[30].offset = (((3588 as i32)) as u32);
__init[30].val = (((524288 as i32)) as u32);
__init[30].pipelines = (((1 as u64)) as u32);
__init[31].offset = (((3606 as i32)) as u32);
__init[31].val = (((256 as u64)) as u32);
__init[31].pipelines = (((1 as u64)) as u32);
__init[32].offset = (((3600 as i32)) as u32);
__init[32].val = (((32 as i32)) as u32);
__init[32].pipelines = (((1 as u64)) as u32);
__init[33].offset = (((42496 as i32)) as u32);
__init[33].val = (((32768 as i32)) as u32);
__init[33].pipelines = (((6 as u64)) as u32);
__init[34].offset = (((42553 as i32)) as u32);
__init[34].val = (((5242960 as i32)) as u32);
__init[34].pipelines = (((6 as u64)) as u32);
__init[35].offset = (((42554 as i32)) as u32);
__init[35].val = (((6291552 as i32)) as u32);
__init[35].pipelines = (((6 as u64)) as u32);
__init[36].offset = (((42555 as i32)) as u32);
__init[36].val = (((2097184 as i32)) as u32);
__init[36].pipelines = (((6 as u64)) as u32);
__init[37].offset = (((42556 as i32)) as u32);
__init[37].val = (((1048608 as i32)) as u32);
__init[37].pipelines = (((6 as u64)) as u32);
__init[38].offset = (((38721 as i32)) as u32);
__init[38].val = (((1 as i32)) as u32);
__init[38].pipelines = (((6 as u64)) as u32);
__init[39].offset = (((3568 as i32)) as u32);
__init[39].val = (((2048 as u64)) as u32);
__init[39].pipelines = (((1 as u64)) as u32);
__init[40].offset = (0 as u32);
__init } };
    pub static gen8_4_0_gbif_client_qos_values: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((857944867 as i32)) as u32);
__init } };
    pub static adreno_gpu_core_gen8_6_0: adreno_gen8_core = unsafe { { let mut __init: adreno_gen8_core = core::mem::zeroed();
__init.base.gpurev = (((525824 as i32)) as u32);
__init.base.core = (!((0 as u32)));
__init.base.major = (!((0 as u32)));
__init.base.minor = (!((0 as u32)));
__init.base.patchid = (((!((0 as i32)))) as u32);
__init.base.compatible = ((b"qcom,adreno-gpu-gen8-6-0\0".as_ptr()) as *const u8);
__init.base.features = (5011910 as u64);
__init.base.gpudev = (((&raw const (adreno_gen8_hwsched_gpudev).base)) as *const adreno_gpudev);
__init.base.perfcounters = (((&raw const (adreno_gen8_perfcounters))) as *const adreno_perfcounters);
__init.base.uche_gmem_alignment = (((67108864 as i32)) as u32);
__init.base.gmem_size = (((2490368 as i32)) as u64);
__init.base.bus_width = (((32 as i32)) as u32);
__init.base.snapshot_size = (((8388608 as i32)) as u32);
__init.base.num_ddr_channels = (((4 as i32)) as u32);
__init.aqefw_name = ((b"gen80000_aqe.fw\0".as_ptr()) as *const u8);
__init.sqefw_name = ((b"gen80000_sqe.fw\0".as_ptr()) as *const u8);
__init.gmufw_name = ((b"gen80600_gmu.bin\0".as_ptr()) as *const u8);
__init.zap_name = ((b"gen80000_zap.mbn\0".as_ptr()) as *const u8);
__init.ao_hwcg = (((&raw const (gen8_ao_hwcg_regs))) as *const kgsl_regmap_list);
__init.ao_hwcg_count = (((3 as u64)) as u32);
__init.gbif = (((&raw const (gen8_3_0_gbif_cx_regs))) as *const kgsl_regmap_list);
__init.gbif_count = (((5 as u64)) as u32);
__init.hang_detect_cycles = (((13631487 as i32)) as u32);
__init.protected_regs = (((&raw const (gen8_0_0_protected_regs))) as *const gen8_protected_regs);
__init.nonctxt_regs = (((&raw const (gen8_6_0_nonctxt_regs))) as *const gen8_nonctxt_regs);
__init.highest_bank_bit = (((16 as i32)) as u32);
__init.gmu_hub_clk_freq = (((200000000 as i32)) as u64);
__init.gen8_snapshot_block_list = (((&raw const (gen8_6_0_snapshot_block_list))) as *const gen8_snapshot_block_list);
__init.noc_timeout_us = (((6800 as i32)) as u32);
__init.ctxt_record_size = (((3452928 as i32)) as u64);
__init.preempt_level = (((1 as i32)) as u32);
__init.acv_perfmode_ddr_freq = (((10687500 as u64)) as u32);
__init.bcl_data = (((1 as i32)) as u32);
__init } };
    pub static gen8_6_0_nonctxt_regs: [gen8_nonctxt_regs; 41] = unsafe { { let mut __init: [gen8_nonctxt_regs; 41] = core::mem::zeroed();
__init[0].offset = (((2068 as i32)) as u32);
__init[0].val = (((257 as i32)) as u32);
__init[0].pipelines = (((1 as u64)) as u32);
__init[1].offset = (((34562 as i32)) as u32);
__init[1].val = (((2048 as i32)) as u32);
__init[1].pipelines = (((6 as u64)) as u32);
__init[2].offset = (((40458 as i32)) as u32);
__init[2].val = (((1 as i32)) as u32);
__init[2].pipelines = (((6 as u64)) as u32);
__init[3].offset = (((40461 as i32)) as u32);
__init[3].val = (((268500992 as i32)) as u32);
__init[3].pipelines = (((6 as u64)) as u32);
__init[4].offset = (((40548 as i32)) as u32);
__init[4].val = (((2 as i32)) as u32);
__init[4].pipelines = (((6 as u64)) as u32);
__init[5].offset = (((40528 as i32)) as u32);
__init[5].val = (((3 as i32)) as u32);
__init[5].pipelines = (((6 as u64)) as u32);
__init[6].offset = (((40736 as i32)) as u32);
__init[6].val = (((512 as i32)) as u32);
__init[6].pipelines = (((6 as u64)) as u32);
__init[7].offset = (((40482 as i32)) as u32);
__init[7].val = (((5242880 as i32)) as u32);
__init[7].pipelines = (((6 as u64)) as u32);
__init[8].offset = (((40483 as i32)) as u32);
__init[8].val = (((5242960 as i32)) as u32);
__init[8].pipelines = (((6 as u64)) as u32);
__init[9].offset = (((3602 as i32)) as u32);
__init[9].val = (((16924896 as i32)) as u32);
__init[9].pipelines = (((1 as u64)) as u32);
__init[10].offset = (((8 as i32)) as u32);
__init[10].val = (((571613714 as i32)) as u32);
__init[10].pipelines = (((1 as u64)) as u32);
__init[11].offset = (((36359 as i32)) as u32);
__init[11].val = (((104 as i32)) as u32);
__init[11].pipelines = (((2 as u64)) as u32);
__init[12].offset = (((36358 as i32)) as u32);
__init[12].val = (((8704 as i32)) as u32);
__init[12].pipelines = (((2 as u64)) as u32);
__init[13].offset = (((36361 as i32)) as u32);
__init[13].val = (((39845888 as i32)) as u32);
__init[13].pipelines = (((2 as u64)) as u32);
__init[14].offset = (((36609 as i32)) as u32);
__init[14].val = (((7 as i32)) as u32);
__init[14].pipelines = (((2 as u64)) as u32);
__init[15].offset = (((36610 as i32)) as u32);
__init[15].val = (((16384 as i32)) as u32);
__init[15].pipelines = (((2 as u64)) as u32);
__init[16].offset = (((1088 as i32)) as u32);
__init[16].val = (((1 as i32)) as u32);
__init[16].pipelines = (((1 as u64)) as u32);
__init[17].offset = (((1516 as i32)) as u32);
__init[17].val = (((1 as i32)) as u32);
__init[17].pipelines = (((1 as u64)) as u32);
__init[18].offset = (((16 as i32)) as u32);
__init[18].val = (((48 as i32)) as u32);
__init[18].pipelines = (((1 as u64)) as u32);
__init[19].offset = (((17 as i32)) as u32);
__init[19].val = (((48 as i32)) as u32);
__init[19].pipelines = (((1 as u64)) as u32);
__init[20].offset = (((157 as i32)) as u32);
__init[20].val = (((64 as i32)) as u32);
__init[20].pipelines = (((1 as u64)) as u32);
__init[21].offset = (((44559 as i32)) as u32);
__init[21].val = (((63 as i32)) as u32);
__init[21].pipelines = (((1 as u64)) as u32);
__init[22].offset = (((44552 as i32)) as u32);
__init[22].val = (((1140850688 as u64)) as u32);
__init[22].pipelines = (((1 as u64)) as u32);
__init[23].offset = (((44553 as i32)) as u32);
__init[23].val = (((12582912 as u64)) as u32);
__init[23].pipelines = (((1 as u64)) as u32);
__init[24].offset = (((44554 as i32)) as u32);
__init[24].val = (((3145728 as i32)) as u32);
__init[24].pipelines = (((1 as u64)) as u32);
__init[25].offset = (((44651 as i32)) as u32);
__init[25].val = (((128 as i32)) as u32);
__init[25].pipelines = (((1 as u64)) as u32);
__init[26].offset = (((46592 as i32)) as u32);
__init[26].val = (((268435456 as i32)) as u32);
__init[26].pipelines = (((1 as u64)) as u32);
__init[27].offset = (((46594 as i32)) as u32);
__init[27].val = (((1828 as i32)) as u32);
__init[27].pipelines = (((1 as u64)) as u32);
__init[28].offset = (((3585 as i32)) as u32);
__init[28].val = (((524288 as i32)) as u32);
__init[28].pipelines = (((1 as u64)) as u32);
__init[29].offset = (((3841 as i32)) as u32);
__init[29].val = (((4096 as i32)) as u32);
__init[29].pipelines = (((1 as u64)) as u32);
__init[30].offset = (((3842 as i32)) as u32);
__init[30].val = (((2048 as i32)) as u32);
__init[30].pipelines = (((1 as u64)) as u32);
__init[31].offset = (((3606 as i32)) as u32);
__init[31].val = (((256 as u64)) as u32);
__init[31].pipelines = (((1 as u64)) as u32);
__init[32].offset = (((3600 as i32)) as u32);
__init[32].val = (((32 as i32)) as u32);
__init[32].pipelines = (((1 as u64)) as u32);
__init[33].offset = (((42496 as i32)) as u32);
__init[33].val = (((32768 as i32)) as u32);
__init[33].pipelines = (((6 as u64)) as u32);
__init[34].offset = (((42553 as i32)) as u32);
__init[34].val = (((5242960 as i32)) as u32);
__init[34].pipelines = (((6 as u64)) as u32);
__init[35].offset = (((42554 as i32)) as u32);
__init[35].val = (((6291552 as i32)) as u32);
__init[35].pipelines = (((6 as u64)) as u32);
__init[36].offset = (((42555 as i32)) as u32);
__init[36].val = (((2097184 as i32)) as u32);
__init[36].pipelines = (((6 as u64)) as u32);
__init[37].offset = (((42556 as i32)) as u32);
__init[37].val = (((32 as i32)) as u32);
__init[37].pipelines = (((6 as u64)) as u32);
__init[38].offset = (((38721 as i32)) as u32);
__init[38].val = (((1 as i32)) as u32);
__init[38].pipelines = (((6 as u64)) as u32);
__init[39].offset = (((3568 as i32)) as u32);
__init[39].val = (((2048 as u64)) as u32);
__init[39].pipelines = (((1 as u64)) as u32);
__init[40].offset = (0 as u32);
__init } };
    pub static mut adreno_quirks: [__anon_rec_aeeacf3ca928; 9] = unsafe { { let mut __init: [__anon_rec_aeeacf3ca928; 9] = core::mem::zeroed();
__init[0].quirk = (((1 as u64)) as u32);
__init[0].prop = ((b"qcom,gpu-quirk-two-pass-use-wfi\0".as_ptr()) as *const u8);
__init[1].quirk = (((2 as u64)) as u32);
__init[1].prop = ((b"qcom,gpu-quirk-critical-packets\0".as_ptr()) as *const u8);
__init[2].quirk = (((4 as u64)) as u32);
__init[2].prop = ((b"qcom,gpu-quirk-fault-detect-mask\0".as_ptr()) as *const u8);
__init[3].quirk = (((8 as u64)) as u32);
__init[3].prop = ((b"qcom,gpu-quirk-dp2clockgating-disable\0".as_ptr()) as *const u8);
__init[4].quirk = (((16 as u64)) as u32);
__init[4].prop = ((b"qcom,gpu-quirk-lmloadkill-disable\0".as_ptr()) as *const u8);
__init[5].quirk = (((32 as u64)) as u32);
__init[5].prop = ((b"qcom,gpu-quirk-hfi-use-reg\0".as_ptr()) as *const u8);
__init[6].quirk = (((64 as u64)) as u32);
__init[6].prop = ((b"qcom,gpu-quirk-secvid-set-once\0".as_ptr()) as *const u8);
__init[7].quirk = (((256 as u64)) as u32);
__init[7].prop = ((b"qcom,gpu-quirk-limit-uche-gbif-rw\0".as_ptr()) as *const u8);
__init[8].quirk = (((512 as u64)) as u32);
__init[8].prop = ((b"qcom,gpu-quirk-cx-gdsc\0".as_ptr()) as *const u8);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static adreno_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 107u8;
__init[0].compatible[6] = 103u8;
__init[0].compatible[7] = 115u8;
__init[0].compatible[8] = 108u8;
__init[0].compatible[9] = 45u8;
__init[0].compatible[10] = 51u8;
__init[0].compatible[11] = 100u8;
__init[0].compatible[12] = 48u8;
__init[0].data = (((((&raw mut (device_3d0))) as *mut adreno_device)) as *const core::ffi::c_void);
__init } };
    pub static adreno_regmap_ops: kgsl_regmap_ops = unsafe { { let mut __init: kgsl_regmap_ops = core::mem::zeroed();
__init.preaccess = Some(adreno_regmap_op_preaccess);
__init } };
    pub static adreno_functable: kgsl_functable = unsafe { { let mut __init: kgsl_functable = core::mem::zeroed();
__init.suspend_context = Some(adreno_suspend_context);
__init.first_open = Some(adreno_first_open);
__init.start = Some(adreno_start);
__init.stop = Some(adreno_stop);
__init.last_close = Some(adreno_last_close);
__init.getproperty = Some(adreno_getproperty);
__init.getproperty_compat = Some(adreno_getproperty_compat);
__init.waittimestamp = Some(adreno_waittimestamp);
__init.readtimestamp = Some(adreno_readtimestamp);
__init.queue_cmds = Some(adreno_queue_cmds);
__init.ioctl = Some(adreno_ioctl);
__init.compat_ioctl = Some(adreno_compat_ioctl);
__init.power_stats = Some(adreno_power_stats);
__init.snapshot = Some(adreno_snapshot);
__init.drain_and_idle = Some(adreno_drain_and_idle);
__init.device_private_create = Some(adreno_device_private_create);
__init.device_private_destroy = Some(adreno_device_private_destroy);
__init.drawctxt_create = Some(adreno_drawctxt_create);
__init.drawctxt_detach = Some(adreno_drawctxt_detach);
__init.drawctxt_destroy = Some(adreno_drawctxt_destroy);
__init.drawctxt_dump = Some(adreno_drawctxt_dump);
__init.setproperty = Some(adreno_setproperty);
__init.setproperty_compat = Some(adreno_setproperty_compat);
__init.drawctxt_sched = Some(adreno_drawctxt_sched);
__init.resume = Some(adreno_dispatcher_start);
__init.regulator_enable = Some(adreno_regulator_enable);
__init.is_hw_collapsible = Some(adreno_is_hw_collapsible);
__init.regulator_disable = Some(adreno_regulator_disable);
__init.pwrlevel_change_settings = Some(adreno_pwrlevel_change_settings);
__init.query_property_list = Some(adreno_query_property_list);
__init.is_hwcg_on = Some(adreno_is_hwcg_on);
__init.gpu_clock_set = Some(adreno_gpu_clock_set);
__init.gpu_bus_set = Some(adreno_gpu_bus_set);
__init.deassert_gbif_halt = Some(adreno_deassert_gbif_halt);
__init.queue_recurring_cmd = Some(adreno_queue_recurring_cmd);
__init.dequeue_recurring_cmd = Some(adreno_dequeue_recurring_cmd);
__init.set_isdb_breakpoint_registers = Some(adreno_set_isdb_breakpoint_registers);
__init.create_hw_fence = Some(adreno_create_hw_fence);
__init } };
    pub static adreno_component_match: [of_device_id; 7] = unsafe { { let mut __init: [of_device_id; 7] = core::mem::zeroed();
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
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 103u8;
__init[1].compatible[6] = 101u8;
__init[1].compatible[7] = 110u8;
__init[1].compatible[8] = 55u8;
__init[1].compatible[9] = 45u8;
__init[1].compatible[10] = 103u8;
__init[1].compatible[11] = 109u8;
__init[1].compatible[12] = 117u8;
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 103u8;
__init[2].compatible[6] = 112u8;
__init[2].compatible[7] = 117u8;
__init[2].compatible[8] = 45u8;
__init[2].compatible[9] = 103u8;
__init[2].compatible[10] = 109u8;
__init[2].compatible[11] = 117u8;
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 103u8;
__init[3].compatible[6] = 112u8;
__init[3].compatible[7] = 117u8;
__init[3].compatible[8] = 45u8;
__init[3].compatible[9] = 114u8;
__init[3].compatible[10] = 103u8;
__init[3].compatible[11] = 109u8;
__init[3].compatible[12] = 117u8;
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 107u8;
__init[4].compatible[6] = 103u8;
__init[4].compatible[7] = 115u8;
__init[4].compatible[8] = 108u8;
__init[4].compatible[9] = 45u8;
__init[4].compatible[10] = 115u8;
__init[4].compatible[11] = 109u8;
__init[4].compatible[12] = 109u8;
__init[4].compatible[13] = 117u8;
__init[4].compatible[14] = 45u8;
__init[4].compatible[15] = 118u8;
__init[4].compatible[16] = 50u8;
__init[5].compatible[0] = 113u8;
__init[5].compatible[1] = 99u8;
__init[5].compatible[2] = 111u8;
__init[5].compatible[3] = 109u8;
__init[5].compatible[4] = 44u8;
__init[5].compatible[5] = 115u8;
__init[5].compatible[6] = 109u8;
__init[5].compatible[7] = 109u8;
__init[5].compatible[8] = 117u8;
__init[5].compatible[9] = 45u8;
__init[5].compatible[10] = 107u8;
__init[5].compatible[11] = 103u8;
__init[5].compatible[12] = 115u8;
__init[5].compatible[13] = 108u8;
__init[5].compatible[14] = 45u8;
__init[5].compatible[15] = 99u8;
__init[5].compatible[16] = 98u8;
__init } };
    pub static adreno_property_funcs: [__anon_rec_3f1863e40745; 21] = unsafe { { let mut __init: [__anon_rec_3f1863e40745; 21] = core::mem::zeroed();
__init[0].r#type = (1 as i32);
__init[0].func = Some(adreno_prop_device_info);
__init[1].r#type = (2 as i32);
__init[1].func = Some(adreno_prop_device_shadow);
__init[2].r#type = (25 as i32);
__init[2].func = Some(adreno_prop_device_qdss_stm);
__init[3].r#type = (32 as i32);
__init[3].func = Some(adreno_prop_device_qtimer);
__init[4].r#type = (6 as i32);
__init[4].func = Some(adreno_prop_s32);
__init[5].r#type = (7 as i32);
__init[5].func = Some(adreno_prop_s32);
__init[6].r#type = (19 as i32);
__init[6].func = Some(adreno_prop_uche_gmem_addr);
__init[7].r#type = (21 as i32);
__init[7].func = Some(adreno_prop_ucode_version);
__init[8].r#type = (23 as i32);
__init[8].func = Some(adreno_prop_u32);
__init[9].r#type = (26 as i32);
__init[9].func = Some(adreno_prop_u32);
__init[10].r#type = (27 as i32);
__init[10].func = Some(adreno_prop_u32);
__init[11].r#type = (24 as i32);
__init[11].func = Some(adreno_prop_u32);
__init[12].r#type = (37 as i32);
__init[12].func = Some(adreno_prop_u32);
__init[13].r#type = (38 as i32);
__init[13].func = Some(adreno_prop_gaming_bin);
__init[14].r#type = (41 as i32);
__init[14].func = Some(adreno_prop_gpu_model);
__init[15].r#type = (42 as i32);
__init[15].func = Some(adreno_prop_u32);
__init[16].r#type = (43 as i32);
__init[16].func = Some(adreno_prop_u32);
__init[17].r#type = (45 as i32);
__init[17].func = Some(adreno_prop_u32);
__init[18].r#type = (46 as i32);
__init[18].func = Some(adreno_prop_u32);
__init[19].r#type = (47 as i32);
__init[19].func = Some(adreno_prop_uche_trap_base);
__init[20].r#type = (48 as i32);
__init[20].func = Some(adreno_prop_u32);
__init } };
    pub static adreno_ops: component_master_ops = unsafe { { let mut __init: component_master_ops = core::mem::zeroed();
__init.bind = Some(adreno_bind);
__init.unbind = Some(adreno_unbind);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_power_operations: adreno_power_ops = unsafe { { let mut __init: adreno_power_ops = core::mem::zeroed();
__init.first_open = Some(adreno_open);
__init.last_close = Some(adreno_close);
__init.active_count_get = Some(adreno_pwrctrl_active_count_get);
__init.pm_suspend = Some(adreno_suspend);
__init.pm_resume = Some(adreno_resume);
__init.touch_wakeup = Some(adreno_touch_wakeup);
__init } };
    pub static adreno_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(adreno_pm_suspend);
__init.resume = Some(adreno_pm_resume);
__init.freeze = Some(adreno_pm_suspend);
__init.thaw = Some(adreno_pm_resume);
__init.poweroff = Some(adreno_pm_suspend);
__init.restore = Some(adreno_pm_resume);
__init } };
    pub static mut adreno_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(adreno_probe);
__init.remove = Some(adreno_remove);
__init.driver.name = ((b"kgsl-3d\0".as_ptr()) as *const u8);
__init.driver.pm = (((&raw const (adreno_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (adreno_match_table))) as *const of_device_id);
__init } };
    pub static __param_str_preempt_enable: [u8; 15] = [112u8, 114u8, 101u8, 101u8, 109u8, 112u8, 116u8, 95u8, 101u8, 110u8, 97u8, 98u8, 108u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_preempt_enable: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_preempt_enable))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_bool))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (adreno_preemption_enable))) as *mut bool)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_gpu_sku_override: [u8; 17] = [103u8, 112u8, 117u8, 95u8, 115u8, 107u8, 117u8, 95u8, 111u8, 118u8, 101u8, 114u8, 114u8, 105u8, 100u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_gpu_sku_override: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_gpu_sku_override))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (kgsl_gpu_sku_override))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static __param_str_gpu_speed_bin_override: [u8; 23] = [103u8, 112u8, 117u8, 95u8, 115u8, 112u8, 101u8, 101u8, 100u8, 95u8, 98u8, 105u8, 110u8, 95u8, 111u8, 118u8, 101u8, 114u8, 114u8, 105u8, 100u8, 101u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_gpu_speed_bin_override: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_gpu_speed_bin_override))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((384 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (kgsl_gpu_speed_bin_override))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
}
use __globals::device_3d0;
use __globals::adreno_preemption_enable;
use __globals::kgsl_gpu_sku_override;
use __globals::kgsl_gpu_speed_bin_override;
pub use __globals::adreno_wake_nice;
pub use __globals::adreno_wake_timeout;
use __globals::adreno_input_ids;
use __globals::adreno_input_handler;
use __globals::adreno_gpulist;
use __globals::adreno_gpu_core_a306;
use __globals::adreno_gpu_core_a306a;
use __globals::adreno_gpu_core_a304;
use __globals::adreno_gpu_core_a405;
use __globals::adreno_gpu_core_a418;
use __globals::adreno_gpu_core_a420;
use __globals::adreno_gpu_core_a430;
use __globals::adreno_gpu_core_a530v1;
use __globals::adreno_gpu_core_a530v2;
use __globals::a530_hwcg_regs;
use __globals::a530_vbif_regs;
use __globals::adreno_gpu_core_a530v3;
use __globals::adreno_gpu_core_a505;
use __globals::a50x_hwcg_regs;
use __globals::adreno_gpu_core_a506;
use __globals::adreno_gpu_core_a510;
use __globals::a510_hwcg_regs;
use __globals::adreno_gpu_core_a540v1;
use __globals::adreno_gpu_core_a540v2;
use __globals::a540_hwcg_regs;
use __globals::a540_vbif_regs;
use __globals::adreno_gpu_core_a512;
use __globals::a512_hwcg_regs;
use __globals::adreno_gpu_core_a508;
use __globals::adreno_gpu_core_a630v1;
use __globals::adreno_gpu_core_a630v2;
use __globals::a630_hwcg_regs;
use __globals::a630_vbif_regs;
use __globals::a630_protected_regs;
use __globals::adreno_gpu_core_a615;
use __globals::a615_hwcg_regs;
use __globals::a615_gbif_regs;
use __globals::adreno_gpu_core_a618;
use __globals::adreno_gpu_core_a619;
use __globals::adreno_gpu_core_a619_variant;
use __globals::adreno_gpu_core_a620;
use __globals::a620_hwcg_regs;
use __globals::a650_gbif_regs;
use __globals::a620_protected_regs;
use __globals::adreno_gpu_core_a621;
use __globals::adreno_gpu_core_a635;
use __globals::a660_hwcg_regs;
use __globals::a660_protected_regs;
use __globals::adreno_gpu_core_a640;
use __globals::a640_hwcg_regs;
use __globals::a640_vbif_regs;
use __globals::adreno_gpu_core_a650;
use __globals::a650_hwcg_regs;
use __globals::adreno_gpu_core_a650v2;
use __globals::adreno_gpu_core_a660;
use __globals::adreno_gpu_core_a660v2;
use __globals::adreno_gpu_core_a663;
use __globals::a663_hwcg_regs;
use __globals::a663_protected_regs;
use __globals::adreno_gpu_core_a680;
use __globals::a680_hwcg_regs;
use __globals::adreno_gpu_core_a612;
use __globals::a612_hwcg_regs;
use __globals::adreno_gpu_core_a616;
use __globals::adreno_gpu_core_a610;
use __globals::adreno_gpu_core_a611;
use __globals::adreno_gpu_core_a660_shima;
use __globals::adreno_gpu_core_gen6_3_26_0;
use __globals::adreno_gpu_core_a702;
use __globals::a702_hwcg_regs;
use __globals::adreno_gpu_core_gen7_0_0;
use __globals::gen7_0_0_hwcg_regs;
use __globals::gen7_0_0_ao_hwcg_regs;
use __globals::gen7_0_0_gbif_cx_regs;
use __globals::gen7_0_0_protected_regs;
use __globals::adreno_gpu_core_gen7_0_1;
use __globals::adreno_gpu_core_a662;
use __globals::adreno_gpu_core_gen7_2_0;
use __globals::gen7_2_0_hwcg_regs;
use __globals::gen7_2_0_ao_hwcg_regs;
use __globals::gen7_2_0_gbif_cx_regs;
use __globals::adreno_gpu_core_gen7_2_1;
use __globals::adreno_gpu_core_gen7_3_0;
use __globals::gen7_3_0_hwcg_regs;
use __globals::gen7_3_0_gbif_cx_regs;
use __globals::adreno_gpu_core_gen7_4_0;
use __globals::adreno_gpu_core_gen7_6_0;
use __globals::gen7_6_0_gbif_client_qos_values;
use __globals::adreno_gpu_core_gen7_9_0;
use __globals::gen7_9_0_protected_regs;
use __globals::adreno_gpu_core_gen7_9_1;
use __globals::adreno_gpu_core_gen7_14_0;
use __globals::adreno_gpu_core_gen7_11_0;
use __globals::adreno_gpu_core_gen7_17_0;
use __globals::adreno_gpu_core_gen8_0_0;
use __globals::gen8_ao_hwcg_regs;
use __globals::gen8_0_0_gbif_cx_regs;
use __globals::gen8_0_0_protected_regs;
use __globals::gen8_0_0_nonctxt_regs;
use __globals::therm_profile_8_0_0;
use __globals::adreno_gpu_core_gen8_0_1;
use __globals::adreno_gpu_core_gen8_3_0;
use __globals::gen8_3_0_gbif_cx_regs;
use __globals::gen8_3_0_nonctxt_regs;
use __globals::adreno_gpu_core_gen8_4_0;
use __globals::gen8_4_0_nonctxt_regs;
use __globals::gen8_4_0_gbif_client_qos_values;
use __globals::adreno_gpu_core_gen8_6_0;
use __globals::gen8_6_0_nonctxt_regs;
use __globals::adreno_quirks;
use __globals::adreno_match_table;
use __globals::adreno_regmap_ops;
use __globals::adreno_functable;
use __globals::adreno_component_match;
use __globals::adreno_property_funcs;
use __globals::adreno_ops;
pub use __globals::adreno_power_operations;
use __globals::adreno_pm_ops;
use __globals::adreno_platform_driver;
use __globals::__param_str_preempt_enable;
use __globals::__param_preempt_enable;
use __globals::__param_str_gpu_sku_override;
use __globals::__param_gpu_sku_override;
use __globals::__param_str_gpu_speed_bin_override;
use __globals::__param_gpu_speed_bin_override;

core::arch::global_asm!(".globl __mod_device_table__kmod_msm_kgsl__of__adreno_match_table\n.set __mod_device_table__kmod_msm_kgsl__of__adreno_match_table, adreno_match_table\n.type __mod_device_table__kmod_msm_kgsl__of__adreno_match_table, %object\n.size __mod_device_table__kmod_msm_kgsl__of__adreno_match_table, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, kgsl_3d_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, kgsl_3d_exit");

// source line 61
unsafe extern "C" fn get_ucode_version(mut data: *const u32) -> u32 {
    let mut version: u32 = (*(data).wrapping_offset(((1 as i32)) as isize));
    if ((((version) & ((((15 as i32)) as u32)))) != ((((10 as i32)) as u32))) {
        return version;
    }
    { let __old = version; let __nv = (__old & ((((!((4095 as i32)))) as u32))); version = __nv; __nv };
    return ((version) | ((((((*(data).wrapping_offset(((3 as i32)) as isize))) & ((((16773120 as i32)) as u32)))) >> (((12 as i32)) as u32))));
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_get_firmware(mut adreno_dev: *mut adreno_device, mut fwfile: *const u8, mut firmware: *mut adreno_firmware) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = 0 as i32;
    if (!(IS_ERR_OR_NULL((((*(firmware)).memdesc) as *const core::ffi::c_void)))) {
        return (0 as i32);
    }
    ret = request_firmware((((&raw mut (fw))) as *mut *const firmware), fwfile, (((&raw mut (*((*(device)).pdev)).dev)) as *mut device));
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"request_firmware(%s) failed: %d\n\0".as_ptr()) as *const u8), fwfile, ret);
 };
        return ret;
    }
    (*(firmware)).memdesc = kgsl_allocate_global(device, (((*(fw)).size).wrapping_sub((((4 as i32)) as u64))), (0 as u32), (16777216 as u64), (((128 as u64)) as u32), ((b"ucode\0".as_ptr()) as *const u8));
    ret = PTR_ERR_OR_ZERO((((*(firmware)).memdesc) as *const core::ffi::c_void));
    if (!((ret) != 0)) {
        memcpy((*((*(firmware)).memdesc)).hostptr, (((((((*(fw)).data).wrapping_offset(((4 as i32)) as isize))) as *const u8)) as *const core::ffi::c_void), (((*(fw)).size).wrapping_sub((((4 as i32)) as u64))));
        (*(firmware)).size = { let __a: u64 = (((*(fw)).size).wrapping_sub((((4 as i32)) as u64))); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        (*(firmware)).version = get_ucode_version((((((*(fw)).data) as *mut u32)) as *const u32));
    }
    release_firmware(fw);
    return ret;
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_zap_shader_load(mut adreno_dev: *mut adreno_device, mut name: *const u8) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if (((!(!(name).is_null()))) || (((*(adreno_dev)).zap_loaded) != 0)) {
        return (0 as i32);
    }
    ret = kgsl_zap_shader_load((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), name);
    if (!((ret) != 0)) {
        (*(adreno_dev)).zap_loaded = (((1 as i32)) as u32);
    }
    return ret;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_readreg64(mut adreno_dev: *mut adreno_device, mut lo: u32, mut hi: u32, mut val: *mut u64) {
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut val_lo: u32 = (0 as u32);
    let mut val_hi: u32 = (0 as u32);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if adreno_checkreg_off(adreno_dev, lo) {
        kgsl_regread(device, (*((*(gpudev)).reg_offsets).wrapping_offset((lo) as isize)), (((&raw mut (val_lo))) as *mut u32));
    }
    if adreno_checkreg_off(adreno_dev, hi) {
        kgsl_regread(device, (*((*(gpudev)).reg_offsets).wrapping_offset((hi) as isize)), (((&raw mut (val_hi))) as *mut u32));
    }
    (*(val)) = ((((val_lo) as u64)) | (((((val_hi) as u64)) << (((32 as i32)) as u32))));
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_get_rptr(mut rb: *mut adreno_ringbuffer) -> u32 {
    let mut adreno_dev: *mut adreno_device = (((((((rb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((6776 as u64)).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((1320u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rptr: u32 = (0 as u32);
    kgsl_sharedmem_readl((((*(device)).scratch) as *const kgsl_memdesc), (((&raw mut (rptr))) as *mut u32), (((((*(rb)).id) as u64)).wrapping_mul((32u64))));
    return rptr;
}

// source line 179
unsafe extern "C" fn adreno_touch_wakeup(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_pwrctrl_change_state(device, (2 as i32));
    mod_timer((((&raw mut (*(device)).idle_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(adreno_wake_timeout))));
}

// source line 207
unsafe extern "C" fn adreno_input_work(mut work: *mut work_struct) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((12672 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ops: *const adreno_power_ops = (*((*((*(adreno_dev)).gpucore)).gpudev)).power_ops;
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    ((*(device)).pwrctrl).wake_on_touch = ((1 as i32)) != 0;
    (((*(ops)).touch_wakeup).unwrap_unchecked())(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_touch_wake(mut device: *mut kgsl_device) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if ((*(device)).pwrctrl).wake_on_touch {
        return;
    }
    if (((*(device)).state) == ((((128 as i32)) as u32))) {
        schedule_work((((&raw mut (*(adreno_dev)).input_work)) as *mut work_struct));
    }
}

// source line 244
unsafe extern "C" fn adreno_input_event(mut handle: *mut input_handle, mut r#type: u32, mut code: u32, mut value: i32) {
    let mut device: *mut kgsl_device = (((*((*(handle)).handler)).private) as *mut kgsl_device);
    if ((r#type) == ((((3 as i32)) as u32))) {
        adreno_touch_wake(device);
    }
}

// source line 255
unsafe extern "C" fn adreno_input_connect(mut handler: *mut input_handler, mut dev: *mut input_dev, mut id: *const input_device_id) -> i32 {
    let mut handle: *mut input_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_handle);
    let mut ret: i32 = 0 as i32;
    handle = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut input_handle);
    if ((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut input_handle))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(handle)).dev = dev;
    (*(handle)).handler = handler;
    (*(handle)).name = (*(handler)).name;
    ret = input_register_handle(handle);
    if (ret) != 0 {
        kfree(((handle) as *const core::ffi::c_void));
        return ret;
    }
    ret = input_open_device(handle);
    if (ret) != 0 {
        input_unregister_handle(handle);
        kfree(((handle) as *const core::ffi::c_void));
    }
    return ret;
}

// source line 284
unsafe extern "C" fn adreno_input_disconnect(mut handle: *mut input_handle) {
    input_close_device(handle);
    input_unregister_handle(handle);
    kfree(((handle) as *const core::ffi::c_void));
}

// source line 333
unsafe extern "C" fn _soft_reset(mut adreno_dev: *mut adreno_device) {
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut reg: u32 = 0 as u32;
    adreno_writereg(adreno_dev, (((17 as i32)) as u32), (((1 as i32)) as u32));
    adreno_readreg(adreno_dev, (((17 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    adreno_writereg(adreno_dev, (((17 as i32)) as u32), (0 as u32));
    clear_bit((((8 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    if ((*(gpudev)).regulator_enable).is_some() {
        (((*(gpudev)).regulator_enable).unwrap_unchecked())(adreno_dev);
    }
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_irqctrl(mut adreno_dev: *mut adreno_device, mut state: i32) {
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if (!(((*(adreno_dev)).irq_mask) != 0)) {
        return;
    }
    adreno_writereg(adreno_dev, (((16 as i32)) as u32), (if (state) != 0 { (*(adreno_dev)).irq_mask } else { (0 as u32) }));
    if ((*(gpudev)).swfuse_irqctrl).is_some() {
        (((*(gpudev)).swfuse_irqctrl).unwrap_unchecked())(adreno_dev, (state) != 0);
    }
}

// source line 379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_hang_int_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_hang_int_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).dev) as *const device), ((b"MISC: GPU hang detected\n\0".as_ptr()) as *const u8));
 };
        }
    }
    adreno_irqctrl(adreno_dev, (0 as i32));
    adreno_scheduler_fault(adreno_dev, (((2 as u64)) as u32));
}

// source line 396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_cp_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    adreno_scheduler_queue(adreno_dev);
}

// source line 401
unsafe extern "C" fn adreno_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut ret: u32 = 0 as u32;
    atomic_inc((((&raw mut (*(adreno_dev)).pending_irq_refcnt)) as *mut atomic_t));
    {
        {
        }
        core::arch::asm!("dmb ish", options(nostack));
    }
    ret = (((*(gpudev)).irq_handler).unwrap_unchecked())(adreno_dev);
    {
        {
        }
        core::arch::asm!("dmb ish", options(nostack));
    }
    atomic_dec((((&raw mut (*(adreno_dev)).pending_irq_refcnt)) as *mut atomic_t));
    {
        {
        }
        core::arch::asm!("dmb ish", options(nostack));
    }
    return ret;
}

// source line 423
unsafe extern "C" fn adreno_freq_limiter_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_freq_limiter_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU req freq %u from prev freq %u unsupported for speed_bin: %d, soc_code: 0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(device)).pwrctrl).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((((*(device)).pwrctrl).active_pwrlevel) as isize))).gpu_freq, ((*((((&raw mut ((*(device)).pwrctrl).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((((*(device)).pwrctrl).previous_pwrlevel) as isize))).gpu_freq, (*(device)).speed_bin, (*(device)).soc_code);
 };
        }
    }
    reset_control_reset((*(device)).freq_limiter_irq_clear);
    return (((1 as i32)) as u32);
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_irq_callbacks(mut adreno_dev: *mut adreno_device, mut funcs: *const adreno_irq_funcs, mut status: u32) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: u32 = (0 as u32);
    '__kf_loop_1: while (status) != 0 {
        let mut i: i32 = ((fls(status)).wrapping_sub((1 as i32)));
        if (((*(funcs).wrapping_offset((i) as isize))).func).is_some() {
            if ((((((*(adreno_dev)).irq_mask) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                ((((*(funcs).wrapping_offset((i) as isize))).func).unwrap_unchecked())(adreno_dev, i);
            }
        } else {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_irq_callbacks\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"Unhandled interrupt bit %x\n\0".as_ptr()) as *const u8), i);
 };
            }
        }
        ret = (((1 as i32)) as u32);
        { let __old = status; let __nv = (__old & ((((!((((1 as u64)) << ((i) as u32))))) as u32))); status = __nv; __nv };
    }
    return ret;
}

// source line 461
#[inline(always)]
unsafe extern "C" fn _rev_match(mut id: u32, mut entry: u32) -> bool {
    return ((((entry) == ((((!((0 as i32)))) as u32)))) || (((entry) == (id))));
}

// source line 467
unsafe extern "C" fn _get_gpu_core(mut pdev: *mut platform_device, mut chipid: *mut u32) -> *const adreno_gpu_core {
    let mut i: i32 = 0 as i32;
    let mut node: *mut device_node = adreno_get_gpu_model_node(pdev);
    if (((!(!(node).is_null()))) || ((!(!(of_find_property(((node) as *const device_node), ((b"compatible\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null())))) {
        node = ((*(pdev)).dev).of_node;
    }
    (*(chipid)) = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((58 as u64)))) { break '__kf_loop_1; }
            if ((!((*((*((((&raw mut (adreno_gpulist))) as *mut *const adreno_gpu_core)).wrapping_offset((i) as isize)))).compatible).is_null()) && ((of_device_is_compatible(((node) as *const device_node), (*((*((((&raw mut (adreno_gpulist))) as *mut *const adreno_gpu_core)).wrapping_offset((i) as isize)))).compatible)) != 0)) {
                if (!((adreno_get_chipid(pdev, chipid)) != 0)) {
                    return (*((((&raw mut (adreno_gpulist))) as *mut *const adreno_gpu_core)).wrapping_offset((i) as isize));
                }
                { {
}
_dev_crit((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"No chipid associated with %s\n\0".as_ptr()) as *const u8), (*((*((((&raw mut (adreno_gpulist))) as *mut *const adreno_gpu_core)).wrapping_offset((i) as isize)))).compatible);
 };
                return (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpu_core);
            }
        }
    }
    if (!((adreno_get_chipid(pdev, chipid)) != 0)) {
        let mut core: u32 = (({ {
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
(((((((*(chipid))) as u64)) & ((4278190080 as u64)))) >> (((24 as i32)) as u32)) } }) as u32);
        let mut major: u32 = (({ {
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
(((((((*(chipid))) as u64)) & ((16711680 as u64)))) >> (((16 as i32)) as u32)) } }) as u32);
        let mut minor: u32 = (({ {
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
(((((((*(chipid))) as u64)) & ((65280 as u64)))) >> (((8 as i32)) as u32)) } }) as u32);
        let mut patchid: u32 = (({ {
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
(((((*(chipid))) as u64)) & ((255 as u64))) } }) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((58 as u64)))) { break '__kf_loop_2; }
                if ((((((((core) == ((*((*((((&raw mut (adreno_gpulist))) as *mut *const adreno_gpu_core)).wrapping_offset((i) as isize)))).core))) && ((((_rev_match(major, (*((*((((&raw mut (adreno_gpulist))) as *mut *const adreno_gpu_core)).wrapping_offset((i) as isize)))).major)) as i32)) != 0))) && ((((_rev_match(minor, (*((*((((&raw mut (adreno_gpulist))) as *mut *const adreno_gpu_core)).wrapping_offset((i) as isize)))).minor)) as i32)) != 0))) && ((((_rev_match(patchid, (*((*((((&raw mut (adreno_gpulist))) as *mut *const adreno_gpu_core)).wrapping_offset((i) as isize)))).patchid)) as i32)) != 0)) {
                    return (*((((&raw mut (adreno_gpulist))) as *mut *const adreno_gpu_core)).wrapping_offset((i) as isize));
                }
            }
        }
    }
    { {
}
_dev_crit((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Unknown GPU chip ID %8.8x\n\0".as_ptr()) as *const u8), (*(chipid)));
 };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpu_core);
}

// source line 539
unsafe extern "C" fn adreno_get_chipid(mut pdev: *mut platform_device, mut chipid: *mut u32) -> i32 {
    let mut id: u32 = 0 as u32;
    if (!((of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,chipid\0".as_ptr()) as *const u8), chipid)) != 0)) {
        return (0 as i32);
    }
    id = socinfo_get_partinfo_chip_id((((1 as i32)) as u32));
    if (id) != 0 {
        (*(chipid)) = id;
    }
    return (if (id) != 0 { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 554
unsafe extern "C" fn adreno_update_soc_hw_revision_quirks(mut adreno_dev: *mut adreno_device, mut pdev: *mut platform_device) {
    let mut node: *mut device_node = ((*(pdev)).dev).of_node;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_1; }
            if of_property_read_bool(((node) as *const device_node), ((*((((&raw mut (adreno_quirks))) as *mut __anon_rec_aeeacf3ca928)).wrapping_offset((i) as isize))).prop) {
                { let __lp = ((&raw mut (*(adreno_dev)).quirks)) as *mut u32; let __old = *__lp; let __nv = (__old | (((*((((&raw mut (adreno_quirks))) as *mut __anon_rec_aeeacf3ca928)).wrapping_offset((i) as isize))).quirk)); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 568
unsafe extern "C" fn adreno_identify_gpu(mut pdev: *mut platform_device, mut chipid: *mut u32) -> *const adreno_gpu_core {
    let mut gpucore: *const adreno_gpu_core = _get_gpu_core(pdev, chipid);
    if (!(!(gpucore).is_null())) {
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *const adreno_gpu_core);
    }
    if ((((*(gpucore)).features) & ((1024 as u64)))) != 0 {
        if !((*(gpucore)).compatible).is_null() {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Support for GPU %s has been deprecated\n\0".as_ptr()) as *const u8), (*(gpucore)).compatible);
 };
        } else {
            { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Support for GPU %x.%d.%x.%d has been deprecated\n\0".as_ptr()) as *const u8), (*(gpucore)).core, (*(gpucore)).major, (*(gpucore)).minor, (*(gpucore)).patchid);
 };
        }
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *const adreno_gpu_core);
    }
    return gpucore;
}

// source line 604
unsafe extern "C" fn adreno_build_opp_table(mut dev: *mut device, mut pwr: *mut kgsl_pwrctrl) {
    let mut i: i32 = 0 as i32;
    if ((dev_pm_opp_get_opp_count(dev)) > ((0 as i32))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
            dev_pm_opp_add(dev, ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq) as u64), (0 as u64));
        }
    }
}

// source line 617
unsafe extern "C" fn adreno_of_parse_pwrlevels(mut adreno_dev: *mut adreno_device, mut node: *mut device_node) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ret: i32 = 0 as i32;
    let mut index: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    let mut voltage: u32 = 0 as u32;
    let mut bus: u32 = 0 as u32;
    let mut level: *mut kgsl_pwrlevel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrlevel);
    '__lbl_out: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
        (*(pwr)).num_pwrlevels = (0 as u32);
        {
            child = of_get_next_child(((node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((node) as *const device_node), child); child = __v; __v }; }
                if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                freq = (0 as u32);
                ret = of_property_read_u32(((child) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
                if (ret) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%pOF: powerlevel index not found\n\0".as_ptr()) as *const u8), child);
 };
                    break '__lbl_out;
                }
                ret = of_property_read_u32(((child) as *const device_node), ((b"qcom,gpu-freq\0".as_ptr()) as *const u8), (((&raw mut (freq))) as *mut u32));
                if (ret) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%pOF: Unable to read qcom,gpu-freq\n\0".as_ptr()) as *const u8), child);
 };
                    break '__lbl_out;
                }
                if (!((freq) != 0)) {
                    continue '__kf_loop_1;
                }
                ret = of_property_read_u32(((child) as *const device_node), ((b"qcom,level\0".as_ptr()) as *const u8), (((&raw mut (voltage))) as *mut u32));
                if (ret) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%pOF: Unable to read qcom,level\n\0".as_ptr()) as *const u8), child);
 };
                    break '__lbl_out;
                }
                ret = kgsl_of_property_read_ddrtype(child, ((b"qcom,bus-freq\0".as_ptr()) as *const u8), (((&raw mut (bus))) as *mut u32));
                if (ret) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%pOF:Unable to read qcom,bus-freq\n\0".as_ptr()) as *const u8), child);
 };
                    break '__lbl_out;
                }
                if ((((index) as u64)) >= ((32 as u64))) {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%pOF: Pwrlevel index %d is out of range\n\0".as_ptr()) as *const u8), child, index);
 };
                    continue '__kf_loop_1;
                }
                if ((index) >= ((*(pwr)).num_pwrlevels)) {
                    (*(pwr)).num_pwrlevels = ((index).wrapping_add((((1 as i32)) as u32)));
                }
                level = (((((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((index) as isize))) as *mut kgsl_pwrlevel);
                (*(level)).gpu_freq = freq;
                (*(level)).bus_freq = bus;
                (*(level)).voltage_level = voltage;
                (*(level)).cx_level = (4294967295 as u32);
                of_property_read_u32(((child) as *const device_node), ((b"qcom,acd-level\0".as_ptr()) as *const u8), (((&raw mut (*(level)).acd_level)) as *mut u32));
                of_property_read_u32(((child) as *const device_node), ((b"qcom,cx-level\0".as_ptr()) as *const u8), (((&raw mut (*(level)).cx_level)) as *mut u32));
                (*(level)).bus_min = (*(level)).bus_freq;
                kgsl_of_property_read_ddrtype(child, ((b"qcom,bus-min\0".as_ptr()) as *const u8), (((&raw mut (*(level)).bus_min)) as *mut u32));
                (*(level)).bus_max = (*(level)).bus_freq;
                kgsl_of_property_read_ddrtype(child, ((b"qcom,bus-max\0".as_ptr()) as *const u8), (((&raw mut (*(level)).bus_max)) as *mut u32));
            }
        }
        adreno_build_opp_table((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), pwr);
        return (0 as i32);
    } // label: out
    of_node_put(child);
    return ret;
    0 as i32
}

// source line 702
unsafe extern "C" fn adreno_of_get_initial_pwrlevels(mut pwr: *mut kgsl_pwrctrl, mut node: *mut device_node) {
    let mut level: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!((((((of_property_read_u32(((node) as *const device_node), ((b"qcom,initial-pwrlevel\0".as_ptr()) as *const u8), (((((&raw mut (level))) as *mut i32)) as *mut u32))) != 0) || (((level) < ((0 as i32)))))) || (((((level) as u32)) >= ((*(pwr)).num_pwrlevels))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_74();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        level = (1 as i32);
    }
    (*(pwr)).active_pwrlevel = ((level) as u32);
    (*(pwr)).default_pwrlevel = ((level) as u32);
    (*(pwr)).max_pwrlevel = (0 as u32);
    if (of_property_read_u32(((node) as *const device_node), ((b"qcom,initial-min-pwrlevel\0".as_ptr()) as *const u8), (((((&raw mut (level))) as *mut i32)) as *mut u32))) != 0 {
        level = (((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    if ((((((level) < ((0 as i32)))) || (((((level) as u32)) >= ((*(pwr)).num_pwrlevels))))) || (((((level) as u32)) < ((*(pwr)).default_pwrlevel)))) {
        level = (((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    (*(pwr)).min_render_pwrlevel = ((level) as u32);
    (*(pwr)).min_pwrlevel = ((level) as u32);
}

// source line 729
unsafe extern "C" fn adreno_of_get_limits(mut adreno_dev: *mut adreno_device, mut node: *mut device_node) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwrctrl: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut throttle_level: u32 = 0 as u32;
    if (((!(((((*((*(adreno_dev)).gpucore)).features) & ((8 as u64)))) != 0))) || ((of_property_read_u32(((node) as *const device_node), ((b"qcom,throttle-pwrlevel\0".as_ptr()) as *const u8), (((&raw mut (throttle_level))) as *mut u32))) != 0)) {
        return;
    }
    throttle_level = { let mut __UNIQUE_ID_x__988: u32 = throttle_level;
let mut __UNIQUE_ID_y__989: u32 = (((*(pwrctrl)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)));
{
    {
    }
}
(if ((__UNIQUE_ID_x__988) < (__UNIQUE_ID_y__989)) { __UNIQUE_ID_x__988 } else { __UNIQUE_ID_y__989 }) };
    (*(pwrctrl)).throttle_mask = (((((((((0u64)) as i32)) as u64)).wrapping_add((((((18446744073709551615 as u64)) << (((((((*(pwrctrl)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))).wrapping_sub(throttle_level))) as u32))) & ((((18446744073709551615 as u64)) >> (((((63 as u64)).wrapping_sub((((((*(pwrctrl)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))) as u64)))) as u32))))))) as u32);
    (*(adreno_dev)).lm_enabled = ((1 as i32)) != 0;
}

// source line 748
unsafe extern "C" fn adreno_of_get_legacy_pwrlevels(mut adreno_dev: *mut adreno_device, mut parent: *mut device_node) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut ret: i32 = 0 as i32;
    node = of_find_node_by_name(parent, ((b"qcom,gpu-pwrlevels\0".as_ptr()) as *const u8));
    if ((node) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node))) {
        { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to find 'qcom,gpu-pwrlevels'\n\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ret = adreno_of_parse_pwrlevels(adreno_dev, node);
    if (!((ret) != 0)) {
        adreno_of_get_initial_pwrlevels((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl), parent);
        adreno_of_get_limits(adreno_dev, parent);
    }
    of_node_put(node);
    return ret;
}

// source line 774
unsafe extern "C" fn adreno_of_get_pwrlevels(mut adreno_dev: *mut adreno_device, mut parent: *mut device_node) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    node = of_find_node_by_name(parent, ((b"qcom,gpu-pwrlevel-bins\0".as_ptr()) as *const u8));
    if ((node) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node))) {
        return adreno_of_get_legacy_pwrlevels(adreno_dev, parent);
    }
    {
        child = of_get_next_child(((node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((node) as *const device_node), child); child = __v; __v }; }
            if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            let mut r#match: bool = ((0 as i32)) != 0;
            let mut tbl_size: i32 = 0 as i32;
            let mut bin: u32 = (0 as u32);
            if (!((of_property_read_u32(((child) as *const device_node), ((b"qcom,speed-bin\0".as_ptr()) as *const u8), (((&raw mut (bin))) as *mut u32))) != 0)) {
                r#match = ((bin) == ((*(device)).speed_bin));
            }
            if !(of_get_property(((child) as *const device_node), ((b"qcom,sku-codes\0".as_ptr()) as *const u8), (((&raw mut (tbl_size))) as *mut i32))).is_null() {
                let mut num_codes: i32 = (({ let __a: u64 = ((tbl_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                let mut i: i32 = 0 as i32;
                let mut sku_code: u32 = 0 as u32;
                if (((bin) != 0) && ((!(r#match)))) {
                    continue '__kf_loop_1;
                }
                r#match = ((0 as i32)) != 0;
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (num_codes))) { break '__kf_loop_2; }
                        if (((!((of_property_read_u32_index(((child) as *const device_node), ((b"qcom,sku-codes\0".as_ptr()) as *const u8), ((i) as u32), (((&raw mut (sku_code))) as *mut u32))) != 0))) && (((((sku_code) == ((0 as u32)))) || ((((*(device)).soc_code) == (sku_code)))))) {
                            r#match = ((1 as i32)) != 0;
                            break '__kf_loop_2;
                        }
                    }
                }
            }
            if r#match {
                let mut ret: i32 = adreno_of_parse_pwrlevels(adreno_dev, child);
                if (ret) != 0 {
                    of_node_put(child);
                    return ret;
                }
                adreno_of_get_initial_pwrlevels((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl), child);
                adreno_of_get_limits(adreno_dev, parent);
                adreno_of_get_limits(adreno_dev, child);
                of_node_put(child);
                return (0 as i32);
            }
        }
    }
    { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"No match for speed_bin:%d and soc_code:0x%x\n\0".as_ptr()) as *const u8), (*(device)).speed_bin, (*(device)).soc_code);
 };
    return ((19 as i32)).wrapping_neg();
}

// source line 847
unsafe extern "C" fn register_l3_voter(mut device: *mut kgsl_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    static mut __print_once: bool = false;
    #[unsafe(link_section = ".data..read_mostly")]
    #[used(compiler)]
    static mut __print_once__1: bool = false;
    '__lbl_done: {
        ret = (0 as i32);
        if ({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(device)).num_l3_pwrlevels)) as *mut u32)) as *const u32)) as *const u32) }) != 0 {
            return ret;
        }
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        if (!((*(device)).l3_vote)) {
            break '__lbl_done;
        }
        if ((*(device)).num_l3_pwrlevels) != 0 {
            break '__lbl_done;
        }
        memset((((((&raw mut (*(device)).l3_freq)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (12u64));
        ret = qcom_dcvs_register_voter(((b"kgsl-l3\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (0 as u32));
        if (ret) != 0 {
            {
                if (!(__print_once)) {
                    __print_once = ((1 as i32)) != 0;
                    { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to register l3 dcvs voter: %d\n\0".as_ptr()) as *const u8), ret);
 };
                }
            }
            break '__lbl_done;
        }
        ret = qcom_dcvs_hw_minmax_get((((2 as i32)) as u32), (((((((&raw mut (*(device)).l3_freq)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32), (((((((&raw mut (*(device)).l3_freq)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32));
        if (ret) != 0 {
            {
                if (!(__print_once__1)) {
                    __print_once__1 = ((1 as i32)) != 0;
                    { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to get min/max for l3 dcvs: %d\n\0".as_ptr()) as *const u8), ret);
 };
                }
            }
            qcom_dcvs_unregister_voter(((b"kgsl-l3\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (0 as u32));
            memset((((((&raw mut (*(device)).l3_freq)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (12u64));
            break '__lbl_done;
        }
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(device)).num_l3_pwrlevels)) as *mut u32)) as *mut u32)) as *mut u32, (((3 as i32)) as u32));
            }
        }
    } // label: done
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 896
unsafe extern "C" fn adreno_of_get_power(mut adreno_dev: *mut adreno_device, mut pdev: *mut platform_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = adreno_of_get_pwrlevels(adreno_dev, ((*(pdev)).dev).of_node);
    if (ret) != 0 {
        return ret;
    }
    atomic64_set((((&raw mut ((*(device)).pwrctrl).interval_timeout)) as *mut atomic64_t), (((80 as i32)) as i64));
    ((*(device)).pwrctrl).bus_control = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 915
unsafe extern "C" fn adreno_read_speed_bin(mut pdev: *mut platform_device) -> i32 {
    let mut cell: *mut nvmem_cell = nvmem_cell_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"speed_bin\0".as_ptr()) as *const u8));
    let mut ret: i32 = PTR_ERR_OR_ZERO(((cell) as *const core::ffi::c_void));
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: i32 = (0 as i32);
    let mut len: u64 = 0 as u64;
    if (ret) != 0 {
        if ((ret) == (((2 as i32)).wrapping_neg())) {
            return (0 as i32);
        }
        return ret;
    }
    buf = nvmem_cell_read(cell, (((&raw mut (len))) as *mut u64));
    nvmem_cell_put(cell);
    if __kforge_is_err(((buf) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((buf) as *const core::ffi::c_void))) as i32);
    }
    memcpy((((((&raw mut (val))) as *mut i32)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), { let mut __UNIQUE_ID_x__993: u64 = len;
let mut __UNIQUE_ID_y__994: u64 = (4u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__993) < (__UNIQUE_ID_y__994)) { __UNIQUE_ID_x__993 } else { __UNIQUE_ID_y__994 }) });
    kfree(((buf) as *const core::ffi::c_void));
    return val;
}

// source line 942
unsafe extern "C" fn adreno_read_soc_code(mut device: *mut kgsl_device) {
    let mut feature_code: i32 = 0 as i32;
    let mut pcode: i32 = 0 as i32;
    let mut internal_sku: bool = false;
    feature_code = { let mut __UNIQUE_ID_x__996: i32 = socinfo_get_feature_code();
let mut __UNIQUE_ID_y__997: i32 = (0 as i32);
(if ((__UNIQUE_ID_x__996) > (__UNIQUE_ID_y__997)) { __UNIQUE_ID_x__996 } else { __UNIQUE_ID_y__997 }) };
    internal_sku = ((((feature_code) >= ((241 as i32)))) && (((feature_code) < ((257 as i32)))));
    pcode = (if (((internal_sku) as i32)) != 0 { { let mut __UNIQUE_ID_x__998: i32 = socinfo_get_pcode();
let mut __UNIQUE_ID_y__999: i32 = (0 as i32);
(if ((__UNIQUE_ID_x__998) > (__UNIQUE_ID_y__999)) { __UNIQUE_ID_x__998 } else { __UNIQUE_ID_y__999 }) } } else { (0 as i32) });
    (*(device)).soc_code = (((({ {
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
((((((pcode) as u64)) << (((16 as i32)) as u32))) & ((4294901760 as u64))) } }) | ({ {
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
((((feature_code) as u64)) & ((65535 as u64))) } }))) as u32);
    if internal_sku {
        if ((kgsl_gpu_sku_override) != ((!((0 as u32))))) {
            (*(device)).soc_code = kgsl_gpu_sku_override;
        }
        if ((kgsl_gpu_speed_bin_override) != ((!((0 as u32))))) {
            (*(device)).speed_bin = kgsl_gpu_speed_bin_override;
        }
    }
}

// source line 967
unsafe extern "C" fn adreno_read_gpu_model_fuse(mut pdev: *mut platform_device) -> i32 {
    let mut cell: *mut nvmem_cell = nvmem_cell_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"gpu_model\0".as_ptr()) as *const u8));
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: i32 = (0 as i32);
    let mut len: u64 = 0 as u64;
    if __kforge_is_err(((cell) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cell) as *const core::ffi::c_void))) as i32);
    }
    buf = nvmem_cell_read(cell, (((&raw mut (len))) as *mut u64));
    nvmem_cell_put(cell);
    if __kforge_is_err(((buf) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((buf) as *const core::ffi::c_void))) as i32);
    }
    memcpy((((((&raw mut (val))) as *mut i32)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), { let mut __UNIQUE_ID_x__1010: u64 = len;
let mut __UNIQUE_ID_y__1011: u64 = (4u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__1010) < (__UNIQUE_ID_y__1011)) { __UNIQUE_ID_x__1010 } else { __UNIQUE_ID_y__1011 }) });
    kfree(((buf) as *const core::ffi::c_void));
    return val;
}

// source line 990
unsafe extern "C" fn adreno_get_gpu_model_node(mut pdev: *mut platform_device) -> *mut device_node {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut fuse_model: i32 = adreno_read_gpu_model_fuse(pdev);
    if ((fuse_model) < ((0 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    }
    node = of_find_node_by_name(((*(pdev)).dev).of_node, ((b"qcom,gpu-models\0".as_ptr()) as *const u8));
    if ((node) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    }
    {
        child = of_get_next_child(((node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((node) as *const device_node), child); child = __v; __v }; }
            if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            let mut model: u32 = 0 as u32;
            if (of_property_read_u32(((child) as *const device_node), ((b"qcom,gpu-model-id\0".as_ptr()) as *const u8), (((&raw mut (model))) as *mut u32))) != 0 {
                continue '__kf_loop_1;
            }
            if ((model) == (((fuse_model) as u32))) {
                of_node_put(node);
                return child;
            }
        }
    }
    of_node_put(node);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
}

// source line 1019
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_get_gpu_model(mut device: *mut kgsl_device) -> *const u8 {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut model: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    static mut gpu_model: [u8; 32] = [0 as u8; 32];
    '__lbl_done: {
        if (strlen((((((&raw mut (gpu_model))) as *mut u8)) as *const u8))) != 0 {
            return (((((&raw mut (gpu_model))) as *mut u8)) as *const u8);
        }
        node = adreno_get_gpu_model_node((*(device)).pdev);
        if (!(!(node).is_null())) {
            node = of_node_get(((*((*(device)).pdev)).dev).of_node);
        }
        ret = of_property_read_string(((node) as *const device_node), ((b"qcom,gpu-model\0".as_ptr()) as *const u8), (((&raw mut (model))) as *mut *const u8));
        of_node_put(node);
        if (!((ret) != 0)) {
            break '__lbl_done;
        }
        model = ((socinfo_get_partinfo_part_name((((1 as i32)) as u32))) as *const u8);
        if !(model).is_null() {
            break '__lbl_done;
        }
        scnprintf((((&raw mut (gpu_model))) as *mut u8), (32u64), ((b"Adreno%u%u%uv%u\0".as_ptr()) as *const u8), (({ {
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
(((((((*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).chipid) as u64)) & ((4278190080 as u64)))) >> (((24 as i32)) as u32)) } }) as u32), (({ {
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
(((((((*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).chipid) as u64)) & ((16711680 as u64)))) >> (((16 as i32)) as u32)) } }) as u32), (({ {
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
(((((((*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).chipid) as u64)) & ((65280 as u64)))) >> (((8 as i32)) as u32)) } }) as u32), (((({ {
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
(((((*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).chipid) as u64)) & ((255 as u64))) } }) as u32)).wrapping_add((((1 as i32)) as u32))));
        return (((((&raw mut (gpu_model))) as *mut u8)) as *const u8);
    } // label: done
    sized_strscpy((((&raw mut (gpu_model))) as *mut u8), model, (32 as u64));
    return (((((&raw mut (gpu_model))) as *mut u8)) as *const u8);
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 1056
unsafe extern "C" fn adreno_get_vk_device_id(mut device: *mut kgsl_device) -> u32 {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    static mut device_id: u32 = 0 as u32;
    let mut vk_id: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (device_id) != 0 {
        return device_id;
    }
    node = adreno_get_gpu_model_node((*(device)).pdev);
    if (!(!(node).is_null())) {
        node = of_node_get(((*((*(device)).pdev)).dev).of_node);
    }
    ret = of_property_read_u32(((node) as *const device_node), ((b"qcom,vk-device-id\0".as_ptr()) as *const u8), (((&raw mut (device_id))) as *mut u32));
    of_node_put(node);
    if (!((ret) != 0)) {
        return device_id;
    }
    vk_id = socinfo_get_partinfo_vulkan_id((((1 as i32)) as u32));
    device_id = (if (vk_id) != 0 { vk_id } else { (*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).chipid });
    return device_id;
}

// source line 1082
unsafe extern "C" fn adreno_probe_llcc(mut adreno_dev: *mut adreno_device, mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    (*(adreno_dev)).gpu_llc_slice = ((llcc_slice_getd((((12 as i32)) as u32))) as *mut core::ffi::c_void);
    ret = PTR_ERR_OR_ZERO((((*(adreno_dev)).gpu_llc_slice) as *const core::ffi::c_void));
    if (ret) != 0 {
        if ((ret) == (((517 as i32)).wrapping_neg())) {
            return ret;
        }
        if ((ret) != (((2 as i32)).wrapping_neg())) {
            { {
}
_dev_warn((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Unable to get the GPU LLC slice: %d\n\0".as_ptr()) as *const u8), ret);
 };
        }
    } else {
        (*(adreno_dev)).gpu_llc_slice_enable = ((1 as i32)) != 0;
    }
    (*(adreno_dev)).gpuhtw_llc_slice = ((llcc_slice_getd((((11 as i32)) as u32))) as *mut core::ffi::c_void);
    ret = PTR_ERR_OR_ZERO((((*(adreno_dev)).gpuhtw_llc_slice) as *const core::ffi::c_void));
    if (ret) != 0 {
        if ((ret) == (((517 as i32)).wrapping_neg())) {
            llcc_slice_putd((((*(adreno_dev)).gpu_llc_slice) as *mut llcc_slice_desc));
            return ret;
        }
        if ((ret) != (((2 as i32)).wrapping_neg())) {
            { {
}
_dev_warn((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Unable to get GPU HTW LLC slice: %d\n\0".as_ptr()) as *const u8), ret);
 };
        }
    } else {
        (*(adreno_dev)).gpuhtw_llc_slice_enable = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 1127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hfi_feature_to_string(mut feature: u32) -> *const u8 {
    match ((feature) as i128) {
        1 => '__kf_sw_1: {
            return ((b"HWSCHED\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"PREEMPTION\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"LM\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"IFPC\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"BCL\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"ACD\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"KPROF\0".as_ptr()) as *const u8);
        },
        17 => '__kf_sw_1: {
            return ((b"BAIL_OUT_TIMER\0".as_ptr()) as *const u8);
        },
        18 => '__kf_sw_1: {
            return ((b"GMU_STATS\0".as_ptr()) as *const u8);
        },
        21 => '__kf_sw_1: {
            return ((b"CLX\0".as_ptr()) as *const u8);
        },
        23 => '__kf_sw_1: {
            return ((b"LSR\0".as_ptr()) as *const u8);
        },
        24 => '__kf_sw_1: {
            return ((b"LPAC\0".as_ptr()) as *const u8);
        },
        25 => '__kf_sw_1: {
            return ((b"HW_FENCE\0".as_ptr()) as *const u8);
        },
        26 => '__kf_sw_1: {
            return ((b"PERF_NORETAIN\0".as_ptr()) as *const u8);
        },
        27 => '__kf_sw_1: {
            return ((b"DMS\0".as_ptr()) as *const u8);
        },
        29 => '__kf_sw_1: {
            return ((b"AQE\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b"unknown\0".as_ptr()) as *const u8);
}

// source line 1166
unsafe extern "C" fn adreno_regmap_op_preaccess(mut region: *mut kgsl_regmap_region) {
    let mut device: *mut kgsl_device = (((*(region)).r#priv) as *mut kgsl_device);
    if (((!((*(device)).snapshot_atomic))) && ((!((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0)))) {
        kgsl_pre_hwaccess(device);
    }
}

// source line 1185
unsafe extern "C" fn adreno_setup_device(mut adreno_dev: *mut adreno_device) {
    let mut i: u32 = 0 as u32;
    ((*(adreno_dev)).dev).name = ((b"kgsl-3d0\0".as_ptr()) as *const u8);
    ((*(adreno_dev)).dev).ftbl = (((&raw const (adreno_functable))) as *const kgsl_functable);
    init_completion((((&raw mut ((*(adreno_dev)).dev).hwaccess_gate)) as *mut completion));
    init_completion((((&raw mut ((*(adreno_dev)).dev).halt_gate)) as *mut completion));
    init_completion((((&raw mut (*(adreno_dev)).suspend_recovery_gate)) as *mut completion));
    complete_all((((&raw mut (*(adreno_dev)).suspend_recovery_gate)) as *mut completion));
    idr_init((((&raw mut ((*(adreno_dev)).dev).context_idr)) as *mut idr));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut ((*(adreno_dev)).dev).mutex)) as *mut mutex), ((b"&adreno_dev->dev.mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut ((*(adreno_dev)).dev).file_mutex)) as *mut mutex), ((b"&adreno_dev->dev.file_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex), ((b"&adreno_dev->fault_recovery_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(adreno_dev)).dcvs_tuning_mutex)) as *mut mutex), ((b"&adreno_dev->dcvs_tuning_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    INIT_LIST_HEAD((((&raw mut ((*(adreno_dev)).dev).globals)) as *mut list_head));
    (*(adreno_dev)).ft_policy = (194 as u64);
    (*(adreno_dev)).long_ib_detect = ((1 as i32)) != 0;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(adreno_dev)).input_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(adreno_dev)).input_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(adreno_dev)).input_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(adreno_dev)).input_work)) as *mut work_struct))).func = Some(adreno_input_work);
        }
    }
    INIT_LIST_HEAD((((&raw mut (*(adreno_dev)).active_list)) as *mut list_head));
    {
        spinlock_check((((&raw mut (*(adreno_dev)).active_list_lock)) as *mut spinlock));
        (*((((&raw mut (*(adreno_dev)).active_list_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        (*((((&raw mut (*(adreno_dev)).fault_stats_lock)) as *mut rwlock))) = { let mut __init: rwlock = core::mem::zeroed();
__init.raw_lock.cnts.counter = (0 as i32);
__init.raw_lock.wait_lock.val.counter = (0 as i32);
__init };
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            let mut rb: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset((i) as isize))) as *mut adreno_ringbuffer);
            INIT_LIST_HEAD((((&raw mut ((*(rb)).events).group)) as *mut list_head));
        }
    }
    if ((*((*(adreno_dev)).gpucore)).uche_gmem_alignment) != 0 {
        (*(adreno_dev)).uche_gmem_base = (((((*((*(adreno_dev)).gpucore)).gmem_size).wrapping_add((((((*((*(adreno_dev)).gpucore)).uche_gmem_alignment) as u64)).wrapping_sub((((1 as i32)) as u64)))))) & ((!((((((*((*(adreno_dev)).gpucore)).uche_gmem_alignment) as u64)).wrapping_sub((((1 as i32)) as u64)))))));
    }
}

// source line 1246
unsafe extern "C" fn adreno_irq_setup(mut pdev: *mut platform_device, mut adreno_dev: *mut adreno_device) -> i32 {
    if (!(((*(adreno_dev)).irq_mask) != 0)) {
        return (0 as i32);
    }
    return kgsl_request_irq(pdev, ((b"kgsl_3d0_irq\0".as_ptr()) as *const u8), Some(adreno_irq_handler), (((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device)) as *mut core::ffi::c_void));
}

// source line 1255
unsafe extern "C" fn adreno_pm_notifier(mut nb: *mut notifier_block, mut event: u64, mut unused: *mut core::ffi::c_void) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((14408 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut ((*(adreno_dev)).dev).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut pd: *mut generic_pm_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut generic_pm_domain);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if ((((event) != ((((3 as i32)) as u64)))) && (((event) != ((((4 as i32)) as u64))))) {
        return (0 as i32);
    }
    if !((*(pwr)).gx_pd).is_null() {
        pd = { {
}
((((((((*((*(pwr)).gx_pd)).pm_domain) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((824 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut generic_pm_domain) };
        if ((*(pd)).prepared_count) != 0 {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_pm_notifier\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"unexpected gx pd prepared_count:%d event:%lu\n\0".as_ptr()) as *const u8), (*(pd)).prepared_count, event);
 };
                }
            }
            return (32770 as i32);
        }
    }
    if !((*(pwr)).gmu_cx_pd).is_null() {
        pd = { {
}
((((((((*((*(pwr)).gmu_cx_pd)).pm_domain) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((824 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut generic_pm_domain) };
        if ((*(pd)).prepared_count) != 0 {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_pm_notifier\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"unexpected cx pd prepared_count:%d event:%lu\n\0".as_ptr()) as *const u8), (*(pd)).prepared_count, event);
 };
                }
            }
            return (32770 as i32);
        }
    }
    if ((event) == ((((3 as i32)) as u64))) {
        if (adreno_gpu_fault(adreno_dev)) != 0 {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"adreno_pm_notifier\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"cancelling suspend because of fault\n\0".as_ptr()) as *const u8));
 };
                }
            }
            complete_all((((&raw mut (*(adreno_dev)).suspend_recovery_gate)) as *mut completion));
            adreno_scheduler_queue(adreno_dev);
            return (32770 as i32);
        }
        reinit_completion((((&raw mut (*(adreno_dev)).suspend_recovery_gate)) as *mut completion));
        return (0 as i32);
    }
    if ((event) == ((((4 as i32)) as u64))) {
        complete_all((((&raw mut (*(adreno_dev)).suspend_recovery_gate)) as *mut completion));
        adreno_scheduler_queue(adreno_dev);
    }
    return (0 as i32);
}

// source line 1322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_device_probe(mut pdev: *mut platform_device, mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut r#priv: u32 = 0 as u32;
    let mut status: i32 = 0 as i32;
    let mut size: u32 = 0 as u32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_err_bus_close: {
            '__lbl_err_remove_llcc: {
                '__lbl_err_unbind: {
                    device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                    dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    r#priv = (0 as u32);
                    { {
}
_printk(((b"\x016boot_kpi: M - DRIVER GPU Init\0".as_ptr()) as *const u8)) };
                    adreno_setup_device(adreno_dev);
                    dev_set_drvdata(dev, ((device) as *mut core::ffi::c_void));
                    (*(device)).pdev = pdev;
                    adreno_update_soc_hw_revision_quirks(adreno_dev, pdev);
                    status = adreno_read_speed_bin(pdev);
                    if ((status) < ((0 as i32))) {
                        break '__lbl_err;
                    }
                    (*(device)).speed_bin = ((status) as u32);
                    adreno_read_soc_code(device);
                    status = adreno_of_get_power(adreno_dev, pdev);
                    if (status) != 0 {
                        break '__lbl_err;
                    }
                    status = kgsl_bus_init(device, pdev);
                    if (status) != 0 {
                        break '__lbl_err;
                    }
                    status = kgsl_regmap_init(pdev, (((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), ((b"kgsl_3d0_reg_memory\0".as_ptr()) as *const u8), (((&raw const (adreno_regmap_ops))) as *const kgsl_regmap_ops), ((device) as *mut core::ffi::c_void));
                    if (status) != 0 {
                        break '__lbl_err_bus_close;
                    }
                    if adreno_support_64bit(adreno_dev) {
                        kgsl_mmu_set_feature(device, (0 as u32));
                    }
                    if (((*((*(adreno_dev)).gpucore)).gpurev) >= ((((600 as i32)) as u32))) {
                        kgsl_mmu_set_feature(device, (((5 as i32)) as u32));
                    }
                    if ((((*((*(adreno_dev)).gpucore)).features) & ((128 as u64)))) != 0 {
                        kgsl_mmu_set_feature(device, (((3 as i32)) as u32));
                    }
                    if (!((adreno_is_a650(adreno_dev)) != 0)) {
                        kgsl_mmu_set_feature(device, (((7 as i32)) as u32));
                    }
                    if adreno_preemption_enable {
                        (*(adreno_dev)).preempt_override = ((1 as i32)) != 0;
                    }
                    ((*(device)).pwrctrl).bus_width = (*((*(adreno_dev)).gpucore)).bus_width;
                    ((*(device)).mmu).secured = ((((1 as i32)) != 0) && (((((*((*(adreno_dev)).gpucore)).features) & ((2 as u64)))) != 0));
                    status = adreno_probe_llcc(adreno_dev, pdev);
                    if (status) != 0 {
                        break '__lbl_err_bus_close;
                    }
                    if (!(IS_ERR_OR_NULL((((*(adreno_dev)).gpuhtw_llc_slice) as *const core::ffi::c_void)))) {
                        kgsl_mmu_set_feature(device, (((4 as i32)) as u32));
                    }
                    if (((((adreno_is_a5xx(adreno_dev)) != 0) || ((adreno_is_a6xx(adreno_dev)) != 0))) || ((((((adreno_is_gen7(adreno_dev)) != 0) && ((!((adreno_is_gen7_9_x(adreno_dev)) != 0))))) && ((!((adreno_is_gen7_14_0_family(adreno_dev)) != 0)))))) {
                        kgsl_mmu_set_feature(device, (((9 as i32)) as u32));
                    }
                    status = component_bind_all(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if (status) != 0 {
                        break '__lbl_err_remove_llcc;
                    }
                    status = adreno_irq_setup(pdev, adreno_dev);
                    if ((status) < ((0 as i32))) {
                        break '__lbl_err_unbind;
                    }
                    ((*(device)).pwrctrl).interrupt_num = status;
                    (*(device)).freq_limiter_intr_num = kgsl_request_irq_optional(pdev, ((b"freq_limiter_irq\0".as_ptr()) as *const u8), Some(adreno_freq_limiter_irq_handler), ((device) as *mut core::ffi::c_void));
                    (*(device)).freq_limiter_irq_clear = devm_reset_control_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"freq_limiter_irq_clear\0".as_ptr()) as *const u8));
                    status = kgsl_device_platform_probe(device);
                    if (status) != 0 {
                        break '__lbl_err_unbind;
                    }
                    adreno_fence_trace_array_init(device);
                    kgsl_regmap_add_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), pdev, ((b"cx_dbgc\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_regmap_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    kgsl_regmap_add_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), pdev, ((b"cx_misc\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_regmap_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    kgsl_regmap_add_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), pdev, ((b"isense_cntl\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_regmap_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    if ((((*((*(adreno_dev)).gpucore)).features) & ((2048 as u64)))) != 0 {
                        { let __old = r#priv; let __nv = (__old | ((((64 as u64)) as u32))); r#priv = __nv; __nv };
                    }
                    (*(device)).memstore = kgsl_allocate_global(device, (((((32768 as u64)) as i32)) as u64), (0 as u32), (0 as u64), r#priv, ((b"memstore\0".as_ptr()) as *const u8));
                    status = PTR_ERR_OR_ZERO((((*(device)).memstore) as *const core::ffi::c_void));
                    if (status) != 0 {
                        trace_array_put((*(device)).fence_trace_array);
                        kgsl_device_platform_remove(device);
                        break '__lbl_err_unbind;
                    }
                    size = (*((*(adreno_dev)).gpucore)).snapshot_size;
                    if ({ let mut __ret_warn_on: i32 = (((!((!((!((size) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"The snapshot size was not specified in the gpucore\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_75();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
                        size = (((1048576 as i32)) as u32);
                    }
                    kgsl_device_snapshot_probe(device, size);
                    adreno_debugfs_init(adreno_dev);
                    adreno_profile_init(adreno_dev);
                    (*(adreno_dev)).perfcounter = ((0 as i32)) != 0;
                    adreno_sysfs_init(adreno_dev);
                    kgsl_pwrscale_init(device, pdev, ((b"msm-adreno-tz\0".as_ptr()) as *const u8));
                    if ((((*((*(adreno_dev)).gpucore)).features) & ((8192 as u64)))) != 0 {
                        (*(device)).l3_vote = ((1 as i32)) != 0;
                    }
                    if (!(of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,disable-wake-on-touch\0".as_ptr()) as *const u8)))) {
                        (adreno_input_handler).private = ((device) as *mut core::ffi::c_void);
                        if (input_register_handler((((&raw mut (adreno_input_handler))) as *mut input_handler))) != 0 {
                            (adreno_input_handler).private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unable to register the input handler\n\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    if ((!(((*(device)).pwrctrl).gx_pd).is_null()) || (!(((*(device)).pwrctrl).gmu_cx_pd).is_null())) {
                        ((*(adreno_dev)).pm_nb).notifier_call = Some(adreno_pm_notifier);
                        register_pm_notifier((((&raw mut (*(adreno_dev)).pm_nb)) as *mut notifier_block));
                    }
                    kgsl_qcom_va_md_register(device);
                    { {
}
_printk(((b"\x016boot_kpi: M - DRIVER GPU Ready\0".as_ptr()) as *const u8)) };
                    return (0 as i32);
                } // label: err_unbind
                component_unbind_all(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: err_remove_llcc
            if (!(IS_ERR_OR_NULL((((*(adreno_dev)).gpu_llc_slice) as *const core::ffi::c_void)))) {
                llcc_slice_putd((((*(adreno_dev)).gpu_llc_slice) as *mut llcc_slice_desc));
            }
            if (!(IS_ERR_OR_NULL((((*(adreno_dev)).gpuhtw_llc_slice) as *const core::ffi::c_void)))) {
                llcc_slice_putd((((*(adreno_dev)).gpuhtw_llc_slice) as *mut llcc_slice_desc));
            }
        } // label: err_bus_close
        kgsl_bus_close(device);
    } // label: err
    (*(device)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    dev_err_probe((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), status, ((b"adreno device probe failed\n\0".as_ptr()) as *const u8));
    return status;
    0 as i32
}

// source line 1544
unsafe extern "C" fn adreno_bind(mut dev: *mut device) -> i32 {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut gpucore: *const adreno_gpu_core = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpu_core);
    let mut ret: i32 = 0 as i32;
    let mut chipid: u32 = 0 as u32;
    gpucore = adreno_identify_gpu(pdev, (((&raw mut (chipid))) as *mut u32));
    if __kforge_is_err(((gpucore) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((gpucore) as *const core::ffi::c_void))) as i32);
    }
    ret = (((*((*(gpucore)).gpudev)).probe).unwrap_unchecked())(pdev, chipid, gpucore);
    if (!((ret) != 0)) {
        let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
        (*(device)).pdev_loaded = ((1 as i32)) != 0;
        srcu_init_notifier_head((((&raw mut (*(device)).nh)) as *mut srcu_notifier_head));
    } else {
        adreno_unbind(dev);
    }
    return ret;
}

// source line 1573
unsafe extern "C" fn adreno_unbind(mut dev: *mut device) {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    if (!(!(device).is_null())) {
        return;
    }
    if (!(!((*(device)).pdev).is_null())) {
        return;
    }
    if (*(device)).pdev_loaded {
        cleanup_srcu_struct((((&raw mut (*((((&raw mut (*(device)).nh)) as *mut srcu_notifier_head))).srcu)) as *mut srcu_struct));
        (*(device)).pdev_loaded = ((0 as i32)) != 0;
    }
    adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    trace_array_put((*(device)).fence_trace_array);
    if ((((match ((*(gpudev)).remove) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
        (((*(gpudev)).remove).unwrap_unchecked())(adreno_dev);
    }
    if !((adreno_input_handler).private).is_null() {
        input_unregister_handler((((&raw mut (adreno_input_handler))) as *mut input_handler));
    }
    kgsl_qcom_va_md_unregister(device);
    adreno_coresight_remove(adreno_dev);
    adreno_profile_close(adreno_dev);
    if (!(IS_ERR_OR_NULL((((*(adreno_dev)).gpu_llc_slice) as *const core::ffi::c_void)))) {
        llcc_slice_putd((((*(adreno_dev)).gpu_llc_slice) as *mut llcc_slice_desc));
    }
    if (!(IS_ERR_OR_NULL((((*(adreno_dev)).gpuhtw_llc_slice) as *const core::ffi::c_void)))) {
        llcc_slice_putd((((*(adreno_dev)).gpuhtw_llc_slice) as *mut llcc_slice_desc));
    }
    kgsl_pwrscale_close(device);
    if ((!((*(adreno_dev)).dispatch_ops).is_null()) && (((*((*(adreno_dev)).dispatch_ops)).close).is_some())) {
        (((*((*(adreno_dev)).dispatch_ops)).close).unwrap_unchecked())(adreno_dev);
    }
    kgsl_device_platform_remove(device);
    component_unbind_all(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    kgsl_bus_close(device);
    (*(device)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    if (((*(device)).num_l3_pwrlevels) != ((0 as u32))) {
        qcom_dcvs_unregister_voter(((b"kgsl-l3\0".as_ptr()) as *const u8), (((2 as i32)) as u32), (0 as u32));
    }
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    clear_bit((((2 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
}

// source line 1636
unsafe extern "C" fn adreno_resume(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (((*(device)).state) == ((((16 as i32)) as u32))) {
        adreno_put_gpu_halt(adreno_dev);
        kgsl_pwrctrl_change_state(device, (128 as i32));
    } else {
        if (((*(device)).state) != ((((1 as i32)) as u32))) {
            if (((*(device)).state) == ((((2 as i32)) as u32))) {
                adreno_idle(device);
            }
            kgsl_pwrctrl_change_state(device, (128 as i32));
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"resume invoked without a suspend\n\0".as_ptr()) as *const u8));
 };
        }
    }
}

// source line 1656
unsafe extern "C" fn adreno_pm_resume(mut dev: *mut device) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut ops: *const adreno_power_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_power_ops);
    if (!(!(device).is_null())) {
        return (0 as i32);
    }
    adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    ops = (*((*((*(adreno_dev)).gpucore)).gpudev)).power_ops;
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    (((*(ops)).pm_resume).unwrap_unchecked())(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kgsl_reclaim_start();
    return (0 as i32);
}

// source line 1690
unsafe extern "C" fn adreno_suspend(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: i32 = kgsl_pwrctrl_change_state(device, (16 as i32));
    if (((!((status) != 0))) && ((((*(device)).state) == ((((16 as i32)) as u32))))) {
        adreno_get_gpu_halt(adreno_dev);
    }
    return status;
}

// source line 1701
unsafe extern "C" fn adreno_pm_suspend(mut dev: *mut device) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut ops: *const adreno_power_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_power_ops);
    let mut status: i32 = 0 as i32;
    if (!(!(device).is_null())) {
        return (0 as i32);
    }
    adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    ops = (*((*((*(adreno_dev)).gpucore)).gpudev)).power_ops;
    if (!((mutex_trylock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex))) != 0)) {
        return ((35 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    status = (((*(ops)).pm_suspend).unwrap_unchecked())(adreno_dev);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    mutex_unlock((((&raw mut (*(adreno_dev)).fault_recovery_mutex)) as *mut mutex));
    if (status) != 0 {
        return status;
    }
    clear_bit((((17 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    kgsl_reclaim_close();
    kthread_flush_worker((*(device)).events_worker);
    { let mut _wq: *mut workqueue_struct = (kgsl_driver).lockless_workqueue;
__flush_workqueue(_wq);
 };
    return status;
}

// source line 1745
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_create_profile_buffer(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut r#priv: u32 = (0 as u32);
    if ((((*((*(adreno_dev)).gpucore)).features) & ((2048 as u64)))) != 0 {
        r#priv = (((64 as u64)) as u32);
    }
    adreno_allocate_global(device, (((&raw mut (*(adreno_dev)).profile_buffer)) as *mut *mut kgsl_memdesc), (4096 as u64), (0 as u32), (0 as u64), r#priv, ((b"alwayson\0".as_ptr()) as *const u8));
    (*(adreno_dev)).profile_index = (0 as u32);
    if (!(__kforge_is_err((((*(adreno_dev)).profile_buffer) as *const core::ffi::c_void)))) {
        set_bit((((7 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    }
}

// source line 1763
unsafe extern "C" fn adreno_init(mut device: *mut kgsl_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut ret: i32 = kgsl_pwrctrl_change_state(device, (1 as i32));
    if (ret) != 0 {
        return ret;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    ret = (((*(gpudev)).init).unwrap_unchecked())(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    set_bit((((2 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 1789
unsafe extern "C" fn gdscs_left_on(mut device: *mut kgsl_device) -> bool {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if gmu_core_gpmu_isenabled(device) {
        return ((0 as i32)) != 0;
    }
    if !((*(pwr)).cx_regulator).is_null() {
        return (regulator_is_enabled((*(pwr)).cx_regulator)) != 0;
    }
    if !((*(pwr)).gx_regulator).is_null() {
        return (regulator_is_enabled((*(pwr)).gx_regulator)) != 0;
    }
    if !((*(pwr)).gmu_cx_pd).is_null() {
        return kgsl_genpd_is_enabled((*(pwr)).gmu_cx_pd);
    }
    if !((*(pwr)).gx_pd).is_null() {
        return kgsl_genpd_is_enabled((*(pwr)).gx_pd);
    }
    return ((0 as i32)) != 0;
}

// source line 1811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_set_active_ctxs_null(mut adreno_dev: *mut adreno_device) {
    let mut i: i32 = 0 as i32;
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            if !((*(rb)).drawctxt_active).is_null() {
                kgsl_context_put((((&raw mut (*((*(rb)).drawctxt_active)).base)) as *mut kgsl_context));
            }
            (*(rb)).drawctxt_active = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
            kgsl_sharedmem_writel((((*(device)).scratch) as *const kgsl_memdesc), (((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((12 as u64))), (0 as u32));
        }
    }
}

// source line 1828
unsafe extern "C" fn adreno_open(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
        memset((*((*(device)).memstore)).hostptr, (0 as i32), (*((*(device)).memstore)).size);
        ret = adreno_init(device);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = adreno_start(device, (0 as i32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        complete_all((((&raw mut (*(device)).hwaccess_gate)) as *mut completion));
        kgsl_pwrctrl_change_state(device, (2 as i32));
        adreno_active_count_put(adreno_dev);
        return (0 as i32);
    } // label: err
    kgsl_pwrctrl_change_state(device, (1 as i32));
    atomic_dec((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
    return ret;
    0 as i32
}

// source line 1862
unsafe extern "C" fn adreno_first_open(mut device: *mut kgsl_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ops: *const adreno_power_ops = (*((*((*(adreno_dev)).gpucore)).gpudev)).power_ops;
    if (!((*(device)).pdev_loaded)) {
        return ((19 as i32)).wrapping_neg();
    }
    return (((*(ops)).first_open).unwrap_unchecked())(adreno_dev);
}

// source line 1873
unsafe extern "C" fn adreno_close(mut adreno_dev: *mut adreno_device) -> i32 {
    return kgsl_pwrctrl_change_state((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (1 as i32));
}

// source line 1879
unsafe extern "C" fn adreno_last_close(mut device: *mut kgsl_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ops: *const adreno_power_ops = (*((*((*(adreno_dev)).gpucore)).gpudev)).power_ops;
    if (kgsl_active_count_wait(device, (0 as i32), (((300 as i32)) as u64))) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Waiting for the active count to become 0\n\0".as_ptr()) as *const u8));
 };
        '__kf_loop_1: while (kgsl_active_count_wait(device, (0 as i32), (((300 as i32)) as u64))) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Still waiting for the active count\n\0".as_ptr()) as *const u8));
 };
        }
    }
    return (((*(ops)).last_close).unwrap_unchecked())(adreno_dev);
}

// source line 1900
unsafe extern "C" fn adreno_pwrctrl_active_count_get(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = (0 as i32);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_76();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32)))) && ((((*(device)).state) != ((((2 as i32)) as u32))))) {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        wait_for_completion((((&raw mut (*(device)).hwaccess_gate)) as *mut completion));
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        ((*(device)).pwrctrl).superfast = ((1 as i32)) != 0;
        ret = kgsl_pwrctrl_change_state(device, (2 as i32));
    }
    if ((ret) == ((0 as i32))) {
        atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
    }
    trace_kgsl_active_count(device, ((core::ptr::null_mut::<core::ffi::c_void>()) as u64));
    return ret;
}

// source line 1923
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_active_count_put(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_77();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Unbalanced get/put calls to KGSL active count\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_78();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if atomic_dec_and_test((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) {
        kgsl_pwrscale_update_stats(device);
        kgsl_pwrscale_update(device);
        kgsl_start_idle_timer(device);
    }
    trace_kgsl_active_count(device, ((core::ptr::null_mut::<core::ffi::c_void>()) as u64));
    __wake_up((((&raw mut (*(device)).active_cnt_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_active_count_get(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ops: *const adreno_power_ops = (*((*((*(adreno_dev)).gpucore)).gpudev)).power_ops;
    return (((*(ops)).active_count_get).unwrap_unchecked())(adreno_dev);
}

// source line 1954
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_get_bus_counters(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = (0 as i32);
    if (!(((*(device)).pwrctrl).bus_control)) {
        return;
    }
    { let __old = ret; let __nv = (__old | (adreno_perfcounter_kernel_get(adreno_dev, (14 as i32), (0 as i32), (((&raw mut (*(adreno_dev)).starved_ram_lo)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))); ret = __nv; __nv };
    if (((((adreno_is_gen8(adreno_dev)) != 0) || ((adreno_is_gen7(adreno_dev)) != 0))) || ((((adreno_is_a6xx(adreno_dev)) != 0) && ((!((adreno_is_a630(adreno_dev)) != 0)))))) {
        { let __old = ret; let __nv = (__old | (adreno_perfcounter_kernel_get(adreno_dev, (14 as i32), (1 as i32), (((&raw mut (*(adreno_dev)).starved_ram_lo_ch1)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))); ret = __nv; __nv };
        { let __old = ret; let __nv = (__old | (adreno_perfcounter_kernel_get(adreno_dev, (13 as i32), (34 as i32), (((&raw mut (*(adreno_dev)).ram_cycles_lo)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))); ret = __nv; __nv };
        { let __old = ret; let __nv = (__old | (adreno_perfcounter_kernel_get(adreno_dev, (13 as i32), (35 as i32), (((&raw mut (*(adreno_dev)).ram_cycles_lo_ch1_read)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))); ret = __nv; __nv };
        { let __old = ret; let __nv = (__old | (adreno_perfcounter_kernel_get(adreno_dev, (13 as i32), (46 as i32), (((&raw mut (*(adreno_dev)).ram_cycles_lo_ch0_write)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))); ret = __nv; __nv };
        { let __old = ret; let __nv = (__old | (adreno_perfcounter_kernel_get(adreno_dev, (13 as i32), (47 as i32), (((&raw mut (*(adreno_dev)).ram_cycles_lo_ch1_write)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))); ret = __nv; __nv };
    } else {
        { let __old = ret; let __nv = (__old | (adreno_perfcounter_kernel_get(adreno_dev, (13 as i32), (85 as i32), (((&raw mut (*(adreno_dev)).ram_cycles_lo)) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))); ret = __nv; __nv };
    }
    if (ret) != 0 {
        { {
}
_dev_err((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).dev) as *const device), ((b"Unable to get perf counters for bus DCVS\n\0".as_ptr()) as *const u8));
 };
    }
}

// source line 2008
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_get_ahb_timeout_val(mut adreno_dev: *mut adreno_device, mut noc_timeout_us: u32) -> u32 {
    let mut cycles: u64 = 0 as u64;
    let mut hub_clk_freq: u64 = (*(adreno_dev)).gmu_hub_clk_freq;
    let mut timeout_val: u32 = 0 as u32;
    if (!((noc_timeout_us) != 0)) {
        return (0 as u32);
    }
    { let mut __base: u32 = (((1000000 as u64)) as u32);
let mut __rem: u32 = (({ let __a: u64 = hub_clk_freq; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
hub_clk_freq = { let __a: u64 = hub_clk_freq; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    cycles = ((hub_clk_freq).wrapping_mul(((noc_timeout_us) as u64)));
    if is_power_of_2(cycles) {
        { let __old = cycles; let __nv = __old.wrapping_sub((((1 as i32)) as u64)); cycles = __nv; __nv };
    }
    timeout_val = ((__ilog2_u64(cycles)) as u32);
    if ((((((timeout_val) as u64)) > ((31 as u64)))) || ((((((((1000 as i32)) as u64)).wrapping_mul(hub_clk_freq))) > ((((((1 as i32)) << ((timeout_val) as u32))) as u64))))) {
        { {
}
_dev_warn(((((*(adreno_dev)).dev).dev) as *const device), ((b"Invalid AHB timeout_val %u\n\0".as_ptr()) as *const u8), timeout_val);
 };
        return (0 as u32);
    }
    return ((timeout_val).wrapping_sub((((1 as i32)) as u32)));
}

// source line 2054
unsafe extern "C" fn _adreno_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gpudev: *const adreno_gpudev = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gpudev);
    let mut status: i32 = 0 as i32;
    let mut state: u32 = 0 as u32;
    let mut gdsc_left_on: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_error_pwr_off: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
        state = (*(device)).state;
        { let mut __ret_warn_on: i32 = (((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_79();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        gdsc_left_on = gdscs_left_on(device);
        adreno_clear_gpu_fault(adreno_dev);
        status = kgsl_pwrctrl_change_state(device, (32 as i32));
        if (status) != 0 {
            break '__lbl_error_pwr_off;
        }
        adreno_set_active_ctxs_null(adreno_dev);
        set_bit((0 as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
        memset((((((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data)) as *mut core::ffi::c_void), (0 as i32), (52u64));
        if gdsc_left_on {
            _soft_reset(adreno_dev);
        }
        status = (((*(gpudev)).start).unwrap_unchecked())(adreno_dev);
        if (status) != 0 {
            break '__lbl_error_pwr_off;
        }
        adreno_coresight_start(adreno_dev);
        adreno_irqctrl(adreno_dev, (1 as i32));
        adreno_perfcounter_start(adreno_dev);
        kgsl_mmu_clear_fsr((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu));
        status = (((*(gpudev)).rb_start).unwrap_unchecked())(adreno_dev);
        if (status) != 0 {
            break '__lbl_error_pwr_off;
        }
        if !((*(device)).snapshot).is_null() {
            (*((*(device)).snapshot)).recovered = ((1 as i32)) != 0;
        }
        adreno_dispatcher_start(device);
        { let __lp = ((&raw mut (*(device)).reset_counter)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        set_bit((((5 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
        ((*(device)).pwrscale).devfreq_enabled = ((1 as i32)) != 0;
        return (0 as i32);
    } // label: error_pwr_off
    kgsl_pwrctrl_change_state(device, ((state) as i32));
    return status;
    0 as i32
}

// source line 2154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_start(mut device: *mut kgsl_device, mut priority: i32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut nice: i32 = task_nice(((get_current()) as *const task_struct));
    let mut ret: i32 = 0 as i32;
    if (((priority) != 0) && (((adreno_wake_nice) < (nice)))) {
        set_user_nice(get_current(), ((adreno_wake_nice) as i64));
    }
    ret = _adreno_start(adreno_dev);
    if (priority) != 0 {
        set_user_nice(get_current(), ((nice) as i64));
    }
    return ret;
}

// source line 2171
unsafe extern "C" fn adreno_stop(mut device: *mut kgsl_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut error: i32 = (0 as i32);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    kgsl_pwrscale_update_stats(device);
    adreno_irqctrl(adreno_dev, (0 as i32));
    adreno_coresight_stop(adreno_dev);
    adreno_perfcounter_save(adreno_dev);
    if ((*(gpudev)).clear_pending_transactions).is_some() {
        (((*(gpudev)).clear_pending_transactions).unwrap_unchecked())(adreno_dev);
    }
    adreno_dispatcher_stop(adreno_dev);
    adreno_ringbuffer_stop(adreno_dev);
    adreno_llcc_slice_deactivate(adreno_dev);
    adreno_set_active_ctxs_null(adreno_dev);
    clear_bit((((5 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    return error;
}

// source line 2215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_reset(mut device: *mut kgsl_device, mut fault: i32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    if ((*(gpudev)).reset).is_some() {
        return (((*(gpudev)).reset).unwrap_unchecked())(adreno_dev);
    }
    if (!((((((fault) as u64)) & ((8 as u64)))) != 0)) {
        ret = adreno_soft_reset(device);
    }
    if (ret) != 0 {
        kgsl_pwrctrl_change_state(device, (1 as i32));
        clear_bit((((5 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
        ret = adreno_start(device, (0 as i32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((ret) != 0) && (((i) < ((4 as i32)))))) { break '__kf_loop_1; }
                msleep((((20 as i32)) as u32));
                ret = adreno_start(device, (0 as i32));
            }
        }
        if (ret) != 0 {
            return ret;
        }
        if ((i) != ((0 as i32))) {
            { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"Device hard reset tried %d tries\n\0".as_ptr()) as *const u8), i);
 };
        }
    }
    if (atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        kgsl_pwrctrl_change_state(device, (2 as i32));
    }
    return ret;
}

// source line 2266
unsafe extern "C" fn copy_prop(mut param: *mut kgsl_device_getproperty, mut src: *mut core::ffi::c_void, mut size: u64) -> i32 {
    if (copy_to_user((*(param)).value, ((src) as *const core::ffi::c_void), (({ let mut __UNIQUE_ID_x__1033: u32 = ((size) as u32);
let mut __UNIQUE_ID_y__1034: u32 = (((*(param)).sizebytes) as u32);
(if ((__UNIQUE_ID_x__1033) < (__UNIQUE_ID_y__1034)) { __UNIQUE_ID_x__1033 } else { __UNIQUE_ID_y__1034 }) }) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2276
unsafe extern "C" fn adreno_prop_device_info(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut devinfo: kgsl_devinfo = { let mut __init: kgsl_devinfo = core::mem::zeroed();
__init.device_id = (((*(device)).id).wrapping_add((((1 as i32)) as u32)));
__init.chip_id = (*(adreno_dev)).chipid;
__init.mmu_enabled = ((kgsl_mmu_has_feature(device, (((1 as i32)) as u32))) as u32);
__init.gmem_gpubaseaddr = (0 as u64);
__init.gmem_sizebytes = (*((*(adreno_dev)).gpucore)).gmem_size;
__init };
    return copy_prop(param, (((((&raw mut (devinfo))) as *mut kgsl_devinfo)) as *mut core::ffi::c_void), (40u64));
}

// source line 2291
unsafe extern "C" fn adreno_prop_gpu_model(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut model: kgsl_gpu_model = { let mut __init: kgsl_gpu_model = core::mem::zeroed();
__init };
    sized_strscpy((((&raw mut (model).gpu_model)) as *mut u8), adreno_get_gpu_model(device), (32 as u64));
    return copy_prop(param, (((((&raw mut (model))) as *mut kgsl_gpu_model)) as *mut core::ffi::c_void), (32u64));
}

// source line 2302
unsafe extern "C" fn adreno_prop_device_shadow(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut shadowprop: kgsl_shadowprop = { let mut __init: kgsl_shadowprop = core::mem::zeroed();
__init.gpuaddr = (0 as u64);
__init };
    if !((*((*(device)).memstore)).hostptr).is_null() {
        (shadowprop).gpuaddr = (4026527744 as u64);
        (shadowprop).size = (*((*(device)).memstore)).size;
        (shadowprop).flags = (((516 as i32)) as u32);
    }
    return copy_prop(param, (((((&raw mut (shadowprop))) as *mut kgsl_shadowprop)) as *mut core::ffi::c_void), (24u64));
}

// source line 2319
unsafe extern "C" fn adreno_prop_device_qdss_stm(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut qdssprop: kgsl_qdss_stm_prop = { let mut __init: kgsl_qdss_stm_prop = core::mem::zeroed();
__init.gpuaddr = (0 as u64);
__init };
    if (!(IS_ERR_OR_NULL((((*(device)).qdss_desc) as *const core::ffi::c_void)))) {
        (qdssprop).gpuaddr = (*((*(device)).qdss_desc)).gpuaddr;
        (qdssprop).size = (*((*(device)).qdss_desc)).size;
    }
    return copy_prop(param, (((((&raw mut (qdssprop))) as *mut kgsl_qdss_stm_prop)) as *mut core::ffi::c_void), (16u64));
}

// source line 2332
unsafe extern "C" fn adreno_prop_device_qtimer(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut qtimerprop: kgsl_qtimer_prop = { let mut __init: kgsl_qtimer_prop = core::mem::zeroed();
__init.gpuaddr = (0 as u64);
__init };
    if (!(IS_ERR_OR_NULL((((*(device)).qtimer_desc) as *const core::ffi::c_void)))) {
        (qtimerprop).gpuaddr = (*((*(device)).qtimer_desc)).gpuaddr;
        (qtimerprop).size = (*((*(device)).qtimer_desc)).size;
    }
    return copy_prop(param, (((((&raw mut (qtimerprop))) as *mut kgsl_qtimer_prop)) as *mut core::ffi::c_void), (16u64));
}

// source line 2345
unsafe extern "C" fn adreno_prop_s32(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut val: i32 = (0 as i32);
    if (((*(param)).r#type) == ((((6 as i32)) as u32))) {
        val = ((kgsl_mmu_has_feature(device, (((1 as i32)) as u32))) as i32);
    } else {
        if (((*(param)).r#type) == ((((7 as i32)) as u32))) {
            val = (1 as i32);
        }
    }
    return copy_prop(param, (((((&raw mut (val))) as *mut i32)) as *mut core::ffi::c_void), (4u64));
}

// source line 2358
unsafe extern "C" fn adreno_prop_uche_gmem_addr(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    return copy_prop(param, (((((&raw mut (*(adreno_dev)).uche_gmem_base)) as *mut u64)) as *mut core::ffi::c_void), (8u64));
}

// source line 2367
unsafe extern "C" fn adreno_prop_ucode_version(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ucode: kgsl_ucode_version = { let mut __init: kgsl_ucode_version = core::mem::zeroed();
__init.pfp = ((*((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))).version;
__init.pm4 = ((*((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((1 as i32)) as isize))).version;
__init };
    return copy_prop(param, (((((&raw mut (ucode))) as *mut kgsl_ucode_version)) as *mut core::ffi::c_void), (8u64));
}

// source line 2379
unsafe extern "C" fn adreno_prop_gaming_bin(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut len: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut cell: *mut nvmem_cell = nvmem_cell_get((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((b"gaming_bin\0".as_ptr()) as *const u8));
    if __kforge_is_err(((cell) as *const core::ffi::c_void)) {
        return ((22 as i32)).wrapping_neg();
    }
    buf = nvmem_cell_read(cell, (((&raw mut (len))) as *mut u64));
    nvmem_cell_put(cell);
    if (!(__kforge_is_err(((buf) as *const core::ffi::c_void)))) {
        ret = copy_prop(param, buf, len);
        kfree(((buf) as *const core::ffi::c_void));
        return ret;
    }
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"failed to read gaming_bin nvmem cell\n\0".as_ptr()) as *const u8));
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 2404
unsafe extern "C" fn adreno_prop_u32(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut val: u32 = (0 as u32);
    if (((*(param)).r#type) == ((((23 as i32)) as u32))) {
        val = (*(adreno_dev)).highest_bank_bit;
    } else {
        if (((*(param)).r#type) == ((((26 as i32)) as u32))) {
            of_property_read_u32(((((*((*(device)).pdev)).dev).of_node) as *const device_node), ((b"qcom,min-access-length\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
        } else {
            if (((*(param)).r#type) == ((((27 as i32)) as u32))) {
                of_property_read_u32(((((*((*(device)).pdev)).dev).of_node) as *const device_node), ((b"qcom,ubwc-mode\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
            } else {
                if (((*(param)).r#type) == ((((24 as i32)) as u32))) {
                    val = (((if (((adreno_support_64bit(adreno_dev)) as i32)) != 0 { (48 as i32) } else { (32 as i32) })) as u32);
                } else {
                    if (((*(param)).r#type) == ((((37 as i32)) as u32))) {
                        val = (*(device)).speed_bin;
                    } else {
                        if (((*(param)).r#type) == ((((42 as i32)) as u32))) {
                            val = adreno_get_vk_device_id(device);
                        } else {
                            if (((*(param)).r#type) == ((((43 as i32)) as u32))) {
                                val = (((if ((((*(adreno_dev)).lpac_enabled) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
                            } else {
                                if (((*(param)).r#type) == ((((45 as i32)) as u32))) {
                                    val = (((if ((((*(adreno_dev)).raytracing_enabled) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
                                } else {
                                    if (((*(param)).r#type) == ((((46 as i32)) as u32))) {
                                        val = (((if ((((*(adreno_dev)).fastblend_enabled) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
                                    } else {
                                        if (((*(param)).r#type) == ((((48 as i32)) as u32))) {
                                            val = (((if ((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return copy_prop(param, (((((&raw mut (val))) as *mut u32)) as *mut core::ffi::c_void), (4u64));
}

// source line 2436
unsafe extern "C" fn adreno_prop_uche_trap_base(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut val: u64 = (0 as u64);
    if (!(((*(gpudev)).get_uche_trap_base).is_some())) {
        return ((22 as i32)).wrapping_neg();
    }
    val = (((*(gpudev)).get_uche_trap_base).unwrap_unchecked())();
    return copy_prop(param, (((((&raw mut (val))) as *mut u64)) as *mut core::ffi::c_void), (8u64));
}

// source line 2479
unsafe extern "C" fn adreno_getproperty(mut device: *mut kgsl_device, mut param: *mut kgsl_device_getproperty) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((21 as u64)))) { break '__kf_loop_1; }
            if (((*(param)).r#type) == (((((*((((&raw const (adreno_property_funcs))) as *const __anon_rec_3f1863e40745)).wrapping_offset((i) as isize))).r#type) as u32))) {
                return ((((*((((&raw const (adreno_property_funcs))) as *const __anon_rec_3f1863e40745)).wrapping_offset((i) as isize))).func).unwrap_unchecked())(device, param);
            }
        }
    }
    return ((19 as i32)).wrapping_neg();
}

// source line 2492
unsafe extern "C" fn adreno_query_property_list(mut device: *mut kgsl_device, mut list: *mut u32, mut count: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!(list).is_null())) {
        return (((21 as u64)) as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < (count))) && (((((i) as u64)) < ((21 as u64)))))) { break '__kf_loop_1; }
            (*(list).wrapping_offset((i) as isize)) = ((((*((((&raw const (adreno_property_funcs))) as *const __anon_rec_3f1863e40745)).wrapping_offset((i) as isize))).r#type) as u32);
        }
    }
    return i;
}

// source line 2506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_set_constraint(mut device: *mut kgsl_device, mut context: *mut kgsl_context, mut constraint: *mut kgsl_device_constraint) -> i32 {
    let mut status: i32 = (0 as i32);
    match (((*(constraint)).r#type) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut pwr: kgsl_device_constraint_pwrlevel = core::mem::zeroed::<kgsl_device_constraint_pwrlevel>();
                if (((*(constraint)).size) != ((4u64))) {
                    status = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (copy_from_user((((((&raw mut (pwr))) as *mut kgsl_device_constraint_pwrlevel)) as *mut core::ffi::c_void), (((*(constraint)).data) as *const core::ffi::c_void), (4u64))) != 0 {
                    status = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((pwr).level) >= ((((2 as i32)) as u32))) {
                    status = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                ((*(context)).pwr_constraint).r#type = (((1 as i32)) as u32);
                ((*(context)).pwr_constraint).sub_type = (pwr).level;
                trace_kgsl_user_pwrlevel_constraint(device, (*(context)).id, ((*(context)).pwr_constraint).r#type, ((*(context)).pwr_constraint).sub_type);
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if ((((*(context)).pwr_constraint).r#type) == ((((1 as i32)) as u32))) {
                trace_kgsl_user_pwrlevel_constraint(device, (*(context)).id, (0 as u32), ((*(context)).pwr_constraint).sub_type);
            }
            ((*(context)).pwr_constraint).r#type = (0 as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                let mut pwr: kgsl_device_constraint_pwrlevel = core::mem::zeroed::<kgsl_device_constraint_pwrlevel>();
                if (((*(constraint)).size) != ((4u64))) {
                    status = ((22 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (copy_from_user((((((&raw mut (pwr))) as *mut kgsl_device_constraint_pwrlevel)) as *mut core::ffi::c_void), (((*(constraint)).data) as *const core::ffi::c_void), (4u64))) != 0 {
                    status = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                status = register_l3_voter(device);
                if (status) != 0 {
                    break '__kf_sw_1;
                }
                if (((pwr).level) >= ((((2 as i32)) as u32))) {
                    (pwr).level = (((1 as i32)) as u32);
                }
                ((*(context)).l3_pwr_constraint).r#type = (((3 as i32)) as u32);
                ((*(context)).l3_pwr_constraint).sub_type = (pwr).level;
                trace_kgsl_user_pwrlevel_constraint(device, (*(context)).id, ((*(context)).l3_pwr_constraint).r#type, ((*(context)).l3_pwr_constraint).sub_type);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            {
                let mut r#type: u32 = ((*(context)).l3_pwr_constraint).r#type;
                if ((r#type) == ((((3 as i32)) as u32))) {
                    trace_kgsl_user_pwrlevel_constraint(device, (*(context)).id, (((2 as i32)) as u32), ((*(context)).l3_pwr_constraint).sub_type);
                }
                ((*(context)).l3_pwr_constraint).r#type = (((2 as i32)) as u32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if ((((status) == ((0 as i32)))) && ((((*(context)).id) == ((((*(device)).pwrctrl).constraint).owner_id)))) {
        trace_kgsl_constraint(device, (((*(device)).pwrctrl).constraint).r#type, ((*(device)).pwrctrl).active_pwrlevel, (0 as u32));
        (((*(device)).pwrctrl).constraint).r#type = (0 as u32);
    }
    return status;
}

// source line 2602
unsafe extern "C" fn adreno_default_setproperty(mut dev_priv: *mut kgsl_device_private, mut r#type: u32, mut value: *mut core::ffi::c_void, mut sizebytes: u32) -> i32 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut enable: u32 = 0 as u32;
    if ((r#type) != ((((14 as i32)) as u32))) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((((sizebytes) as u64)) != ((4u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (enable))) as *mut u32)) as *mut core::ffi::c_void), ((value) as *const core::ffi::c_void), (4u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (enable) != 0 {
        if gmu_core_isenabled(device) {
            clear_bit((((6 as i32)) as i64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *mut u64));
        } else {
            ((*(device)).pwrctrl).ctrl_flags = (0 as u64);
        }
        kgsl_pwrscale_enable(device);
    } else {
        if gmu_core_isenabled(device) {
            set_bit((((6 as i32)) as i64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *mut u64));
            if (!((adreno_active_count_get(adreno_dev)) != 0)) {
                adreno_active_count_put(adreno_dev);
            }
        } else {
            kgsl_pwrctrl_change_state(device, (2 as i32));
            ((*(device)).pwrctrl).ctrl_flags = (63 as u64);
        }
        kgsl_pwrscale_disable(device, ((1 as i32)) != 0);
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 2645
unsafe extern "C" fn adreno_setproperty(mut dev_priv: *mut kgsl_device_private, mut r#type: u32, mut value: *mut core::ffi::c_void, mut sizebytes: u32) -> i32 {
    let mut status: i32 = ((22 as i32)).wrapping_neg();
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    match ((r#type) as i128) {
        18 | 34 => '__kf_sw_1: {
            {
                let mut constraint: kgsl_device_constraint = core::mem::zeroed::<kgsl_device_constraint>();
                let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
                if ((((sizebytes) as u64)) != ((24u64))) {
                    break '__kf_sw_1;
                }
                if (copy_from_user((((((&raw mut (constraint))) as *mut kgsl_device_constraint)) as *mut core::ffi::c_void), ((value) as *const core::ffi::c_void), (24u64))) != 0 {
                    status = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                context = kgsl_context_get_owner(dev_priv, (constraint).context_id);
                if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
                    break '__kf_sw_1;
                }
                status = adreno_set_constraint(device, context, (((&raw mut (constraint))) as *mut kgsl_device_constraint));
                kgsl_context_put(context);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = adreno_default_setproperty(dev_priv, r#type, value, sizebytes);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 2696
unsafe extern "C" fn adreno_soft_reset(mut device: *mut kgsl_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut ret: i32 = 0 as i32;
    if ((*(gpudev)).clear_pending_transactions).is_some() {
        ret = (((*(gpudev)).clear_pending_transactions).unwrap_unchecked())(adreno_dev);
        if (ret) != 0 {
            return ret;
        }
    }
    kgsl_pwrctrl_change_state(device, (32 as i32));
    adreno_set_active_ctxs_null(adreno_dev);
    adreno_irqctrl(adreno_dev, (0 as i32));
    adreno_clear_gpu_fault(adreno_dev);
    clear_bit((((5 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    adreno_perfcounter_save(adreno_dev);
    _soft_reset(adreno_dev);
    ((*(adreno_dev)).busy_data).gpu_busy = (0 as u32);
    ((*(adreno_dev)).busy_data).bif_ram_cycles = (0 as u32);
    ((*(adreno_dev)).busy_data).bif_ram_cycles_read_ch1 = (0 as u32);
    ((*(adreno_dev)).busy_data).bif_ram_cycles_write_ch0 = (0 as u32);
    ((*(adreno_dev)).busy_data).bif_ram_cycles_write_ch1 = (0 as u32);
    ((*(adreno_dev)).busy_data).bif_starved_ram = (0 as u32);
    ((*(adreno_dev)).busy_data).bif_starved_ram_ch1 = (0 as u32);
    (((*(gpudev)).start).unwrap_unchecked())(adreno_dev);
    adreno_coresight_start(adreno_dev);
    adreno_irqctrl(adreno_dev, (1 as i32));
    adreno_ringbuffer_stop(adreno_dev);
    ret = (((*(gpudev)).rb_start).unwrap_unchecked())(adreno_dev);
    if ((ret) == ((0 as i32))) {
        { let __lp = ((&raw mut (*(device)).reset_counter)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        set_bit((((5 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    }
    adreno_perfcounter_restore(adreno_dev);
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Device soft reset failed: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 2759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_isidle(mut adreno_dev: *mut adreno_device) -> bool {
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut rb: *mut adreno_ringbuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_ringbuffer);
    let mut i: i32 = 0 as i32;
    if (!(kgsl_state_is_awake((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device)))) {
        return ((1 as i32)) != 0;
    }
    {
        {
        }
        core::arch::asm!("dmb ish", options(nostack));
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut adreno_ringbuffer = (((((((&raw mut (*(adreno_dev)).ringbuffers)) as *mut adreno_ringbuffer)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_ringbuffer); rb = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = rb; let __nv = (__old).wrapping_offset(1); rb = __nv; __old } }; }
            if !(((i) < ((*(adreno_dev)).num_ringbuffers))) { break '__kf_loop_1; }
            if (!(adreno_rb_empty(rb))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return (((*(gpudev)).hw_isidle).unwrap_unchecked())(adreno_dev);
}

// source line 2794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_spin_idle(mut adreno_dev: *mut adreno_device, mut timeout: u32) -> i32 {
    let mut wait: u64 = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(timeout)));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((adreno_gpu_fault(adreno_dev)) != ((0 as u32))) {
                return ((35 as i32)).wrapping_neg();
            }
            if adreno_isidle(adreno_dev) {
                return (0 as i32);
            }
        }
        if !(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub(wait))) as i64)) < ((0 as i64)))))) { break '__kf_loop_1; }
    }
    if ((adreno_gpu_fault(adreno_dev)) != ((0 as u32))) {
        return ((35 as i32)).wrapping_neg();
    }
    if adreno_isidle(adreno_dev) {
        return (0 as i32);
    }
    return ((110 as i32)).wrapping_neg();
}

// source line 2836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_idle(mut device: *mut kgsl_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ret: i32 = 0 as i32;
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_80();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((35 as i32)).wrapping_neg();
    }
    if adreno_isidle(adreno_dev) {
        return (0 as i32);
    }
    ret = adreno_dispatcher_idle(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    return adreno_spin_idle(adreno_dev, (((20000 as i32)) as u32));
}

// source line 2863
unsafe extern "C" fn adreno_drain_and_idle(mut device: *mut kgsl_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    reinit_completion((((&raw mut (*(device)).halt_gate)) as *mut completion));
    ret = kgsl_active_count_wait(device, (0 as i32), (((300 as i32)) as u64));
    if (ret) != 0 {
        return ret;
    }
    return adreno_idle(device);
}

// source line 2877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_suspend_context(mut device: *mut kgsl_device) -> i32 {
    adreno_profile_process_results({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    return adreno_idle(device);
}

// source line 2886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_gx_is_on(mut adreno_dev: *mut adreno_device) -> bool {
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    return (((*(gpudev)).gx_is_on).unwrap_unchecked())(adreno_dev);
}

// source line 2893
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_profile_submit_time(mut time: *mut adreno_submit_time) {
    let mut drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut cmdobj: *mut kgsl_drawobj_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut profile_buffer: *mut kgsl_cmdbatch_profiling_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_cmdbatch_profiling_buffer);
    if (!(!(time).is_null())) {
        return;
    }
    drawobj = (*(time)).drawobj;
    if ((drawobj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj))) {
        return;
    }
    cmdobj = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
    entry = (*(cmdobj)).profiling_buf_entry;
    if (!(!(entry).is_null())) {
        return;
    }
    profile_buffer = ((kgsl_gpuaddr_to_vaddr((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc), (*(cmdobj)).profiling_buffer_gpuaddr)) as *mut kgsl_cmdbatch_profiling_buffer);
    if ((profile_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_cmdbatch_profiling_buffer))) {
        return;
    }
    if ((((*(drawobj)).flags) & ((((32 as i32)) as u64)))) != 0 {
        let mut secs: u64 = (*(time)).ktime;
        (*(profile_buffer)).wall_clock_ns = (({ let mut __base: u32 = (((1000000000 as i64)) as u32);
let mut __rem: u32 = (({ let __a: u64 = secs; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
secs = { let __a: u64 = secs; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
        (*(profile_buffer)).wall_clock_s = secs;
    } else {
        (*(profile_buffer)).wall_clock_s = ((((*(time)).utime).tv_sec) as u64);
        (*(profile_buffer)).wall_clock_ns = ((((*(time)).utime).tv_nsec) as u64);
    }
    (*(profile_buffer)).gpu_ticks_queued = (*(time)).ticks;
    kgsl_memdesc_unmap((((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc));
}

// source line 2944
unsafe extern "C" fn adreno_waittimestamp(mut device: *mut kgsl_device, mut context: *mut kgsl_context, mut timestamp: u32, mut msecs: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((context) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context))) {
        { let mut __ret_do_once: bool = true;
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
    __warn_printk(((b"%s %s: IOCTL_KGSL_DEVICE_WAITTIMESTAMP is deprecated\n\0".as_ptr()) as *const u8), dev_driver_string((((*(device)).dev) as *const device)), dev_name((((*(device)).dev) as *const device)));
    __kabi_asm_msm_kgsl_adreno_81();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
        return ((25 as i32)).wrapping_neg();
    }
    if kgsl_context_detached(context) {
        return ((2 as i32)).wrapping_neg();
    }
    ret = adreno_drawctxt_wait({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, context, timestamp, msecs);
    if kgsl_context_invalid(context) {
        ret = ((35 as i32)).wrapping_neg();
    }
    if (((!((ret) != 0))) && ((((test_and_clear_bit((((16 as i32)) as i64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *mut u64))) as i32)) != 0)) {
        ret = ((71 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 2988
unsafe extern "C" fn __adreno_readtimestamp(mut adreno_dev: *mut adreno_device, mut index: i32, mut r#type: i32, mut timestamp: *mut u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: i32 = (0 as i32);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            kgsl_sharedmem_readl((((*(device)).memstore) as *const kgsl_memdesc), timestamp, ((((index) as u64)).wrapping_mul((40u64))));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            kgsl_sharedmem_readl((((*(device)).memstore) as *const kgsl_memdesc), timestamp, ((((((index) as u64)).wrapping_mul((40u64)))).wrapping_add((8 as u64))));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = ((22 as i32)).wrapping_neg();
            (*(timestamp)) = (0 as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 3026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_rb_readtimestamp(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void, mut r#type: u32, mut timestamp: *mut u32) -> i32 {
    let mut status: i32 = (0 as i32);
    let mut rb: *mut adreno_ringbuffer = ((r#priv) as *mut adreno_ringbuffer);
    if ((r#type) == ((((3 as i32)) as u32))) {
        (*(timestamp)) = (*(rb)).timestamp;
    } else {
        status = __adreno_readtimestamp(adreno_dev, (((((((*(rb)).id) as u64)).wrapping_add((813 as u64)))) as i32), ((r#type) as i32), timestamp);
    }
    return status;
}

// source line 3057
unsafe extern "C" fn adreno_readtimestamp(mut device: *mut kgsl_device, mut r#priv: *mut core::ffi::c_void, mut r#type: u32, mut timestamp: *mut u32) -> i32 {
    let mut status: i32 = (0 as i32);
    let mut context: *mut kgsl_context = ((r#priv) as *mut kgsl_context);
    if ((r#type) == ((((3 as i32)) as u32))) {
        let mut ctxt: *mut adreno_context = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        (*(timestamp)) = (*(ctxt)).timestamp;
    } else {
        status = __adreno_readtimestamp({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, (((*(context)).id) as i32), ((r#type) as i32), timestamp);
    }
    return status;
}

// source line 3078
unsafe extern "C" fn adreno_device_private_create() -> *mut kgsl_device_private {
    let mut adreno_priv: *mut adreno_device_private = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut adreno_device_private);
    if !(adreno_priv).is_null() {
        INIT_LIST_HEAD((((&raw mut (*(adreno_priv)).perfcounter_list)) as *mut list_head));
        return (((&raw mut (*(adreno_priv)).dev_priv)) as *mut kgsl_device_private);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device_private);
}

// source line 3095
unsafe extern "C" fn adreno_device_private_destroy(mut dev_priv: *mut kgsl_device_private) {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut adreno_priv: *mut adreno_device_private = { {
}
(((((((dev_priv) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device_private) };
    let mut p: *mut adreno_perfcounter_list_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_perfcounter_list_node);
    let mut tmp: *mut adreno_perfcounter_list_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_perfcounter_list_node);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    {
        { { let __v: *mut adreno_perfcounter_list_node = { {
}
((((((((*((((&raw mut (*(adreno_priv)).perfcounter_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_perfcounter_list_node) }; p = __v; __v }; { let __v: *mut adreno_perfcounter_list_node = { {
}
(((((((((*(p)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_perfcounter_list_node) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_perfcounter_list_node = tmp; p = __v; __v }; { let __v: *mut adreno_perfcounter_list_node = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_perfcounter_list_node) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(p)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(adreno_priv)).perfcounter_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            adreno_perfcounter_put(adreno_dev, (*(p)).groupid, (*(p)).countable, (0 as u32));
            list_del((((&raw mut (*(p)).node)) as *mut list_head));
            kfree(((p) as *const core::ffi::c_void));
        }
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    kfree(((adreno_priv) as *const core::ffi::c_void));
}

// source line 3123
unsafe extern "C" fn adreno_power_stats(mut device: *mut kgsl_device, mut stats: *mut kgsl_power_stats) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    (((*(gpudev)).power_stats).unwrap_unchecked())(adreno_dev, stats);
    return;
}

// source line 3132
unsafe extern "C" fn adreno_regulator_enable(mut device: *mut kgsl_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if ((*(gpudev)).regulator_enable).is_some() {
        return (((*(gpudev)).regulator_enable).unwrap_unchecked())(adreno_dev);
    }
    return (0 as i32);
}

// source line 3143
unsafe extern "C" fn adreno_is_hw_collapsible(mut device: *mut kgsl_device) -> bool {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if (!((((*(gpudev)).is_hw_collapsible).unwrap_unchecked())(adreno_dev))) {
        return ((0 as i32)) != 0;
    }
    if ((((*(gpudev)).clear_pending_transactions).unwrap_unchecked())(adreno_dev)) != 0 {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3157
unsafe extern "C" fn adreno_regulator_disable(mut device: *mut kgsl_device) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if ((*(gpudev)).regulator_disable).is_some() {
        (((*(gpudev)).regulator_disable).unwrap_unchecked())(adreno_dev);
    }
}

// source line 3166
unsafe extern "C" fn adreno_pwrlevel_change_settings(mut device: *mut kgsl_device, mut prelevel: u32, mut postlevel: u32, mut post: bool) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if ((*(gpudev)).pwrlevel_change_settings).is_some() {
        (((*(gpudev)).pwrlevel_change_settings).unwrap_unchecked())(adreno_dev, prelevel, postlevel, post);
    }
}

// source line 3177
unsafe extern "C" fn adreno_is_hwcg_on(mut device: *mut kgsl_device) -> bool {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    return (*(adreno_dev)).hwcg_enabled;
}

// source line 3184
unsafe extern "C" fn adreno_queue_cmds(mut dev_priv: *mut kgsl_device_private, mut context: *mut kgsl_context, mut drawobj: *mut *mut kgsl_drawobj, mut count: u32, mut timestamp: *mut u32) -> i32 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if ({ let mut __ret_warn_on: i32 = (((!((!((((!(!((*(adreno_dev)).dispatch_ops).is_null()))) || ((!(((*((*(adreno_dev)).dispatch_ops)).queue_cmds).is_some()))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_82();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    return (((*((*(adreno_dev)).dispatch_ops)).queue_cmds).unwrap_unchecked())(dev_priv, context, drawobj, count, timestamp);
}

// source line 3198
#[inline(always)]
unsafe extern "C" fn _verify_ib(mut dev_priv: *mut kgsl_device_private, mut context: *mut kgsl_context, mut ib: *mut kgsl_memobj_node) -> bool {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut private: *mut kgsl_process_private = (*(dev_priv)).process_priv;
    if (((((*(ib)).size) == ((0 as u64)))) || ((((((*(ib)).size) >> (((2 as i32)) as u32))) > ((((1048575 as i32)) as u64))))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: ctxt %u invalid ib size %lld\n\0".as_ptr()) as *const u8), (if ((!(context).is_null()) && (!((*(context)).proc_priv).is_null())) { (((&raw mut (*((*(context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(ib)).size);
 };
        return ((0 as i32)) != 0;
    }
    if (((!(kgsl_mmu_gpuaddr_in_range((*(private)).pagetable, (*(ib)).gpuaddr, (*(ib)).size)))) || ((!((((((*(ib)).gpuaddr) & ((3 as u64)))) == ((0 as u64))))))) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: ctxt %u invalid ib gpuaddr %llX\n\0".as_ptr()) as *const u8), (if ((!(context).is_null()) && (!((*(context)).proc_priv).is_null())) { (((&raw mut (*((*(context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*(context)).proc_priv)).pid), (*(context)).id, (*(ib)).gpuaddr);
 };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_verify_cmdobj(mut dev_priv: *mut kgsl_device_private, mut context: *mut kgsl_context, mut drawobj: *mut *mut kgsl_drawobj, mut count: u32) -> i32 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut ib: *mut kgsl_memobj_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memobj_node);
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            if (((((*((*(drawobj).wrapping_offset((i) as isize)))).r#type) as u64)) == ((1 as u64))) {
                let mut cmdobj: *mut kgsl_drawobj_cmd = { {
}
((((((((*(drawobj).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
                {
                    ib = { {
}
((((((((*((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut kgsl_memobj_node = { {
}
(((((((((*(ib)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memobj_node) }; ib = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(ib)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cmdobj)).cmdlist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        if (!(_verify_ib(dev_priv, (((&raw mut (*({ {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) })).base)) as *mut kgsl_context), ib))) {
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
                ((*(device)).pwrctrl).wake_on_touch = ((0 as i32)) != 0;
            }
        }
    }
    return (0 as i32);
}

// source line 3252
unsafe extern "C" fn adreno_queue_recurring_cmd(mut dev_priv: *mut kgsl_device_private, mut context: *mut kgsl_context, mut drawobj: *mut kgsl_drawobj) -> i32 {
    let mut device: *mut kgsl_device = (*(dev_priv)).device;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut cmdobj: *mut kgsl_drawobj_cmd = { {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) };
    let mut ret: i32 = 0 as i32;
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((32768 as u64)))) != 0)) {
        return ((95 as i32)).wrapping_neg();
    }
    if (!(((*(gpudev)).send_recurring_cmdobj).is_some())) {
        return ((19 as i32)).wrapping_neg();
    }
    ret = adreno_verify_cmdobj(dev_priv, context, (((&raw mut (drawobj))) as *mut *mut kgsl_drawobj), (((1 as i32)) as u32));
    if (ret) != 0 {
        return ret;
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if !((*(hwsched)).recurring_cmdobj).is_null() {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    ret = kgsl_check_context_state(context);
    if (ret) != 0 {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return ret;
    }
    set_bit((((5 as i32)) as i64), (((((&raw mut (*(cmdobj)).r#priv)) as *mut u64)) as *mut u64));
    ret = (((*(gpudev)).send_recurring_cmdobj).unwrap_unchecked())(adreno_dev, cmdobj);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (!((ret) != 0)) {
        srcu_notifier_call_chain((((&raw mut (*(device)).nh)) as *mut srcu_notifier_head), (0 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 3297
unsafe extern "C" fn adreno_dequeue_recurring_cmd(mut device: *mut kgsl_device, mut context: *mut kgsl_context) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut recurring_drawobj: *mut kgsl_drawobj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj);
    let mut ret: i32 = 0 as i32;
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((32768 as u64)))) != 0)) {
        return ((95 as i32)).wrapping_neg();
    }
    if (!(((*(gpudev)).send_recurring_cmdobj).is_some())) {
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (((*(hwsched)).recurring_cmdobj) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_drawobj_cmd))) {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    recurring_drawobj = (((&raw mut (*((*(hwsched)).recurring_cmdobj)).base)) as *mut kgsl_drawobj);
    if (((*(recurring_drawobj)).context) != (context)) {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    ret = kgsl_check_context_state(context);
    if (ret) != 0 {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return ret;
    }
    clear_bit((((5 as i32)) as i64), (((((&raw mut (*((*(hwsched)).recurring_cmdobj)).r#priv)) as *mut u64)) as *mut u64));
    set_bit((((6 as i32)) as i64), (((((&raw mut (*((*(hwsched)).recurring_cmdobj)).r#priv)) as *mut u64)) as *mut u64));
    ret = (((*(gpudev)).send_recurring_cmdobj).unwrap_unchecked())(adreno_dev, (*(hwsched)).recurring_cmdobj);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (!((ret) != 0)) {
        srcu_notifier_call_chain((((&raw mut (*(device)).nh)) as *mut srcu_notifier_head), (((1 as i32)) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 3347
unsafe extern "C" fn adreno_set_isdb_breakpoint_registers(mut device: *mut kgsl_device) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if ((*(gpudev)).set_isdb_breakpoint_registers).is_some() {
        (((*(gpudev)).set_isdb_breakpoint_registers).unwrap_unchecked())(adreno_dev);
    }
}

// source line 3356
unsafe extern "C" fn adreno_drawctxt_sched(mut device: *mut kgsl_device, mut context: *mut kgsl_context) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if ({ let mut __ret_warn_on: i32 = (((!((!((((!(!((*(adreno_dev)).dispatch_ops).is_null()))) || ((!(((*((*(adreno_dev)).dispatch_ops)).queue_context).is_some()))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_83();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    (((*((*(adreno_dev)).dispatch_ops)).queue_context).unwrap_unchecked())(adreno_dev, { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) });
}

// source line 3368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_mark_for_coldboot(mut adreno_dev: *mut adreno_device) {
    if (!((*(adreno_dev)).warmboot_enabled)) {
        return;
    }
    set_bit((((16 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
}

// source line 3376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_smmu_is_stalled(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    let mut fault: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    if (((*((*(adreno_dev)).gpucore)).gpurev) < ((((524288 as i32)) as u32))) {
        adreno_readreg(adreno_dev, (((15 as i32)) as u32), (((&raw mut (val))) as *mut u32));
        return (((((val) as u64)) & ((16777216 as u64)))) != 0;
    }
    fault = adreno_gpu_fault(adreno_dev);
    return ((if (((((((fault) as u64)) & ((8 as u64)))) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) })) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 3398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_power_cycle(mut adreno_dev: *mut adreno_device, mut callback: Option<unsafe extern "C" fn(*mut adreno_device, *mut core::ffi::c_void)>, mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ops: *const adreno_power_ops = (*((*((*(adreno_dev)).gpucore)).gpudev)).power_ops;
    let mut ret: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    ret = (((*(ops)).pm_suspend).unwrap_unchecked())(adreno_dev);
    if (!((ret) != 0)) {
        ((callback).unwrap_unchecked())(adreno_dev, r#priv);
        adreno_mark_for_coldboot(adreno_dev);
        (((*(ops)).pm_resume).unwrap_unchecked())(adreno_dev);
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ret;
}

// source line 3425
unsafe extern "C" fn cycle_set_bool(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void) {
    let mut data: *mut cycle_data = ((r#priv) as *mut cycle_data);
    (*((((*(data)).ptr) as *mut bool))) = (*((((*(data)).val) as *mut bool)));
}

// source line 3432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_power_cycle_bool(mut adreno_dev: *mut adreno_device, mut flag: *mut bool, mut val: bool) -> i32 {
    let mut data: cycle_data = { let mut __init: cycle_data = core::mem::zeroed();
__init.ptr = ((flag) as *mut core::ffi::c_void);
__init.val = (((((&raw mut (val))) as *mut bool)) as *mut core::ffi::c_void);
__init };
    return adreno_power_cycle(adreno_dev, Some(cycle_set_bool), (((((&raw mut (data))) as *mut cycle_data)) as *mut core::ffi::c_void));
}

// source line 3440
unsafe extern "C" fn cycle_set_u32(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void) {
    let mut data: *mut cycle_data = ((r#priv) as *mut cycle_data);
    (*((((*(data)).ptr) as *mut u32))) = (*((((*(data)).val) as *mut u32)));
}

// source line 3447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_power_cycle_u32(mut adreno_dev: *mut adreno_device, mut flag: *mut u32, mut val: u32) -> i32 {
    let mut data: cycle_data = { let mut __init: cycle_data = core::mem::zeroed();
__init.ptr = ((flag) as *mut core::ffi::c_void);
__init.val = (((((&raw mut (val))) as *mut u32)) as *mut core::ffi::c_void);
__init };
    return adreno_power_cycle(adreno_dev, Some(cycle_set_u32), (((((&raw mut (data))) as *mut cycle_data)) as *mut core::ffi::c_void));
}

// source line 3455
unsafe extern "C" fn adreno_gpu_clock_set(mut device: *mut kgsl_device, mut pwrlevel: u32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ops: *const adreno_power_ops = (*((*((*(adreno_dev)).gpucore)).gpudev)).power_ops;
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut pl: *mut kgsl_pwrlevel = (((((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((pwrlevel) as isize))) as *mut kgsl_pwrlevel);
    let mut prev_pwrlevel: u32 = (*(pwr)).previous_pwrlevel;
    let mut ret: i32 = 0 as i32;
    if ((*(ops)).gpu_clock_set).is_some() {
        ret = (((*(ops)).gpu_clock_set).unwrap_unchecked())(adreno_dev, pwrlevel);
    } else {
        ret = clk_set_rate((*((((&raw mut (*(pwr)).grp_clks)) as *mut *mut clk)).wrapping_offset(((0 as i32)) as isize)), (((*(pl)).gpu_freq) as u64));
        if (ret) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU clk freq set failure: %d\n\0".as_ptr()) as *const u8), ret);
 };
        }
    }
    if (ret) != 0 {
        return ret;
    }
    trace_kgsl_pwrlevel(device, pwrlevel, (*(pl)).gpu_freq, prev_pwrlevel, ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((prev_pwrlevel) as isize))).gpu_freq);
    {
        trace_gpu_frequency({ let __a: u32 = (*(pl)).gpu_freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (0 as u32));
        trace_kgsl_gpu_frequency({ let __a: u32 = (*(pl)).gpu_freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, (0 as u32));
    }
    return (0 as i32);
}

// source line 3482
unsafe extern "C" fn adreno_interconnect_bus_set(mut adreno_dev: *mut adreno_device, mut level: i32, mut ab: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if ((((level) == ((*(pwr)).cur_buslevel))) && (((ab) == ((*(pwr)).cur_ab)))) {
        return (0 as i32);
    }
    kgsl_icc_set_tag(pwr, level);
    (*(pwr)).cur_buslevel = level;
    (*(pwr)).cur_ab = ab;
    icc_set_bw((*(pwr)).icc_path, ((ab).wrapping_mul((((1000 as i32)) as u32))), (*((*(pwr)).ddr_table).wrapping_offset((level) as isize)));
    trace_kgsl_buslevel(device, (*(pwr)).active_pwrlevel, ((level) as u32), ab);
    return (0 as i32);
}

// source line 3503
unsafe extern "C" fn adreno_gpu_bus_set(mut device: *mut kgsl_device, mut level: i32, mut ab: u32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut ops: *const adreno_power_ops = (*((*((*(adreno_dev)).gpucore)).gpudev)).power_ops;
    if ((*(ops)).gpu_bus_set).is_some() {
        return (((*(ops)).gpu_bus_set).unwrap_unchecked())(adreno_dev, level, ab);
    }
    return adreno_interconnect_bus_set(adreno_dev, level, ab);
}

// source line 3514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_gmu_bus_ab_quantize(mut adreno_dev: *mut adreno_device, mut ab: u32) -> u32 {
    let mut vote: u16 = (0 as u16);
    let mut max_bw: u32 = 0 as u32;
    let mut max_ab: u32 = 0 as u32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if (((!((*(adreno_dev)).gmu_ab))) || (((ab) == ((((65535 as i32)) as u32))))) {
        return (((4294901760 as u64)) as u32);
    }
    max_bw = (((*((*(pwr)).ddr_table).wrapping_offset(((((*(pwr)).ddr_table_count).wrapping_sub((1 as i32)))) as isize))).wrapping_mul((*((*(adreno_dev)).gpucore)).num_ddr_channels));
    max_ab = { let __a: u32 = max_bw; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((ab) >= (max_ab)) {
        vote = (((65534 as i32)) as u16);
    } else {
        vote = (({ let __a: u64 = ((((((ab) as u64)).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((65536 as i32)) as u64))); let __b: u64 = ((max_bw) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    }
    if (((ab) != 0) && ((!((vote) != 0)))) {
        vote = (((1 as i32)) as u16);
    }
    return (((({ {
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
((((((vote) as u64)) << (((16 as i32)) as u32))) & ((4294901760 as u64))) } }) | ((256 as u64)))) as u32);
}

// source line 3561
unsafe extern "C" fn adreno_deassert_gbif_halt(mut device: *mut kgsl_device) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if ((*(gpudev)).deassert_gbif_halt).is_some() {
        (((*(gpudev)).deassert_gbif_halt).unwrap_unchecked())(adreno_dev);
    }
}

// source line 3570
unsafe extern "C" fn adreno_create_hw_fence(mut device: *mut kgsl_device, mut kfence: *mut kgsl_sync_fence) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!((*(adreno_dev)).dispatch_ops).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_84();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ((*((*(adreno_dev)).dispatch_ops)).create_hw_fence).is_some() {
        (((*((*(adreno_dev)).dispatch_ops)).create_hw_fence).unwrap_unchecked())(adreno_dev, kfence);
    }
}

// source line 3581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_read_cx_timer(mut adreno_dev: *mut adreno_device) -> u64 {
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as u64);
    }
    return ((arch_timer_read_counter).unwrap_unchecked())();
}

// source line 3591
unsafe extern "C" fn add_proc_fault_list(mut adreno_dev: *mut adreno_device, mut proc_priv: *mut kgsl_process_private) {
    let mut cur_idx: i32 = 0 as i32;
    let mut new_idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut proc: *mut adreno_fault_proc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_fault_proc);
    '__lbl_unlock: {
        '__lbl_write_new_idx: {
            cur_idx = ((1 as i32)).wrapping_neg();
            new_idx = ((1 as i32)).wrapping_neg();
            _raw_write_lock((((&raw mut (*(adreno_dev)).fault_stats_lock)) as *mut rwlock));
            { let __lp = ((&raw mut (*(proc_priv)).fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                i = (((9 as u64)) as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
                    proc = (((((((&raw mut (*(adreno_dev)).fault_procs)) as *mut adreno_fault_proc)).wrapping_offset((i) as isize))) as *mut adreno_fault_proc);
                    if (!((strcmp((((((&raw mut (*(proc)).comm)) as *mut u8)) as *const u8), (((((&raw mut (*(proc_priv)).comm)) as *mut u8)) as *const u8))) != 0)) {
                        (*(proc_priv)).fault_count = { let __lp = ((&raw mut (*(proc)).fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        cur_idx = i;
                        break '__kf_loop_1;
                    }
                    if (((*(proc)).fault_count) < ((*(proc_priv)).fault_count)) {
                        new_idx = i;
                    }
                }
            }
            if ((cur_idx) < ((0 as i32))) {
                if ((new_idx) >= ((0 as i32))) {
                    break '__lbl_write_new_idx;
                }
                break '__lbl_unlock;
            }
            {
                new_idx = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = new_idx; let __nv = (__old).wrapping_add(1); new_idx = __nv; __old }; }
                    if !(((new_idx) < (cur_idx))) { break '__kf_loop_2; }
                    if ((((*((((&raw mut (*(adreno_dev)).fault_procs)) as *mut adreno_fault_proc)).wrapping_offset((new_idx) as isize))).fault_count) < ((*(proc_priv)).fault_count)) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((new_idx) == (cur_idx)) {
                break '__lbl_unlock;
            }
            ((*((((&raw mut (*(adreno_dev)).fault_procs)) as *mut adreno_fault_proc)).wrapping_offset((cur_idx) as isize))).fault_count = ((*((((&raw mut (*(adreno_dev)).fault_procs)) as *mut adreno_fault_proc)).wrapping_offset((new_idx) as isize))).fault_count;
            sized_strscpy((((&raw mut ((*((((&raw mut (*(adreno_dev)).fault_procs)) as *mut adreno_fault_proc)).wrapping_offset((cur_idx) as isize))).comm)) as *mut u8), (((((&raw mut ((*((((&raw mut (*(adreno_dev)).fault_procs)) as *mut adreno_fault_proc)).wrapping_offset((new_idx) as isize))).comm)) as *mut u8)) as *const u8), (16 as u64));
        } // label: write_new_idx
        ((*((((&raw mut (*(adreno_dev)).fault_procs)) as *mut adreno_fault_proc)).wrapping_offset((new_idx) as isize))).fault_count = (*(proc_priv)).fault_count;
        sized_strscpy((((&raw mut ((*((((&raw mut (*(adreno_dev)).fault_procs)) as *mut adreno_fault_proc)).wrapping_offset((new_idx) as isize))).comm)) as *mut u8), (((((&raw mut (*(proc_priv)).comm)) as *mut u8)) as *const u8), (16 as u64));
    } // label: unlock
    _raw_write_unlock((((&raw mut (*(adreno_dev)).fault_stats_lock)) as *mut rwlock));
}

// source line 3656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_gpufault_stats(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj, mut drawobj_lpac: *mut kgsl_drawobj, mut fault: i32) {
    let mut i: i32 = 0 as i32;
    let mut proc_priv: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut proc_priv_lpac: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    _raw_write_lock((((&raw mut (*(adreno_dev)).fault_stats_lock)) as *mut rwlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            if (((((fault) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                { let __lp = ((((((&raw mut (*(adreno_dev)).fault_counts)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    _raw_write_unlock((((&raw mut (*(adreno_dev)).fault_stats_lock)) as *mut rwlock));
    if !(drawobj).is_null() {
        proc_priv = (*((*(drawobj)).context)).proc_priv;
        add_proc_fault_list(adreno_dev, proc_priv);
    }
    if !(drawobj_lpac).is_null() {
        proc_priv_lpac = (*((*(drawobj_lpac)).context)).proc_priv;
        if ((proc_priv_lpac) != (proc_priv)) {
            add_proc_fault_list(adreno_dev, proc_priv_lpac);
        }
    }
}

// source line 3736
unsafe extern "C" fn _compare_of(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    return (((((*(dev)).of_node) == (((data) as *mut device_node)))) as i32);
}

// source line 3741
unsafe extern "C" fn _release_of(mut dev: *mut device, mut data: *mut core::ffi::c_void) {
    of_node_put(((data) as *mut device_node));
}

// source line 3746
unsafe extern "C" fn adreno_add_components(mut dev: *mut device, mut r#match: *mut *mut component_match) {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        node = of_find_matching_node((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((&raw const (adreno_component_match))) as *const of_device_id));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_find_matching_node(node, (((&raw const (adreno_component_match))) as *const of_device_id)); node = __v; __v }; }
            if !(!(node).is_null()) { break '__kf_loop_1; }
            if (!(of_device_is_available(((node) as *const device_node)))) {
                continue '__kf_loop_1;
            }
            component_match_add_release(dev, r#match, Some(_release_of), Some(_compare_of), ((node) as *mut core::ffi::c_void));
        }
    }
}

// source line 3764
unsafe extern "C" fn adreno_probe(mut pdev: *mut platform_device) -> i32 {
    let mut r#match: *mut component_match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
    adreno_add_components((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (r#match))) as *mut *mut component_match));
    if (!(!(r#match).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    return component_master_add_with_match((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (adreno_ops))) as *const component_master_ops), r#match);
}

// source line 3777
unsafe extern "C" fn adreno_remove(mut pdev: *mut platform_device) {
    component_master_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (adreno_ops))) as *const component_master_ops));
}

// source line 4011
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn kgsl_3d_init() -> i32 {
    let mut ret: i32 = kgsl_core_init();
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_mmu_init();
    if (ret) != 0 {
        kgsl_core_exit();
        return ret;
    }
    gmu_core_register();
    ret = __platform_driver_register((((&raw mut (adreno_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_kgsl\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        gmu_core_unregister();
        kgsl_mmu_exit();
        kgsl_core_exit();
    }
    return ret;
}

// source line 4036
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn kgsl_3d_exit() {
    platform_driver_unregister((((&raw mut (adreno_platform_driver))) as *mut platform_driver));
    gmu_core_unregister();
    kgsl_mmu_exit();
    kgsl_core_exit();
}

