// ===========================================================================
// LAYER 1: Module Core Logic — adreno_gen8
// Source: qcom/opensource/graphics-kernel/adreno_gen8.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t52_trace_adreno_gpu_fault"]
    fn trace_adreno_gpu_fault(ctx: u32, ts: u32, status: u32, rptr: u32, wptr: u32, ib1base: u64, ib1size: u32, ib2base: u64, ib2size: u32, rb_id: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t52_trace_adreno_ifpc_count"]
    fn trace_adreno_ifpc_count(ifpc_count: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t52_trace_kgsl_bcl_clock_throttling"]
    fn trace_kgsl_bcl_clock_throttling(crc_25pct: i32, crc_58pct: i32, crc_75pct: i32);
    #[link_name = "__kabi_wrap_msm_kgsl_t52_trace_kgsl_gen8_irq_status"]
    fn trace_kgsl_gen8_irq_status(adreno_dev: *mut adreno_device, status: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static gen8_pwrup_reglist: [u32; 22] = unsafe { { let mut __init: [u32; 22] = core::mem::zeroed();
__init[0] = (((3585 as i32)) as u32);
__init[1] = (((3600 as i32)) as u32);
__init[2] = (((3602 as i32)) as u32);
__init[3] = (((3588 as i32)) as u32);
__init[4] = (((3841 as i32)) as u32);
__init[5] = (((3842 as i32)) as u32);
__init[6] = (((3848 as i32)) as u32);
__init[7] = (((3849 as i32)) as u32);
__init[8] = (((3850 as i32)) as u32);
__init[9] = (((3851 as i32)) as u32);
__init[10] = (((3606 as i32)) as u32);
__init[11] = (((3590 as i32)) as u32);
__init[12] = (((3591 as i32)) as u32);
__init[13] = (((3592 as i32)) as u32);
__init[14] = (((3593 as i32)) as u32);
__init[15] = (((3601 as i32)) as u32);
__init[16] = (((3568 as i32)) as u32);
__init[17] = (((36608 as i32)) as u32);
__init[18] = (((44651 as i32)) as u32);
__init[19] = (((44560 as i32)) as u32);
__init[20] = (((44561 as i32)) as u32);
__init[21] = (((44653 as i32)) as u32);
__init } };
    pub static gen8_3_0_pwrup_reglist: [u32; 19] = unsafe { { let mut __init: [u32; 19] = core::mem::zeroed();
__init[0] = (((3585 as i32)) as u32);
__init[1] = (((3600 as i32)) as u32);
__init[2] = (((3602 as i32)) as u32);
__init[3] = (((3588 as i32)) as u32);
__init[4] = (((3841 as i32)) as u32);
__init[5] = (((3842 as i32)) as u32);
__init[6] = (((3848 as i32)) as u32);
__init[7] = (((3849 as i32)) as u32);
__init[8] = (((3606 as i32)) as u32);
__init[9] = (((3590 as i32)) as u32);
__init[10] = (((3591 as i32)) as u32);
__init[11] = (((3592 as i32)) as u32);
__init[12] = (((3593 as i32)) as u32);
__init[13] = (((3601 as i32)) as u32);
__init[14] = (((36608 as i32)) as u32);
__init[15] = (((44651 as i32)) as u32);
__init[16] = (((44560 as i32)) as u32);
__init[17] = (((44561 as i32)) as u32);
__init[18] = (((44653 as i32)) as u32);
__init } };
    pub static gen8_ifpc_pwrup_reglist: [u32; 81] = unsafe { { let mut __init: [u32; 81] = core::mem::zeroed();
__init[0] = (((1088 as i32)) as u32);
__init[1] = (((1423 as i32)) as u32);
__init[2] = (((1516 as i32)) as u32);
__init[3] = (((44546 as i32)) as u32);
__init[4] = (((44562 as i32)) as u32);
__init[5] = (((44563 as i32)) as u32);
__init[6] = (((44552 as i32)) as u32);
__init[7] = (((44553 as i32)) as u32);
__init[8] = (((44554 as i32)) as u32);
__init[9] = (((44559 as i32)) as u32);
__init[10] = (((46596 as i32)) as u32);
__init[11] = (((46592 as i32)) as u32);
__init[12] = (((46594 as i32)) as u32);
__init[13] = (((46599 as i32)) as u32);
__init[14] = (((46600 as i32)) as u32);
__init[15] = (((46601 as i32)) as u32);
__init[16] = (((46602 as i32)) as u32);
__init[17] = (((46603 as i32)) as u32);
__init[18] = (((46604 as i32)) as u32);
__init[19] = (((46605 as i32)) as u32);
__init[20] = (((46606 as i32)) as u32);
__init[21] = (((46607 as i32)) as u32);
__init[22] = (((46608 as i32)) as u32);
__init[23] = (((46609 as i32)) as u32);
__init[24] = (((46610 as i32)) as u32);
__init[25] = (((46611 as i32)) as u32);
__init[26] = (((46612 as i32)) as u32);
__init[27] = (((46613 as i32)) as u32);
__init[28] = (((46614 as i32)) as u32);
__init[29] = (((46615 as i32)) as u32);
__init[30] = (((46616 as i32)) as u32);
__init[31] = (((46617 as i32)) as u32);
__init[32] = (((2128 as i32)) as u32);
__init[33] = (((2129 as i32)) as u32);
__init[34] = (((2130 as i32)) as u32);
__init[35] = (((2131 as i32)) as u32);
__init[36] = (((2132 as i32)) as u32);
__init[37] = (((2133 as i32)) as u32);
__init[38] = (((2134 as i32)) as u32);
__init[39] = (((2135 as i32)) as u32);
__init[40] = (((2136 as i32)) as u32);
__init[41] = (((2137 as i32)) as u32);
__init[42] = (((2138 as i32)) as u32);
__init[43] = (((2139 as i32)) as u32);
__init[44] = (((2140 as i32)) as u32);
__init[45] = (((2141 as i32)) as u32);
__init[46] = (((2142 as i32)) as u32);
__init[47] = (((2143 as i32)) as u32);
__init[48] = (((2144 as i32)) as u32);
__init[49] = (((2145 as i32)) as u32);
__init[50] = (((2146 as i32)) as u32);
__init[51] = (((2147 as i32)) as u32);
__init[52] = (((2148 as i32)) as u32);
__init[53] = (((2149 as i32)) as u32);
__init[54] = (((2150 as i32)) as u32);
__init[55] = (((2151 as i32)) as u32);
__init[56] = (((2152 as i32)) as u32);
__init[57] = (((2153 as i32)) as u32);
__init[58] = (((2154 as i32)) as u32);
__init[59] = (((2155 as i32)) as u32);
__init[60] = (((2156 as i32)) as u32);
__init[61] = (((2157 as i32)) as u32);
__init[62] = (((2158 as i32)) as u32);
__init[63] = (((2159 as i32)) as u32);
__init[64] = (((2160 as i32)) as u32);
__init[65] = (((2161 as i32)) as u32);
__init[66] = (((2162 as i32)) as u32);
__init[67] = (((2163 as i32)) as u32);
__init[68] = (((2164 as i32)) as u32);
__init[69] = (((2165 as i32)) as u32);
__init[70] = (((2166 as i32)) as u32);
__init[71] = (((2167 as i32)) as u32);
__init[72] = (((2168 as i32)) as u32);
__init[73] = (((2169 as i32)) as u32);
__init[74] = (((2170 as i32)) as u32);
__init[75] = (((2171 as i32)) as u32);
__init[76] = (((2172 as i32)) as u32);
__init[77] = (((2173 as i32)) as u32);
__init[78] = (((2174 as i32)) as u32);
__init[79] = (((2191 as i32)) as u32);
__init[80] = (((2230 as i32)) as u32);
__init } };
    pub static gen8_3_0_ifpc_pwrup_reglist: [u32; 77] = unsafe { { let mut __init: [u32; 77] = core::mem::zeroed();
__init[0] = (((1088 as i32)) as u32);
__init[1] = (((1423 as i32)) as u32);
__init[2] = (((1516 as i32)) as u32);
__init[3] = (((44546 as i32)) as u32);
__init[4] = (((44553 as i32)) as u32);
__init[5] = (((44554 as i32)) as u32);
__init[6] = (((44559 as i32)) as u32);
__init[7] = (((46596 as i32)) as u32);
__init[8] = (((46592 as i32)) as u32);
__init[9] = (((46594 as i32)) as u32);
__init[10] = (((46599 as i32)) as u32);
__init[11] = (((46600 as i32)) as u32);
__init[12] = (((46601 as i32)) as u32);
__init[13] = (((46602 as i32)) as u32);
__init[14] = (((46603 as i32)) as u32);
__init[15] = (((46604 as i32)) as u32);
__init[16] = (((46605 as i32)) as u32);
__init[17] = (((46606 as i32)) as u32);
__init[18] = (((46607 as i32)) as u32);
__init[19] = (((46608 as i32)) as u32);
__init[20] = (((46609 as i32)) as u32);
__init[21] = (((46610 as i32)) as u32);
__init[22] = (((46611 as i32)) as u32);
__init[23] = (((46612 as i32)) as u32);
__init[24] = (((46613 as i32)) as u32);
__init[25] = (((46614 as i32)) as u32);
__init[26] = (((46615 as i32)) as u32);
__init[27] = (((46616 as i32)) as u32);
__init[28] = (((46617 as i32)) as u32);
__init[29] = (((2128 as i32)) as u32);
__init[30] = (((2129 as i32)) as u32);
__init[31] = (((2130 as i32)) as u32);
__init[32] = (((2131 as i32)) as u32);
__init[33] = (((2132 as i32)) as u32);
__init[34] = (((2133 as i32)) as u32);
__init[35] = (((2134 as i32)) as u32);
__init[36] = (((2135 as i32)) as u32);
__init[37] = (((2136 as i32)) as u32);
__init[38] = (((2137 as i32)) as u32);
__init[39] = (((2138 as i32)) as u32);
__init[40] = (((2139 as i32)) as u32);
__init[41] = (((2140 as i32)) as u32);
__init[42] = (((2141 as i32)) as u32);
__init[43] = (((2142 as i32)) as u32);
__init[44] = (((2143 as i32)) as u32);
__init[45] = (((2144 as i32)) as u32);
__init[46] = (((2145 as i32)) as u32);
__init[47] = (((2146 as i32)) as u32);
__init[48] = (((2147 as i32)) as u32);
__init[49] = (((2148 as i32)) as u32);
__init[50] = (((2149 as i32)) as u32);
__init[51] = (((2150 as i32)) as u32);
__init[52] = (((2151 as i32)) as u32);
__init[53] = (((2152 as i32)) as u32);
__init[54] = (((2153 as i32)) as u32);
__init[55] = (((2154 as i32)) as u32);
__init[56] = (((2155 as i32)) as u32);
__init[57] = (((2156 as i32)) as u32);
__init[58] = (((2157 as i32)) as u32);
__init[59] = (((2158 as i32)) as u32);
__init[60] = (((2159 as i32)) as u32);
__init[61] = (((2160 as i32)) as u32);
__init[62] = (((2161 as i32)) as u32);
__init[63] = (((2162 as i32)) as u32);
__init[64] = (((2163 as i32)) as u32);
__init[65] = (((2164 as i32)) as u32);
__init[66] = (((2165 as i32)) as u32);
__init[67] = (((2166 as i32)) as u32);
__init[68] = (((2167 as i32)) as u32);
__init[69] = (((2168 as i32)) as u32);
__init[70] = (((2169 as i32)) as u32);
__init[71] = (((2170 as i32)) as u32);
__init[72] = (((2171 as i32)) as u32);
__init[73] = (((2172 as i32)) as u32);
__init[74] = (((2173 as i32)) as u32);
__init[75] = (((2174 as i32)) as u32);
__init[76] = (((2191 as i32)) as u32);
__init } };
    pub static gen8_0_0_pwrup_extlist: [gen8_pwrup_extlist; 29] = unsafe { { let mut __init: [gen8_pwrup_extlist; 29] = core::mem::zeroed();
__init[0].offset = (((2228 as i32)) as u32);
__init[0].pipelines = (((254 as u64)) as u32);
__init[1].offset = (((2232 as i32)) as u32);
__init[1].pipelines = (((254 as u64)) as u32);
__init[2].offset = (((2126 as i32)) as u32);
__init[2].pipelines = (((14 as u64)) as u32);
__init[3].offset = (((2223 as i32)) as u32);
__init[3].pipelines = (((14 as u64)) as u32);
__init[4].offset = (((34304 as i32)) as u32);
__init[4].pipelines = (((6 as u64)) as u32);
__init[5].offset = (((34560 as i32)) as u32);
__init[5].pipelines = (((6 as u64)) as u32);
__init[6].offset = (((34562 as i32)) as u32);
__init[6].pipelines = (((6 as u64)) as u32);
__init[7].offset = (((36359 as i32)) as u32);
__init[7].pipelines = (((2 as u64)) as u32);
__init[8].offset = (((36358 as i32)) as u32);
__init[8].pipelines = (((2 as u64)) as u32);
__init[9].offset = (((36360 as i32)) as u32);
__init[9].pipelines = (((2 as u64)) as u32);
__init[10].offset = (((36608 as i32)) as u32);
__init[10].pipelines = (((2 as u64)) as u32);
__init[11].offset = (((36609 as i32)) as u32);
__init[11].pipelines = (((2 as u64)) as u32);
__init[12].offset = (((36610 as i32)) as u32);
__init[12].pipelines = (((2 as u64)) as u32);
__init[13].offset = (((36361 as i32)) as u32);
__init[13].pipelines = (((2 as u64)) as u32);
__init[14].offset = (((36362 as i32)) as u32);
__init[14].pipelines = (((2 as u64)) as u32);
__init[15].offset = (((36432 as i32)) as u32);
__init[15].pipelines = (((2 as u64)) as u32);
__init[16].offset = (((38721 as i32)) as u32);
__init[16].pipelines = (((6 as u64)) as u32);
__init[17].offset = (((40528 as i32)) as u32);
__init[17].pipelines = (((6 as u64)) as u32);
__init[18].offset = (((40736 as i32)) as u32);
__init[18].pipelines = (((6 as u64)) as u32);
__init[19].offset = (((40482 as i32)) as u32);
__init[19].pipelines = (((6 as u64)) as u32);
__init[20].offset = (((40483 as i32)) as u32);
__init[20].pipelines = (((6 as u64)) as u32);
__init[21].offset = (((40458 as i32)) as u32);
__init[21].pipelines = (((6 as u64)) as u32);
__init[22].offset = (((40461 as i32)) as u32);
__init[22].pipelines = (((6 as u64)) as u32);
__init[23].offset = (((40548 as i32)) as u32);
__init[23].pipelines = (((6 as u64)) as u32);
__init[24].offset = (((42553 as i32)) as u32);
__init[24].pipelines = (((6 as u64)) as u32);
__init[25].offset = (((42554 as i32)) as u32);
__init[25].pipelines = (((6 as u64)) as u32);
__init[26].offset = (((42555 as i32)) as u32);
__init[26].pipelines = (((6 as u64)) as u32);
__init[27].offset = (((42556 as i32)) as u32);
__init[27].pipelines = (((6 as u64)) as u32);
__init[28].offset = (((42496 as i32)) as u32);
__init[28].pipelines = (((6 as u64)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut gen8_nc_overrides: [gen8_nonctxt_overrides; 49] = unsafe { { let mut __init: [gen8_nonctxt_overrides; 49] = core::mem::zeroed();
__init[0].offset = (((3585 as i32)) as u32);
__init[0].pipelines = (((1 as u64)) as u32);
__init[0].val = (0 as u32);
__init[0].set = ((0 as i32)) != 0;
__init[0].list_type = (0 as u32);
__init[1].offset = (((3588 as i32)) as u32);
__init[1].pipelines = (((1 as u64)) as u32);
__init[1].val = (0 as u32);
__init[1].set = ((0 as i32)) != 0;
__init[1].list_type = (0 as u32);
__init[2].offset = (((3601 as i32)) as u32);
__init[2].pipelines = (((1 as u64)) as u32);
__init[2].val = (0 as u32);
__init[2].set = ((0 as i32)) != 0;
__init[2].list_type = (0 as u32);
__init[3].offset = (((3605 as i32)) as u32);
__init[3].pipelines = (((1 as u64)) as u32);
__init[3].val = (0 as u32);
__init[3].set = ((0 as i32)) != 0;
__init[3].list_type = (((2 as i32)) as u32);
__init[4].offset = (((3606 as i32)) as u32);
__init[4].pipelines = (((1 as u64)) as u32);
__init[4].val = (0 as u32);
__init[4].set = ((0 as i32)) != 0;
__init[4].list_type = (((2 as i32)) as u32);
__init[5].offset = (((3852 as i32)) as u32);
__init[5].pipelines = (((1 as u64)) as u32);
__init[5].val = (0 as u32);
__init[5].set = ((0 as i32)) != 0;
__init[5].list_type = (((2 as i32)) as u32);
__init[6].offset = (((34560 as i32)) as u32);
__init[6].pipelines = (((6 as u64)) as u32);
__init[6].val = (0 as u32);
__init[6].set = ((0 as i32)) != 0;
__init[6].list_type = (0 as u32);
__init[7].offset = (((34562 as i32)) as u32);
__init[7].pipelines = (((6 as u64)) as u32);
__init[7].val = (0 as u32);
__init[7].set = ((0 as i32)) != 0;
__init[7].list_type = (0 as u32);
__init[8].offset = (((36356 as i32)) as u32);
__init[8].pipelines = (((2 as u64)) as u32);
__init[8].val = (0 as u32);
__init[8].set = ((0 as i32)) != 0;
__init[8].list_type = (((3 as i32)) as u32);
__init[9].offset = (((36358 as i32)) as u32);
__init[9].pipelines = (((2 as u64)) as u32);
__init[9].val = (0 as u32);
__init[9].set = ((0 as i32)) != 0;
__init[9].list_type = (0 as u32);
__init[10].offset = (((36359 as i32)) as u32);
__init[10].pipelines = (((2 as u64)) as u32);
__init[10].val = (0 as u32);
__init[10].set = ((0 as i32)) != 0;
__init[10].list_type = (0 as u32);
__init[11].offset = (((36360 as i32)) as u32);
__init[11].pipelines = (((2 as u64)) as u32);
__init[11].val = (0 as u32);
__init[11].set = ((0 as i32)) != 0;
__init[11].list_type = (0 as u32);
__init[12].offset = (((36471 as i32)) as u32);
__init[12].pipelines = (((2 as u64)) as u32);
__init[12].val = (0 as u32);
__init[12].set = ((0 as i32)) != 0;
__init[12].list_type = (((3 as i32)) as u32);
__init[13].offset = (((36472 as i32)) as u32);
__init[13].pipelines = (((2 as u64)) as u32);
__init[13].val = (0 as u32);
__init[13].set = ((0 as i32)) != 0;
__init[13].list_type = (((3 as i32)) as u32);
__init[14].offset = (((36608 as i32)) as u32);
__init[14].pipelines = (((2 as u64)) as u32);
__init[14].val = (0 as u32);
__init[14].set = ((0 as i32)) != 0;
__init[14].list_type = (0 as u32);
__init[15].offset = (((36609 as i32)) as u32);
__init[15].pipelines = (((2 as u64)) as u32);
__init[15].val = (0 as u32);
__init[15].set = ((0 as i32)) != 0;
__init[15].list_type = (0 as u32);
__init[16].offset = (((36610 as i32)) as u32);
__init[16].pipelines = (((2 as u64)) as u32);
__init[16].val = (0 as u32);
__init[16].set = ((0 as i32)) != 0;
__init[16].list_type = (0 as u32);
__init[17].offset = (((36649 as i32)) as u32);
__init[17].pipelines = (((2 as u64)) as u32);
__init[17].val = (0 as u32);
__init[17].set = ((0 as i32)) != 0;
__init[17].list_type = (((3 as i32)) as u32);
__init[18].offset = (((40528 as i32)) as u32);
__init[18].pipelines = (((6 as u64)) as u32);
__init[18].val = (0 as u32);
__init[18].set = ((0 as i32)) != 0;
__init[18].list_type = (0 as u32);
__init[19].offset = (((40736 as i32)) as u32);
__init[19].pipelines = (((6 as u64)) as u32);
__init[19].val = (0 as u32);
__init[19].set = ((0 as i32)) != 0;
__init[19].list_type = (0 as u32);
__init[20].offset = (((40482 as i32)) as u32);
__init[20].pipelines = (((6 as u64)) as u32);
__init[20].val = (0 as u32);
__init[20].set = ((0 as i32)) != 0;
__init[20].list_type = (0 as u32);
__init[21].offset = (((40483 as i32)) as u32);
__init[21].pipelines = (((6 as u64)) as u32);
__init[21].val = (0 as u32);
__init[21].set = ((0 as i32)) != 0;
__init[21].list_type = (0 as u32);
__init[22].offset = (((40739 as i32)) as u32);
__init[22].pipelines = (((6 as u64)) as u32);
__init[22].val = (0 as u32);
__init[22].set = ((0 as i32)) != 0;
__init[22].list_type = (((2 as i32)) as u32);
__init[23].offset = (((40531 as i32)) as u32);
__init[23].pipelines = (((6 as u64)) as u32);
__init[23].val = (0 as u32);
__init[23].set = ((0 as i32)) != 0;
__init[23].list_type = (((3 as i32)) as u32);
__init[24].offset = (((42496 as i32)) as u32);
__init[24].pipelines = (((6 as u64)) as u32);
__init[24].val = (0 as u32);
__init[24].set = ((0 as i32)) != 0;
__init[24].list_type = (0 as u32);
__init[25].offset = (((42553 as i32)) as u32);
__init[25].pipelines = (((6 as u64)) as u32);
__init[25].val = (0 as u32);
__init[25].set = ((0 as i32)) != 0;
__init[25].list_type = (0 as u32);
__init[26].offset = (((42554 as i32)) as u32);
__init[26].pipelines = (((6 as u64)) as u32);
__init[26].val = (0 as u32);
__init[26].set = ((0 as i32)) != 0;
__init[26].list_type = (0 as u32);
__init[27].offset = (((42556 as i32)) as u32);
__init[27].pipelines = (((6 as u64)) as u32);
__init[27].val = (0 as u32);
__init[27].set = ((0 as i32)) != 0;
__init[27].list_type = (0 as u32);
__init[28].offset = (((42555 as i32)) as u32);
__init[28].pipelines = (((6 as u64)) as u32);
__init[28].val = (0 as u32);
__init[28].set = ((0 as i32)) != 0;
__init[28].list_type = (0 as u32);
__init[29].offset = (((38528 as i32)) as u32);
__init[29].pipelines = (((6 as u64)) as u32);
__init[29].val = (0 as u32);
__init[29].set = ((0 as i32)) != 0;
__init[29].list_type = (((2 as i32)) as u32);
__init[30].offset = (((38722 as i32)) as u32);
__init[30].pipelines = (((6 as u64)) as u32);
__init[30].val = (0 as u32);
__init[30].set = ((0 as i32)) != 0;
__init[30].list_type = (((2 as i32)) as u32);
__init[31].offset = (((38404 as i32)) as u32);
__init[31].pipelines = (((6 as u64)) as u32);
__init[31].val = (0 as u32);
__init[31].set = ((0 as i32)) != 0;
__init[31].list_type = (((1 as i32)) as u32);
__init[32].offset = (((38725 as i32)) as u32);
__init[32].pipelines = (((6 as u64)) as u32);
__init[32].val = (0 as u32);
__init[32].set = ((0 as i32)) != 0;
__init[32].list_type = (((2 as i32)) as u32);
__init[33].offset = (((38721 as i32)) as u32);
__init[33].pipelines = (((6 as u64)) as u32);
__init[33].val = (0 as u32);
__init[33].set = ((0 as i32)) != 0;
__init[33].list_type = (0 as u32);
__init[34].offset = (((44544 as i32)) as u32);
__init[34].pipelines = (((1 as u64)) as u32);
__init[34].val = (0 as u32);
__init[34].set = ((0 as i32)) != 0;
__init[34].list_type = (((1 as i32)) as u32);
__init[35].offset = (((44546 as i32)) as u32);
__init[35].pipelines = (((1 as u64)) as u32);
__init[35].val = (0 as u32);
__init[35].set = ((0 as i32)) != 0;
__init[35].list_type = (0 as u32);
__init[36].offset = (((44547 as i32)) as u32);
__init[36].pipelines = (((1 as u64)) as u32);
__init[36].val = (0 as u32);
__init[36].set = ((0 as i32)) != 0;
__init[36].list_type = (((1 as i32)) as u32);
__init[37].offset = (((44548 as i32)) as u32);
__init[37].pipelines = (((1 as u64)) as u32);
__init[37].val = (0 as u32);
__init[37].set = ((0 as i32)) != 0;
__init[37].list_type = (((1 as i32)) as u32);
__init[38].offset = (((44552 as i32)) as u32);
__init[38].pipelines = (((1 as u64)) as u32);
__init[38].val = (0 as u32);
__init[38].set = ((0 as i32)) != 0;
__init[38].list_type = (0 as u32);
__init[39].offset = (((44553 as i32)) as u32);
__init[39].pipelines = (((1 as u64)) as u32);
__init[39].val = (0 as u32);
__init[39].set = ((0 as i32)) != 0;
__init[39].list_type = (0 as u32);
__init[40].offset = (((44554 as i32)) as u32);
__init[40].pipelines = (((1 as u64)) as u32);
__init[40].val = (0 as u32);
__init[40].set = ((0 as i32)) != 0;
__init[40].list_type = (0 as u32);
__init[41].offset = (((44555 as i32)) as u32);
__init[41].pipelines = (((1 as u64)) as u32);
__init[41].val = (0 as u32);
__init[41].set = ((0 as i32)) != 0;
__init[41].list_type = (((1 as i32)) as u32);
__init[42].offset = (((44603 as i32)) as u32);
__init[42].pipelines = (((1 as u64)) as u32);
__init[42].val = (0 as u32);
__init[42].set = ((0 as i32)) != 0;
__init[42].list_type = (((1 as i32)) as u32);
__init[43].offset = (((44652 as i32)) as u32);
__init[43].pipelines = (((1 as u64)) as u32);
__init[43].val = (0 as u32);
__init[43].set = ((0 as i32)) != 0;
__init[43].list_type = (((1 as i32)) as u32);
__init[44].offset = (((44657 as i32)) as u32);
__init[44].pipelines = (((1 as u64)) as u32);
__init[44].val = (0 as u32);
__init[44].set = ((0 as i32)) != 0;
__init[44].list_type = (((1 as i32)) as u32);
__init[45].offset = (((46596 as i32)) as u32);
__init[45].pipelines = (((1 as u64)) as u32);
__init[45].val = (0 as u32);
__init[45].set = ((0 as i32)) != 0;
__init[45].list_type = (((1 as i32)) as u32);
__init[46].offset = (((46592 as i32)) as u32);
__init[46].pipelines = (((1 as u64)) as u32);
__init[46].val = (0 as u32);
__init[46].set = ((0 as i32)) != 0;
__init[46].list_type = (0 as u32);
__init[47].offset = (((46594 as i32)) as u32);
__init[47].pipelines = (((1 as u64)) as u32);
__init[47].val = (0 as u32);
__init[47].set = ((0 as i32)) != 0;
__init[47].list_type = (0 as u32);
__init[48].offset = (0 as u32);
__init } };
    pub static acd_cal_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(acd_cal_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static nc_override_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(simple_open);
__init.read = Some(nc_override_get);
__init.write = Some(nc_override_set);
__init.llseek = Some(noop_llseek);
__init } };
    pub static gen8_0_0_bicubic_regs: [kgsl_regmap_list; 19] = unsafe { { let mut __init: [kgsl_regmap_list; 19] = core::mem::zeroed();
__init[0].offset = (((46599 as i32)) as u32);
__init[0].val = (((1071669236 as i32)) as u32);
__init[1].offset = (((46600 as i32)) as u32);
__init[1].val = (((1067510766 as i32)) as u32);
__init[2].offset = (((46601 as i32)) as u32);
__init[2].val = (((1062310893 as i32)) as u32);
__init[3].offset = (((46602 as i32)) as u32);
__init[3].val = (((1057113072 as i32)) as u32);
__init[4].offset = (((46603 as i32)) as u32);
__init[4].val = (0 as u32);
__init[5].offset = (((46604 as i32)) as u32);
__init[5].val = (((1070633960 as i32)) as u32);
__init[6].offset = (((46605 as i32)) as u32);
__init[6].val = (((1061237724 as i32)) as u32);
__init[7].offset = (((46606 as i32)) as u32);
__init[7].val = (((1050795995 as i32)) as u32);
__init[8].offset = (((46607 as i32)) as u32);
__init[8].val = (((1040352224 as i32)) as u32);
__init[9].offset = (((46608 as i32)) as u32);
__init[9].val = (((44075 as i32)) as u32);
__init[10].offset = (((46609 as i32)) as u32);
__init[10].val = (((61469 as i32)) as u32);
__init[11].offset = (((46610 as i32)) as u32);
__init[11].val = (((1131538 as i32)) as u32);
__init[12].offset = (((46611 as i32)) as u32);
__init[12].val = (((2201610 as i32)) as u32);
__init[13].offset = (((46612 as i32)) as u32);
__init[13].val = (((5368837 as i32)) as u32);
__init[14].offset = (((46613 as i32)) as u32);
__init[14].val = (((14350 as i32)) as u32);
__init[15].offset = (((46614 as i32)) as u32);
__init[15].val = (((1072730113 as i32)) as u32);
__init[16].offset = (((46615 as i32)) as u32);
__init[16].val = (((1069616122 as i32)) as u32);
__init[17].offset = (((46616 as i32)) as u32);
__init[17].val = (((1066505207 as i32)) as u32);
__init[18].offset = (((46617 as i32)) as u32);
__init[18].val = (((1064445943 as i32)) as u32);
__init } };
    pub static mut uche_client: [*const u8; 17] = unsafe { { let mut __init: [*const u8; 17] = core::mem::zeroed();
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
__init[16] = ((b"STCHE\0".as_ptr()) as *const u8);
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
    pub static gen8_irq_funcs: [adreno_irq_funcs; 32] = unsafe { { let mut __init: [adreno_irq_funcs; 32] = core::mem::zeroed();
__init[0].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[1].func = Some(gen8_err_callback);
__init[2].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[3].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[4].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[5].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[6].func = Some(gen8_err_callback);
__init[7].func = Some(gen8_gpc_err_int_callback);
__init[8].func = Some(gen8_preemption_callback);
__init[9].func = Some(gen8_cp_hw_err_callback);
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
__init[20].func = Some(gen8_cp_callback);
__init[21].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[22].func = Some(gen8_err_callback);
__init[23].func = Some(adreno_hang_int_callback);
__init[24].func = Some(gen8_err_callback);
__init[25].func = Some(gen8_err_callback);
__init[26].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[27].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[28].func = Some(gen8_err_callback);
__init[29].func = Some(gen8_swfuse_violation_callback);
__init[30].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init[31].func = (Option::<unsafe extern "C" fn(*mut adreno_device, i32)>::None);
__init } };
    pub static mut gen8_register_offsets: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((2048 as i32)) as u32);
__init[1] = (((2049 as i32)) as u32);
__init[2] = (((2059 as i32)) as u32);
__init[3] = (((2060 as i32)) as u32);
__init[4] = (((2054 as i32)) as u32);
__init[5] = (((2055 as i32)) as u32);
__init[6] = (((2069 as i32)) as u32);
__init[8] = (((2304 as i32)) as u32);
__init[9] = (((2305 as i32)) as u32);
__init[10] = (((2306 as i32)) as u32);
__init[11] = (((2308 as i32)) as u32);
__init[12] = (((2309 as i32)) as u32);
__init[13] = (((2310 as i32)) as u32);
__init[14] = (((18 as i32)) as u32);
__init[16] = (((98 as i32)) as u32);
__init[17] = (((115 as i32)) as u32);
__init[18] = (((146182 as i32)) as u32);
__init[19] = (((129427 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_gen8_hwsched_gpudev: gen8_gpudev = unsafe { { let mut __init: gen8_gpudev = core::mem::zeroed();
__init.base.reg_offsets = (((&raw mut (gen8_register_offsets))) as *mut u32);
__init.base.probe = Some(gen8_hwsched_probe);
__init.base.snapshot = Some(gen8_hwsched_snapshot);
__init.base.irq_handler = Some(gen8_hwsched_irq_handler);
__init.base.iommu_fault_block = Some(gen8_iommu_fault_block);
__init.base.context_detach = Some(gen8_hwsched_context_detach);
__init.base.read_alwayson = Some(gen8_read_alwayson);
__init.base.reset = Some(gen8_hwsched_reset_replay);
__init.base.power_ops = (((&raw const (gen8_hwsched_power_ops))) as *const adreno_power_ops);
__init.base.power_stats = Some(gen8_power_stats);
__init.base.hw_isidle = Some(gen8_hw_isidle);
__init.base.add_to_va_minidump = Some(gen8_hwsched_add_to_minidump);
__init.base.gx_is_on = Some(gen8_gmu_gx_is_on);
__init.base.send_recurring_cmdobj = Some(gen8_hwsched_send_recurring_cmdobj);
__init.base.perfcounter_remove = Some(gen8_perfcounter_remove);
__init.base.set_isdb_breakpoint_registers = Some(gen8_set_isdb_breakpoint_registers);
__init.base.context_destroy = Some(gen8_hwsched_context_destroy);
__init.base.lpac_store = Some(gen8_lpac_store);
__init.base.get_uche_trap_base = Some(gen8_get_uche_trap_base);
__init.base.fault_header = Some(gen8_fault_header);
__init.base.lpac_fault_header = Some(gen8_lpac_fault_header);
__init.base.acquire_cp_semaphore = Some(gen8_acquire_cp_semaphore);
__init.base.release_cp_semaphore = Some(gen8_release_cp_semaphore);
__init.hfi_probe = Some(gen8_hwsched_hfi_probe);
__init.hfi_remove = Some(gen8_hwsched_hfi_remove);
__init.handle_watchdog = Some(gen8_hwsched_handle_watchdog);
__init } };
    #[unsafe(no_mangle)]
    pub static adreno_gen8_gmu_gpudev: gen8_gpudev = unsafe { { let mut __init: gen8_gpudev = core::mem::zeroed();
__init.base.reg_offsets = (((&raw mut (gen8_register_offsets))) as *mut u32);
__init.base.probe = Some(gen8_gmu_device_probe);
__init.base.snapshot = Some(gen8_gmu_snapshot);
__init.base.irq_handler = Some(gen8_irq_handler);
__init.base.rb_start = Some(gen8_rb_start);
__init.base.gpu_keepalive = Some(gen8_gpu_keepalive);
__init.base.hw_isidle = Some(gen8_hw_isidle);
__init.base.iommu_fault_block = Some(gen8_iommu_fault_block);
__init.base.reset = Some(gen8_gmu_reset);
__init.base.preemption_schedule = Some(gen8_preemption_schedule);
__init.base.read_alwayson = Some(gen8_read_alwayson);
__init.base.power_ops = (((&raw const (gen8_gmu_power_ops))) as *const adreno_power_ops);
__init.base.remove = Some(gen8_remove);
__init.base.ringbuffer_submitcmd = Some(gen8_ringbuffer_submitcmd);
__init.base.power_stats = Some(gen8_power_stats);
__init.base.add_to_va_minidump = Some(gen8_gmu_add_to_minidump);
__init.base.gx_is_on = Some(gen8_gmu_gx_is_on);
__init.base.perfcounter_remove = Some(gen8_perfcounter_remove);
__init.base.set_isdb_breakpoint_registers = Some(gen8_set_isdb_breakpoint_registers);
__init.base.swfuse_irqctrl = Some(gen8_swfuse_irqctrl);
__init.base.get_uche_trap_base = Some(gen8_get_uche_trap_base);
__init.base.fault_header = Some(gen8_fault_header);
__init.base.acquire_cp_semaphore = Some(gen8_acquire_cp_semaphore);
__init.base.release_cp_semaphore = Some(gen8_release_cp_semaphore);
__init.hfi_probe = Some(gen8_gmu_hfi_probe);
__init.handle_watchdog = Some(gen8_gmu_handle_watchdog);
__init } };
}
use __globals::gen8_pwrup_reglist;
use __globals::gen8_3_0_pwrup_reglist;
use __globals::gen8_ifpc_pwrup_reglist;
use __globals::gen8_3_0_ifpc_pwrup_reglist;
use __globals::gen8_0_0_pwrup_extlist;
pub use __globals::gen8_nc_overrides;
use __globals::acd_cal_fops;
use __globals::nc_override_fops;
use __globals::gen8_0_0_bicubic_regs;
use __globals::uche_client;
use __globals::uche_lpac_client;
use __globals::gen8_irq_funcs;
use __globals::gen8_register_offsets;
pub use __globals::adreno_gen8_hwsched_gpudev;
pub use __globals::adreno_gen8_gmu_gpudev;

// source line 455
unsafe extern "C" fn acd_calibrate_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut debug_val: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        device = ((data) as *mut kgsl_device);
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        gmu = to_gen8_gmu(adreno_dev);
        debug_val = ((val) as u32);
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        ret = adreno_active_count_get(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen8_hfi_send_set_value(adreno_dev, (((116 as i32)) as u32), (((78 as i32)) as u32), debug_val);
        if (!((ret) != 0)) {
            (*(gmu)).acd_debug_val = debug_val;
        }
        adreno_active_count_put(adreno_dev);
    } // label: err
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 479
unsafe extern "C" fn acd_calibrate_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    (*(val)) = (((*(gmu)).acd_debug_val) as u64);
    return (0 as i32);
}

// source line 212
unsafe extern "C" fn acd_cal_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(acd_calibrate_get), Some(acd_calibrate_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 492
unsafe extern "C" fn nc_override_get(mut filep: *mut file, mut user_buf: *mut u8, mut len: u64, mut off: *mut i64) -> i64 {
    let mut device: *mut kgsl_device = (((*(filep)).private_data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    let mut nc_overrides: *mut gen8_nonctxt_overrides = (*(gen8_dev)).nc_overrides;
    let mut i: u32 = 0 as u32;
    let mut max_size: u32 = (((4096 as u64)) as u32);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut size: i64 = (0 as i64);
    if (((!((*(gen8_dev)).nc_overrides_enabled))) || ((!(!(nc_overrides).is_null())))) {
        return (0 as i64);
    }
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    pos = buf;
    mutex_lock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(nc_overrides).wrapping_offset((i) as isize))).offset) != 0) { break '__kf_loop_1; }
            if ((*(nc_overrides).wrapping_offset((i) as isize))).set {
                len = ((scnprintf(pos, ((max_size) as u64), ((b"0x%x:0x%8.8x\n\0".as_ptr()) as *const u8), ((*(nc_overrides).wrapping_offset((i) as isize))).offset, ((*(nc_overrides).wrapping_offset((i) as isize))).val)) as u64);
                if ((len) == ((0 as u64))) {
                    break '__kf_loop_1;
                }
                { let __old = max_size; let __nv = __old.wrapping_sub(((len) as u32)); max_size = __nv; __nv };
                { let __old = pos; let __nv = __old.wrapping_offset((len) as isize); pos = __nv; __nv };
            }
        }
    }
    mutex_unlock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
    size = simple_read_from_buffer(((user_buf) as *mut core::ffi::c_void), len, off, ((buf) as *const core::ffi::c_void), ((((((((pos) as usize as isize).wrapping_sub((buf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
    kfree(((buf) as *const core::ffi::c_void));
    return size;
}

// source line 534
unsafe extern "C" fn nc_override_cb(mut adreno_dev: *mut adreno_device, mut r#priv: *mut core::ffi::c_void) {
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    (*(gen8_dev)).nc_overrides_enabled = ((1 as i32)) != 0;
    (*(adreno_dev)).patch_reglist = ((0 as i32)) != 0;
}

// source line 543
unsafe extern "C" fn nc_override_set(mut filep: *mut file, mut user_buf: *const u8, mut len: u64, mut off: *mut i64) -> i64 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gen8_dev: *mut gen8_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_device);
    let mut nc_overrides: *mut gen8_nonctxt_overrides = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_nonctxt_overrides);
    let mut i: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut size: i64 = 0 as i64;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        device = (((*(filep)).private_data) as *mut kgsl_device);
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        gen8_dev = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
        nc_overrides = (*(gen8_dev)).nc_overrides;
        ret = ((22 as i32)).wrapping_neg();
        size = (0 as i64);
        if (!(!(nc_overrides).is_null())) {
            return (0 as i64);
        }
        if ((((len) >= ((4096 as u64)))) || (((len) == ((0 as u64))))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), len)) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(buf).wrapping_offset((len) as isize)) = (0 as u8);
        size = ((sscanf(((buf) as *const u8), ((b"0x%x:0x%x\0".as_ptr()) as *const u8), (((&raw mut (offset))) as *mut u32), (((&raw mut (val))) as *mut u32))) as i64);
        if ((size) == ((0 as i64))) {
            break '__lbl_err;
        }
        size = (0 as i64);
        mutex_lock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !((((*(nc_overrides).wrapping_offset((i) as isize))).offset) != 0) { break '__kf_loop_1; }
                if ((((*(nc_overrides).wrapping_offset((i) as isize))).offset) == (offset)) {
                    ((*(nc_overrides).wrapping_offset((i) as isize))).val = val;
                    ((*(nc_overrides).wrapping_offset((i) as isize))).set = ((1 as i32)) != 0;
                    size = ((len) as i64);
                    break '__kf_loop_1;
                }
            }
        }
        mutex_unlock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
        if ((size) > ((0 as i64))) {
            ret = adreno_power_cycle({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, Some(nc_override_cb), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (!((ret) != 0)) {
                ret = ((size) as i32);
            }
        }
    } // label: err
    kfree(((buf) as *const core::ffi::c_void));
    return ((ret) as i64);
    0 as i64
}

// source line 609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_cp_init_cmds(mut adreno_dev: *mut adreno_device, mut cmds: *mut u32) {
    let mut i: u32 = (0 as u32);
    let mut mask: u32 = (0 as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = cp_type7_packet((((23 as i32)) as u32), (((1 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((134217728 as u64)) as u32);
    { let __old = mask; let __nv = (__old | ((((1 as u64)) as u32))); mask = __nv; __nv };
    { let __old = mask; let __nv = (__old | ((((2 as u64)) as u32))); mask = __nv; __nv };
    { let __old = mask; let __nv = (__old | ((((8 as u64)) as u32))); mask = __nv; __nv };
    { let __old = mask; let __nv = (__old | ((((64 as u64)) as u32))); mask = __nv; __nv };
    { let __old = mask; let __nv = (__old | ((((256 as u64)) as u32))); mask = __nv; __nv };
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = cp_type7_packet((((72 as i32)) as u32), (((7 as i32)) as u32));
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = mask;
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((3 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((536870912 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((2 as i32)) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((*((*(adreno_dev)).pwrup_reglist)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((((*((*(adreno_dev)).pwrup_reglist)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32);
    (*(cmds).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((2147483648 as u64)) as u32);
}

// source line 654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_fenced_write(mut adreno_dev: *mut adreno_device, mut offset: u32, mut value: u32, mut mask: u32) -> i32 {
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

// source line 705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut freq: u64 = (*(gen8_core)).gmu_hub_clk_freq;
    (*(adreno_dev)).highest_bank_bit = (*(gen8_core)).highest_bank_bit;
    (*(adreno_dev)).gmu_hub_clk_freq = (if (freq) != 0 { freq } else { (((150000000 as i32)) as u64) });
    (*(adreno_dev)).ahb_timeout_val = adreno_get_ahb_timeout_val(adreno_dev, (*(gen8_core)).noc_timeout_us);
    (*(adreno_dev)).bcl_data = (*(gen8_core)).bcl_data;
    (*(adreno_dev)).cooperative_reset = ((((*((*(adreno_dev)).gpucore)).features) & ((512 as u64)))) != 0;
    if ((of_fdt_get_ddrtype()) == ((7 as i32))) {
        (*(adreno_dev)).highest_bank_bit = (((14 as i32)) as u32);
    }
    gen8_crashdump_init(adreno_dev);
    (*(gen8_dev)).nc_overrides = (((&raw mut (gen8_nc_overrides))) as *mut gen8_nonctxt_overrides);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex), ((b"&gen8_dev->nc_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    debugfs_create_file_full(((b"nc_override\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (nc_override_fops))) as *const file_operations));
    return adreno_allocate_global(device, (((&raw mut (*(adreno_dev)).pwrup_reglist)) as *mut *mut kgsl_memdesc), (4096 as u64), (0 as u32), (0 as u64), (((64 as u64)) as u32), ((b"powerup_register_list\0".as_ptr()) as *const u8));
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_cx_timer_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut seed_val: u64 = 0 as u64;
    let mut tmr: u64 = 0 as u64;
    let mut skew: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *const u64))) as i32) })) != 0 {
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

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_get_gpu_feature_info(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut feature_fuse: u32 = (0 as u32);
    kgsl_regread(device, (((162816 as i32)) as u32), (((&raw mut (feature_fuse))) as *mut u32));
    (*(adreno_dev)).fastblend_enabled = (((((feature_fuse) as u64)) & ((1 as u64)))) != 0;
    (*(adreno_dev)).raytracing_enabled = (((((feature_fuse) as u64)) & ((4 as u64)))) != 0;
    if ((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0 {
        (*(adreno_dev)).lpac_enabled = (((((feature_fuse) as u64)) & ((2 as u64)))) != 0;
    }
    (*(adreno_dev)).feature_fuse = feature_fuse;
}

// source line 811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_host_aperture_set(mut adreno_dev: *mut adreno_device, mut pipe_id: u32, mut slice_id: u32, mut use_slice_id: u32) {
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    let mut aperture_val: u32 = (((((({ {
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
((((((pipe_id) as u64)) << (((12 as i32)) as u32))) & ((61440 as u64))) } }) | ({ {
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
((((((slice_id) as u64)) << (((16 as i32)) as u32))) & ((458752 as u64))) } }))) | ({ {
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
((((((use_slice_id) as u64)) << (((23 as i32)) as u32))) & ((8388608 as u64))) } }))) as u32);
    if (((*(gen8_dev)).aperture) == (aperture_val)) {
        return;
    }
    kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((2076 as i32)) as u32), aperture_val);
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    (*(gen8_dev)).aperture = aperture_val;
}

// source line 832
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_regread64_aperture(mut device: *mut kgsl_device, mut offsetwords_lo: u32, mut offsetwords_hi: u32, mut value: *mut u64, mut pipe: u32, mut slice_id: u32, mut use_slice_id: u32) {
    let mut val_lo: u32 = (0 as u32);
    let mut val_hi: u32 = (0 as u32);
    gen8_host_aperture_set({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, pipe, slice_id, use_slice_id);
    val_lo = kgsl_regmap_read((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), offsetwords_lo);
    val_hi = kgsl_regmap_read((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), offsetwords_hi);
    (*(value)) = ((((((val_hi) as u64)) << (((32 as i32)) as u32))) | (((val_lo) as u64)));
}

// source line 846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_regread_aperture(mut device: *mut kgsl_device, mut offsetwords: u32, mut value: *mut u32, mut pipe: u32, mut slice_id: u32, mut use_slice_id: u32) {
    gen8_host_aperture_set({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, pipe, slice_id, use_slice_id);
    (*(value)) = kgsl_regmap_read((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), offsetwords);
}

// source line 854
#[inline(always)]
unsafe extern "C" fn gen8_regwrite_aperture(mut device: *mut kgsl_device, mut offsetwords: u32, mut value: u32, mut pipe: u32, mut slice_id: u32, mut use_slice_id: u32) {
    gen8_host_aperture_set({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, pipe, slice_id, use_slice_id);
    kgsl_regmap_write((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), value, offsetwords);
}

// source line 863
unsafe extern "C" fn gen8_protect_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut regs: *const gen8_protected_regs = (*(gen8_core)).protected_regs;
    let mut count: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    gen8_regwrite_aperture(device, (((2126 as i32)) as u32), (((4294901771 as u64)) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
    gen8_regwrite_aperture(device, (((2126 as i32)) as u32), (((4294901771 as u64)) as u32), (((2 as i32)) as u32), (0 as u32), (0 as u32));
    if (*(adreno_dev)).lpac_enabled {
        gen8_regwrite_aperture(device, (((2126 as i32)) as u32), (((4294901771 as u64)) as u32), (((3 as i32)) as u32), (0 as u32), (0 as u32));
    }
    gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((*(regs).wrapping_offset((i) as isize))).reg) != 0) { break '__kf_loop_1; }
            count = ((((*(regs).wrapping_offset((i) as isize))).end).wrapping_sub(((*(regs).wrapping_offset((i) as isize))).start));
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
    { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
    gen8_regwrite_aperture(device, (((2223 as i32)) as u32), (((((({ {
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
((((((((*(regs).wrapping_offset((i) as isize))).noaccess) as u64)) << (((31 as i32)) as u32))) & ((2147483648 as u64))) } }))) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
    gen8_regwrite_aperture(device, (((2223 as i32)) as u32), (((((({ {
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
((((((((*(regs).wrapping_offset((i) as isize))).noaccess) as u64)) << (((31 as i32)) as u32))) & ((2147483648 as u64))) } }))) as u32), (((2 as i32)) as u32), (0 as u32), (0 as u32));
    if (*(adreno_dev)).lpac_enabled {
        gen8_regwrite_aperture(device, (((2223 as i32)) as u32), (((((({ {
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
((((((((*(regs).wrapping_offset((i) as isize))).noaccess) as u64)) << (((31 as i32)) as u32))) & ((2147483648 as u64))) } }))) as u32), (((3 as i32)) as u32), (0 as u32), (0 as u32));
    }
    gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
}

// source line 930
unsafe extern "C" fn gen8_nonctxt_regconfig(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut regs: *const gen8_nonctxt_regs = (*(gen8_core)).nonctxt_regs;
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    let mut i: u32 = 0 as u32;
    let mut pipe_id: u32 = 0 as u32;
    let mut pipe: u64 = 0 as u64;
    {
        pipe_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe_id; let __nv = (__old).wrapping_add(1); pipe_id = __nv; __old }; }
            if !(((pipe_id) <= ((((5 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((pipe_id) == ((((3 as i32)) as u32)))) && ((!(((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0)))) {
                continue '__kf_loop_1;
            } else {
                if ((((((pipe_id) == ((((4 as i32)) as u32)))) || (((pipe_id) == ((((5 as i32)) as u32)))))) && ((!(((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0)))) {
                    continue '__kf_loop_1;
                }
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !((((*(regs).wrapping_offset((i) as isize))).offset) != 0) { break '__kf_loop_2; }
                    pipe = ((((*(regs).wrapping_offset((i) as isize))).pipelines) as u64);
                    if (((generic_test_bit(((pipe_id) as u64), (((((&raw mut (pipe))) as *mut u64)) as *const u64))) as i32)) != 0 {
                        gen8_regwrite_aperture(device, ((*(regs).wrapping_offset((i) as isize))).offset, ((*(regs).wrapping_offset((i) as isize))).val, pipe_id, (0 as u32), (0 as u32));
                    }
                }
            }
        }
    }
    if (*(gen8_dev)).nc_overrides_enabled {
        let mut nc_overrides: *mut gen8_nonctxt_overrides = (*(gen8_dev)).nc_overrides;
        mutex_lock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
        {
            pipe_id = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = pipe_id; let __nv = (__old).wrapping_add(1); pipe_id = __nv; __old }; }
                if !(((pipe_id) <= ((((5 as i32)) as u32)))) { break '__kf_loop_3; }
                if ((((pipe_id) == ((((3 as i32)) as u32)))) && ((!(((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0)))) {
                    continue '__kf_loop_3;
                } else {
                    if ((((((pipe_id) == ((((4 as i32)) as u32)))) || (((pipe_id) == ((((5 as i32)) as u32)))))) && ((!(((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0)))) {
                        continue '__kf_loop_3;
                    }
                }
                {
                    i = (0 as u32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !((((*(nc_overrides).wrapping_offset((i) as isize))).offset) != 0) { break '__kf_loop_4; }
                        if (!(((*(nc_overrides).wrapping_offset((i) as isize))).set)) {
                            continue '__kf_loop_4;
                        }
                        pipe = ((((*(nc_overrides).wrapping_offset((i) as isize))).pipelines) as u64);
                        if (((generic_test_bit(((pipe_id) as u64), (((((&raw mut (pipe))) as *mut u64)) as *const u64))) as i32)) != 0 {
                            gen8_regwrite_aperture(device, ((*(nc_overrides).wrapping_offset((i) as isize))).offset, ((*(nc_overrides).wrapping_offset((i) as isize))).val, pipe_id, (0 as u32), (0 as u32));
                        }
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
    }
    gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
}

// source line 989
unsafe extern "C" fn gen8_hwcg_set(mut adreno_dev: *mut adreno_device, mut on: bool) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut value: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (((adreno_is_gen8_0_x_family(adreno_dev)) != 0) && ((((on) as i32)) != 0)) {
        kgsl_regwrite(device, (((267 as i32)) as u32), (((1794 as i32)) as u32));
    }
    if (!((*(adreno_dev)).hwcg_enabled)) {
        on = ((0 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(gen8_core)).ao_hwcg_count))) { break '__kf_loop_1; }
            gmu_core_regwrite(device, ((*((*(gen8_core)).ao_hwcg).wrapping_offset((i) as isize))).offset, (if (((on) as i32)) != 0 { ((*((*(gen8_core)).ao_hwcg).wrapping_offset((i) as isize))).val } else { (0 as u32) }));
        }
    }
    kgsl_regwrite(device, (((154 as i32)) as u32), (((1 as i32)) as u32));
    kgsl_regwrite(device, (((155 as i32)) as u32), (((if (((on) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32));
    if on {
        let mut retry: u32 = (((3 as i32)) as u32);
        kgsl_regwrite(device, (((156 as i32)) as u32), (((1 as i32)) as u32));
        '__kf_loop_2: loop {
            '__kf_dw_2: {
                udelay((((1 as i32)) as u64));
                kgsl_regread(device, (((159 as i32)) as u32), (((&raw mut (value))) as *mut u32));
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
        kgsl_regwrite(device, (((154 as i32)) as u32), (0 as u32));
    }
}

// source line 1033
unsafe extern "C" fn gen8_patch_pwrup_reglist(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    let mut reglist: [adreno_reglist_list; 3] = core::mem::zeroed::<[adreno_reglist_list; 3]>();
    let mut ptr: *mut core::ffi::c_void = (*((*(adreno_dev)).pwrup_reglist)).hostptr;
    let mut lock: *mut cpu_gpu_lock = ((ptr) as *mut cpu_gpu_lock);
    let mut items: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut pipe_id: u32 = 0 as u32;
    let mut dest: *mut u32 = (((((ptr) as *mut u8).wrapping_offset(((16u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
    let mut nc_overrides: *mut gen8_nonctxt_overrides = (*(gen8_dev)).nc_overrides;
    if (adreno_is_gen8_3_0(adreno_dev)) != 0 {
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen8_3_0_ifpc_pwrup_reglist))) as *const u32);
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((77 as u64)) as u32);
    } else {
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen8_ifpc_pwrup_reglist))) as *const u32);
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((81 as u64)) as u32);
    }
    cpu_gpu_lock::__fld_set_ifpc_list_len(((lock) as *mut cpu_gpu_lock), ((((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count) as u8));
    { let __old = items; let __nv = (__old).wrapping_add(1); items = __nv; __old };
    if (adreno_is_gen8_3_0(adreno_dev)) != 0 {
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen8_3_0_pwrup_reglist))) as *const u32);
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((19 as u64)) as u32);
    } else {
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).regs = (((&raw const (gen8_pwrup_reglist))) as *const u32);
        ((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((items) as isize))).count = (((22 as u64)) as u32);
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
            if ((((r) == ((((&raw const (gen8_ifpc_pwrup_reglist))) as *const u32)))) || (((r) == ((((&raw const (gen8_3_0_ifpc_pwrup_reglist))) as *const u32))))) {
                let mut cs_len: u32 = adreno_coresight_patch_pwrup_reglist(adreno_dev, dest);
                { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_ifpc_list_len(__bp as *const cpu_gpu_lock); let __nv = __old.wrapping_add(((cs_len) as u8)); cpu_gpu_lock::__fld_set_ifpc_list_len(__bp, __nv); __nv };
                { let __old = dest; let __nv = __old.wrapping_offset((((cs_len).wrapping_mul((((2 as i32)) as u32)))) as isize); dest = __nv; __nv };
            }
            mutex_lock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
            {
                j = (0 as u32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((*(nc_overrides).wrapping_offset((j) as isize))).offset))) { break '__kf_loop_3; }
                    let mut pipe: u64 = ((((*(nc_overrides).wrapping_offset((j) as isize))).pipelines) as u64);
                    if (!(((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (pipe))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (pipe))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (pipe))) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((((*(nc_overrides).wrapping_offset((j) as isize))).set) as i32)) != 0))) && ((((*(nc_overrides).wrapping_offset((j) as isize))).list_type) != 0)))) {
                        continue '__kf_loop_3;
                    }
                    if ((((((((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((i) as isize))).regs) == ((((&raw const (gen8_ifpc_pwrup_reglist))) as *const u32)))) || (((((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((i) as isize))).regs) == ((((&raw const (gen8_3_0_ifpc_pwrup_reglist))) as *const u32)))))) && (((((*(nc_overrides).wrapping_offset((j) as isize))).list_type) == ((((1 as i32)) as u32))))) {
                        (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = ((*(nc_overrides).wrapping_offset((j) as isize))).offset;
                        kgsl_regread(device, ((*(nc_overrides).wrapping_offset((j) as isize))).offset, { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old });
                        { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_ifpc_list_len(__bp as *const cpu_gpu_lock); let __nv = (__old).wrapping_add(1); cpu_gpu_lock::__fld_set_ifpc_list_len(__bp, __nv); __old };
                    } else {
                        if ((((((((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((i) as isize))).regs) == ((((&raw const (gen8_pwrup_reglist))) as *const u32)))) || (((((*((((&raw mut (reglist))) as *mut adreno_reglist_list)).wrapping_offset((i) as isize))).regs) == ((((&raw const (gen8_3_0_pwrup_reglist))) as *const u32)))))) && (((((*(nc_overrides).wrapping_offset((j) as isize))).list_type) == ((((2 as i32)) as u32))))) {
                            (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = ((*(nc_overrides).wrapping_offset((j) as isize))).offset;
                            kgsl_regread(device, ((*(nc_overrides).wrapping_offset((j) as isize))).offset, { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old });
                            { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_preemption_list_len(__bp as *const cpu_gpu_lock); let __nv = (__old).wrapping_add(1); cpu_gpu_lock::__fld_set_preemption_list_len(__bp, __nv); __old };
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
        }
    }
    (*(gen8_dev)).ext_pwrup_list_len = (0 as u16);
    {
        pipe_id = (((1 as i32)) as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = pipe_id; let __nv = (__old).wrapping_add(1); pipe_id = __nv; __old }; }
            if !(((pipe_id) <= ((((7 as i32)) as u32)))) { break '__kf_loop_4; }
            {
                i = (0 as u32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((29 as u64)))) { break '__kf_loop_5; }
                    let mut pipe: u64 = ((((*((((&raw const (gen8_0_0_pwrup_extlist))) as *const gen8_pwrup_extlist)).wrapping_offset((i) as isize))).pipelines) as u64);
                    if (!((((generic_test_bit(((pipe_id) as u64), (((((&raw mut (pipe))) as *mut u64)) as *const u64))) as i32)) != 0)) {
                        continue '__kf_loop_5;
                    }
                    if ((((pipe_id) == ((((3 as i32)) as u32)))) && ((!(((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0)))) {
                        continue '__kf_loop_5;
                    }
                    if ((((((pipe_id) == ((((4 as i32)) as u32)))) || (((pipe_id) == ((((5 as i32)) as u32)))))) && ((!(((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0)))) {
                        continue '__kf_loop_5;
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
((((((pipe_id) as u64)) << (((12 as i32)) as u32))) & ((61440 as u64))) } }) as u32);
                    (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = ((*((((&raw const (gen8_0_0_pwrup_extlist))) as *const gen8_pwrup_extlist)).wrapping_offset((i) as isize))).offset;
                    gen8_regread_aperture(device, ((*((((&raw const (gen8_0_0_pwrup_extlist))) as *const gen8_pwrup_extlist)).wrapping_offset((i) as isize))).offset, { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old }, pipe_id, (0 as u32), (0 as u32));
                    { let __lp = ((&raw mut (*(gen8_dev)).ext_pwrup_list_len)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
    {
        pipe_id = (((1 as i32)) as u32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = pipe_id; let __nv = (__old).wrapping_add(1); pipe_id = __nv; __old }; }
            if !(((pipe_id) <= ((((2 as i32)) as u32)))) { break '__kf_loop_6; }
            {
                i = (0 as u32);
                let mut __kf_first_7: bool = true;
                '__kf_loop_7: loop {
                    if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((*(nc_overrides).wrapping_offset((i) as isize))).offset))) { break '__kf_loop_7; }
                    let mut pipe: u64 = ((((*(nc_overrides).wrapping_offset((i) as isize))).pipelines) as u64);
                    if (!((((((((generic_test_bit(((pipe_id) as u64), (((((&raw mut (pipe))) as *mut u64)) as *const u64))) as i32)) != 0) && ((((((*(nc_overrides).wrapping_offset((i) as isize))).set) as i32)) != 0))) && ((((*(nc_overrides).wrapping_offset((i) as isize))).list_type) != 0)))) {
                        continue '__kf_loop_7;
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
((((((pipe_id) as u64)) << (((12 as i32)) as u32))) & ((61440 as u64))) } }) as u32);
                    (*({ let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old })) = ((*(nc_overrides).wrapping_offset((i) as isize))).offset;
                    gen8_regread_aperture(device, ((*(nc_overrides).wrapping_offset((i) as isize))).offset, { let __old = dest; let __nv = (__old).wrapping_offset(1); dest = __nv; __old }, pipe_id, (0 as u32), (0 as u32));
                    { let __lp = ((&raw mut (*(gen8_dev)).ext_pwrup_list_len)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(gen8_dev)).nc_mutex)) as *mut mutex));
    gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
    cpu_gpu_lock::__fld_set_dynamic_list_len(((lock) as *mut cpu_gpu_lock), (*(gen8_dev)).ext_pwrup_list_len);
}

// source line 1188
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
    kgsl_regwrite(device, (((15362 as i32)) as u32), (((((((((({ {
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
((((((gpu_scid) as u64)) << (((24 as i32)) as u32))) & ((1056964608 as u64))) } }) | ({ {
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
((((((gpu_scid) as u64)) << (((18 as i32)) as u32))) & ((16515072 as u64))) } }))) | ({ {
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
((((((gpu_scid) as u64)) << (((12 as i32)) as u32))) & ((258048 as u64))) } }))) | ({ {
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
((((((gpu_scid) as u64)) << (((6 as i32)) as u32))) & ((4032 as u64))) } }))) | ({ {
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
((((gpu_scid) as u64)) & ((63 as u64))) } }))) as u32));
    kgsl_regwrite(device, (((15361 as i32)) as u32), (((((((({ {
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
((((((gpu_scid) as u64)) << (((10 as i32)) as u32))) & ((64512 as u64))) } }) | ({ {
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
((((((gpu_scid) as u64)) << (((16 as i32)) as u32))) & ((4128768 as u64))) } }))) | ({ {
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
((((((gpu_scid) as u64)) << (((22 as i32)) as u32))) & ((264241152 as u64))) } }))) | ((256 as u64)))) as u32));
}

// source line 1216
unsafe extern "C" fn _llc_gpuhtw_slice_activate(mut adreno_dev: *mut adreno_device) {
    if (((((IS_ERR_OR_NULL((((*(adreno_dev)).gpuhtw_llc_slice) as *const core::ffi::c_void))) as i32)) != 0) || ((!((*(adreno_dev)).gpuhtw_llc_slice_enable)))) {
        return;
    }
    llcc_slice_activate((((*(adreno_dev)).gpuhtw_llc_slice) as *mut llcc_slice_desc));
}

// source line 1225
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

// source line 1240
unsafe extern "C" fn gen8_get_uche_trap_base() -> u64 {
    return (562949953417216 as u64);
}

// source line 1285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_enable_ahb_timeout_detection(mut adreno_dev: *mut adreno_device) {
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

// source line 1303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut mal: u32 = 0 as u32;
    let mut pipe_id: u32 = 0 as u32;
    let mut mode: u32 = (0 as u32);
    let mut mode2: u32 = (0 as u32);
    let mut rgb565_predicator: u32 = (0 as u32);
    let mut amsbc: u32 = (0 as u32);
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    let mut hbb_lo: u32 = (((1 as i32)) as u32);
    let mut hbb_hi: u32 = (0 as u32);
    let mut hbb: u32 = (((1 as i32)) as u32);
    let mut pwrup_lock: *mut cpu_gpu_lock = (((*((*(adreno_dev)).pwrup_reglist)).hostptr) as *mut cpu_gpu_lock);
    let mut uche_trap_base: u64 = gen8_get_uche_trap_base();
    let mut rgba8888_lossless: u32 = (0 as u32);
    let mut fp16compoptdis: u32 = (0 as u32);
    let mut is_current_rt: i32 = ((rt_task(get_current())) as i32);
    let mut nice: i32 = task_nice(((get_current()) as *const task_struct));
    (*(gen8_dev)).aperture = (!((0 as u32)));
    if (!((is_current_rt) != 0)) {
        sched_set_fifo(get_current());
    }
    ((*(device)).regmap).use_relaxed = ((0 as i32)) != 0;
    kgsl_regwrite(device, (((414 as i32)) as u32), (4294967295 as u32));
    kgsl_regwrite(device, (((3848 as i32)) as u32), (((((*(adreno_dev)).uche_gmem_base) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((3849 as i32)) as u32), (((((((*(adreno_dev)).uche_gmem_base) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((44560 as i32)) as u32), (((((*(adreno_dev)).uche_gmem_base) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((44561 as i32)) as u32), (((((((*(adreno_dev)).uche_gmem_base) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    if (*(adreno_dev)).lpac_enabled {
        gen8_regwrite_aperture(device, (((36362 as i32)) as u32), (((201326592 as i32)) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
        kgsl_regwrite(device, (((3850 as i32)) as u32), (((((*(adreno_dev)).uche_gmem_base) & ((((4294967295 as u32)) as u64)))) as u32));
        kgsl_regwrite(device, (((3851 as i32)) as u32), (((((((*(adreno_dev)).uche_gmem_base) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
        kgsl_regwrite(device, (((44562 as i32)) as u32), (((((*(adreno_dev)).uche_gmem_base) & ((((4294967295 as u32)) as u64)))) as u32));
        kgsl_regwrite(device, (((44563 as i32)) as u32), (((((((*(adreno_dev)).uche_gmem_base) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    }
    kgsl_regwrite(device, (((3592 as i32)) as u32), ((((uche_trap_base) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((3593 as i32)) as u32), ((((((uche_trap_base) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((3590 as i32)) as u32), ((((uche_trap_base) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((3591 as i32)) as u32), ((((((uche_trap_base) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    if ((((((cpu_gpu_lock::__fld_get_dynamic_list_len(((pwrup_lock) as *const cpu_gpu_lock))) as i32)).wrapping_sub((((*(gen8_dev)).ext_pwrup_list_len) as i32)))) > ((0 as i32))) {
        kgsl_regwrite(device, (((1120 as i32)) as u32), (((1 as i32)) as u32));
        kgsl_regwrite(device, (((1280 as i32)) as u32), (((1 as i32)) as u32));
    }
    kgsl_regwrite(device, (((130113 as i32)) as u32), (((4 as u64)) as u32));
    if (*(adreno_dev)).bcl_enabled {
        kgsl_regrmw(device, (((130113 as i32)) as u32), (((65280 as u64)) as u32), (((9728 as u64)) as u32));
    }
    if (of_property_read_u32(((((*((*(device)).pdev)).dev).of_node) as *const device_node), ((b"qcom,min-access-length\0".as_ptr()) as *const u8), (((&raw mut (mal))) as *mut u32))) != 0 {
        mal = (((32 as i32)) as u32);
    }
    of_property_read_u32(((((*((*(device)).pdev)).dev).of_node) as *const device_node), ((b"qcom,ubwc-mode\0".as_ptr()) as *const u8), (((&raw mut (mode))) as *mut u32));
    match ((mode) as i128) {
        5 => '__kf_sw_1: {
            amsbc = (((1 as i32)) as u32);
            rgb565_predicator = (((1 as i32)) as u32);
            mode2 = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            amsbc = (((1 as i32)) as u32);
            rgb565_predicator = (((1 as i32)) as u32);
            fp16compoptdis = (((1 as i32)) as u32);
            rgba8888_lossless = (((1 as i32)) as u32);
            mode2 = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            amsbc = (((1 as i32)) as u32);
            mode2 = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (!(({ let mut __ret_warn_on: i32 = (((!((!((!(((*(adreno_dev)).highest_bank_bit) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen8_132();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0)) {
        hbb = (((*(adreno_dev)).highest_bank_bit).wrapping_sub((((13 as i32)) as u32)));
        hbb_lo = ((hbb) & ((((3 as i32)) as u32)));
        hbb_hi = ((((hbb) >> (((2 as i32)) as u32))) & ((((1 as i32)) as u32)));
    }
    mal = (((if ((mal) == ((((64 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
    gen8_regwrite_aperture(device, (((34560 as i32)) as u32), (({ {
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
((((((hbb) as u64)) << (((5 as i32)) as u32))) & ((480 as u64))) } }) as u32), (((2 as i32)) as u32), (0 as u32), (0 as u32));
    gen8_regwrite_aperture(device, (((34560 as i32)) as u32), (({ {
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
((((((hbb) as u64)) << (((5 as i32)) as u32))) & ((480 as u64))) } }) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
    gen8_regwrite_aperture(device, (((36360 as i32)) as u32), (((({ {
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
((((((hbb_hi) as u64)) << (((3 as i32)) as u32))) & ((8 as u64))) } }) | ({ {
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
((((((hbb_lo) as u64)) << (((1 as i32)) as u32))) & ((6 as u64))) } }))) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
    gen8_regwrite_aperture(device, (((36608 as i32)) as u32), (((((((((((({ {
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
((((((mode2) as u64)) << (((15 as i32)) as u32))) & ((229376 as u64))) } }) | ({ {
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
((((((rgba8888_lossless) as u64)) << (((4 as i32)) as u32))) & ((16 as u64))) } }))) | ({ {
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
((((((fp16compoptdis) as u64)) << (((3 as i32)) as u32))) & ((8 as u64))) } }))) | ({ {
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
((((((rgb565_predicator) as u64)) << (((2 as i32)) as u32))) & ((4 as u64))) } }))) | ({ {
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
((((((amsbc) as u64)) << (((1 as i32)) as u32))) & ((2 as u64))) } }))) | ({ {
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
((((mal) as u64)) & ((1 as u64))) } }))) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
    gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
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
((((((hbb_hi) as u64)) << (((10 as i32)) as u32))) & ((3072 as u64))) } }) | ((32 as u64)))) | ({ {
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
((((((mal) as u64)) << (((3 as i32)) as u32))) & ((8 as u64))) } }))) | ({ {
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
    kgsl_regwrite(device, (((46596 as i32)) as u32), (((((({ {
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
((((((hbb_hi) as u64)) << (((4 as i32)) as u32))) & ((16 as u64))) } }) | ({ {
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
((((((mal) as u64)) << (((3 as i32)) as u32))) & ((8 as u64))) } }))) | ({ {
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
    kgsl_regmap_multi_write((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((&raw const (gen8_0_0_bicubic_regs))) as *const kgsl_regmap_list), (((19 as u64)) as i32));
    kgsl_regwrite(device, (((3601 as i32)) as u32), (((((128 as u64)) | ({ {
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
(((((*(adreno_dev)).uche_client_pf) as u64)) & ((127 as u64))) } }))) as u32));
    gen8_nonctxt_regconfig(adreno_dev);
    kgsl_regwrite(device, (((47 as i32)) as u32), (((((1073741824 as u64)) | ({ {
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
(((((*(gen8_core)).hang_detect_cycles) as u64)) & ((268435455 as u64))) } }))) as u32));
    kgsl_regwrite(device, (((1423 as i32)) as u32), (((1073741824 as u64)) as u32));
    if adreno_is_preemption_enabled(adreno_dev) {
        gen8_regwrite_aperture(device, (((36432 as i32)) as u32), (((1 as i32)) as u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
    }
    kgsl_regwrite(device, (((146190 as i32)) as u32), (4278190080 as u32));
    kgsl_regrmw(device, (((130112 as i32)) as u32), (((255 as i32)) as u32), (((32 as i32)) as u32));
    kgsl_regwrite(device, (((130064 as i32)) as u32), (((1 as i32)) as u32));
    gen8_protect_init(adreno_dev);
    _llc_configure_gpu_scid(adreno_dev);
    _llc_gpuhtw_slice_activate(adreno_dev);
    {
        pipe_id = (((1 as i32)) as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = pipe_id; let __nv = (__old).wrapping_add(1); pipe_id = __nv; __old }; }
            if !(((pipe_id) <= ((((7 as i32)) as u32)))) { break '__kf_loop_2; }
            if ((((pipe_id) == ((((3 as i32)) as u32)))) && ((!(((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0)))) {
                continue '__kf_loop_2;
            }
            if ((((((pipe_id) == ((((4 as i32)) as u32)))) || (((pipe_id) == ((((5 as i32)) as u32)))))) && ((!(((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0)))) {
                continue '__kf_loop_2;
            }
            gen8_regwrite_aperture(device, (((2125 as i32)) as u32), (((if ((pipe_id) == ((((1 as i32)) as u32))) { (111 as u64) } else { (15 as u64) })) as u32), pipe_id, (0 as u32), (0 as u32));
            gen8_regwrite_aperture(device, (((2232 as i32)) as u32), (((132661119 as u64)) as u32), pipe_id, (0 as u32), (0 as u32));
            gen8_regwrite_aperture(device, (((2228 as i32)) as u32), (((1919 as u64)) as u32), pipe_id, (0 as u32), (0 as u32));
        }
    }
    gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
    kgsl_regwrite(device, (((2230 as i32)) as u32), (((8323199 as u64)) as u32));
    _set_secvid(device);
    gen8_hwcg_set(adreno_dev, ((1 as i32)) != 0);
    if (((!((*(adreno_dev)).patch_reglist))) && ((((*((*(adreno_dev)).pwrup_reglist)).gpuaddr) != ((0 as u64))))) {
        gen8_patch_pwrup_reglist(adreno_dev);
        (*(adreno_dev)).patch_reglist = ((1 as i32)) != 0;
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    ((*(device)).regmap).use_relaxed = ((1 as i32)) != 0;
    if (!((is_current_rt) != 0)) {
        sched_set_normal(get_current(), nice);
    }
    return (0 as i32);
}

// source line 1547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_rdpm_mx_freq_update(mut gmu: *mut gen8_gmu_device, mut freq: u32) {
    if !((*(gmu)).rdpm_mx_virt).is_null() {
        writel_relaxed({ let __a: u32 = freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((((((*(gmu)).rdpm_mx_virt) as *mut u8).wrapping_offset(((3840 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 1560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_rdpm_cx_freq_update(mut gmu: *mut gen8_gmu_device, mut freq: u32) {
    if !((*(gmu)).rdpm_cx_virt).is_null() {
        writel_relaxed({ let __a: u32 = freq; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((((((*(gmu)).rdpm_cx_virt) as *mut u8).wrapping_offset(((3860 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
}

// source line 1573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_scm_gpu_init_cx_regs(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gpu_req: u32 = (((1 as u64)) as u32);
    let mut ret: i32 = 0 as i32;
    if ((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0 {
        { let __old = gpu_req; let __nv = (__old | ((((2 as u64)) as u32))); gpu_req = __nv; __nv };
    }
    if ((((*((*(adreno_dev)).gpucore)).features) & ((1048576 as u64)))) != 0 {
        { let __old = gpu_req; let __nv = (__old | ((((4 as u64)) as u32))); gpu_req = __nv; __nv };
    }
    { let __old = gpu_req; let __nv = (__old | ((((8 as u64)) as u32))); gpu_req = __nv; __nv };
    ret = kgsl_scm_gpu_init_regs((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), gpu_req);
    if (((!((ret) != 0))) && (((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0)) {
        (*(adreno_dev)).bcl_enabled = ((1 as i32)) != 0;
    }
    if (((!((ret) != 0))) && (((((*((*(adreno_dev)).gpucore)).features) & ((1048576 as u64)))) != 0)) {
        (*(adreno_dev)).clx_enabled = ((1 as i32)) != 0;
    }
    return (if ((ret) == (((95 as i32)).wrapping_neg())) { (0 as i32) } else { ret });
}

// source line 1608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_spin_idle_debug(mut adreno_dev: *mut adreno_device, mut str: *const u8) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rptr: u32 = 0 as u32;
    let mut wptr: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut intstatus: u32 = 0 as u32;
    let mut global_status: u32 = 0 as u32;
    { {
}
_dev_err((((*(device)).dev) as *const device), str);
 };
    kgsl_regread(device, (((2054 as i32)) as u32), (((&raw mut (rptr))) as *mut u32));
    kgsl_regread(device, (((2055 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
    kgsl_regread(device, (((18 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regread(device, (((106 as i32)) as u32), (((&raw mut (intstatus))) as *mut u32));
    kgsl_regread(device, (((2229 as i32)) as u32), (((&raw mut (global_status))) as *mut u32));
    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"rb=%d pos=%X/%X rbbm_status=%8.8X int_0_status=%8.8X global_status=%8.8X\n\0".as_ptr()) as *const u8), (if !((*(adreno_dev)).cur_rb).is_null() { (*((*(adreno_dev)).cur_rb)).id } else { ((1 as i32)).wrapping_neg() }), rptr, wptr, status, intstatus, global_status);
 };
    kgsl_device_snapshot(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((0 as i32)) != 0);
}

// source line 1638
unsafe extern "C" fn gen8_send_cp_init(mut adreno_dev: *mut adreno_device, mut rb: *mut adreno_ringbuffer) -> i32 {
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    cmds = adreno_ringbuffer_allocspace(rb, (((10 as i32)) as u32));
    if __kforge_is_err(((cmds) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((cmds) as *const core::ffi::c_void))) as i32);
    }
    gen8_cp_init_cmds(adreno_dev, cmds);
    ret = gen8_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
    if (ret) != 0 {
        gen8_spin_idle_debug(adreno_dev, ((b"CP initialization failed to idle\n\0".as_ptr()) as *const u8));
        (*(rb)).wptr = (0 as u32);
        (*(rb))._wptr = (0 as u32);
    }
    return ret;
}

// source line 1665
unsafe extern "C" fn gen8_post_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rb: *mut adreno_ringbuffer = (*(adreno_dev)).cur_rb;
    let mut preempt: *mut adreno_preemption = (((&raw mut (*(adreno_dev)).preempt)) as *mut adreno_preemption);
    let mut kmd_postamble_addr: u64 = 0 as u64;
    if (!(adreno_is_preemption_enabled(adreno_dev))) {
        return (0 as i32);
    }
    kmd_postamble_addr = (((*((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).scratch)).gpuaddr).wrapping_add((800 as u64)));
    gen8_preemption_prepare_postamble(adreno_dev);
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
    ret = gen8_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
    if (!((ret) != 0)) {
        ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
        if (ret) != 0 {
            gen8_spin_idle_debug(adreno_dev, ((b"hw preemption initialization failed to idle\n\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 1720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_rb_start(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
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
    gen8_preemption_start(adreno_dev);
    rb = (*(adreno_dev)).cur_rb;
    addr = (((*((*(device)).scratch)).gpuaddr).wrapping_add((((((*(rb)).id) as u64)).wrapping_mul((32u64)))));
    kgsl_regwrite(device, (((2052 as i32)) as u32), ((((addr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2053 as i32)) as u32), ((((((addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    addr = (((*((*(device)).scratch)).gpuaddr).wrapping_add((((((((*(rb)).id) as u64)).wrapping_mul((32u64)))).wrapping_add((4 as u64)))));
    kgsl_regwrite(device, (((2056 as i32)) as u32), ((((addr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2057 as i32)) as u32), ((((((addr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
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
    kgsl_regwrite(device, (((2070 as i32)) as u32), (((((*((*(fw)).memdesc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2071 as i32)) as u32), (((((((*((*(fw)).memdesc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2069 as i32)) as u32), (((1 as i32)) as u32));
    ret = gen8_send_cp_init(adreno_dev, rb);
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_zap_shader_load(adreno_dev, (*(gen8_core)).zap_name);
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
        ret = gen8_ringbuffer_submit(rb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_submit_time));
        if (!((ret) != 0)) {
            ret = adreno_spin_idle(adreno_dev, (((2000 as i32)) as u32));
            if (ret) != 0 {
                gen8_spin_idle_debug(adreno_dev, ((b"Switch to unsecure failed to idle\n\0".as_ptr()) as *const u8));
                return ret;
            }
        }
    }
    return gen8_post_start(adreno_dev);
}

// source line 1813
unsafe extern "C" fn gen8_gpu_keepalive(mut adreno_dev: *mut adreno_device, mut state: bool) {
    gmu_core_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((128996 as i32)) as u32), ((state) as u32));
}

// source line 1820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_hw_isidle(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut reg: u32 = 0 as u32;
    gmu_core_regread(device, (((146188 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    return ((if (((((reg) as u64)) & ((8388608 as u64)))) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
}

// source line 1831
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_microcode_read(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut sqe_fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    return adreno_get_firmware(adreno_dev, (*(gen8_core)).sqefw_name, sqe_fw);
}

// source line 1839
unsafe extern "C" fn gen8_get_cp_hwfault_status(mut adreno_dev: *mut adreno_device, mut status: u32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hw_status: u32 = 0 as u32;
    let mut pipe_id: u32 = (0 as u32);
    let mut table: [*const u8; 11] = { let mut __init: [*const u8; 11] = core::mem::zeroed();
__init[0] = ((b"RBFAULT\0".as_ptr()) as *const u8);
__init[1] = ((b"IB1FAULT\0".as_ptr()) as *const u8);
__init[2] = ((b"IB2FAULT\0".as_ptr()) as *const u8);
__init[4] = ((b"SDSFAULT\0".as_ptr()) as *const u8);
__init[5] = ((b"MRGFAULT\0".as_ptr()) as *const u8);
__init[6] = ((b"VSDFAULT\0".as_ptr()) as *const u8);
__init[8] = ((b"SQEREADBRUSTOVF\0".as_ptr()) as *const u8);
__init[9] = ((b"EVENTENGINEOVF\0".as_ptr()) as *const u8);
__init[10] = ((b"UCODEERROR\0".as_ptr()) as *const u8);
__init };
    match ((status) as i128) {
        1 => '__kf_sw_1: {
            pipe_id = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            pipe_id = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            pipe_id = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            pipe_id = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            pipe_id = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            pipe_id = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            pipe_id = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => {}
    }
    gen8_regread_aperture(device, (((2227 as i32)) as u32), (((&raw mut (hw_status))) as *mut u32), pipe_id, (0 as u32), (0 as u32));
    gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_get_cp_hwfault_status\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP HW Fault pipe_id:%u %s\n\0".as_ptr()) as *const u8), pipe_id, (if ((((hw_status) as u64)) < ((11 as u64))) { (*((((&raw mut (table))) as *const *const u8)).wrapping_offset((hw_status) as isize)) } else { ((b"UNKNOWN\0".as_ptr()) as *const u8) }));
 };
        }
    }
}

// source line 1889
unsafe extern "C" fn gen8_get_cp_swfault_status(mut adreno_dev: *mut adreno_device, mut status: u32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut sw_status: u32 = 0 as u32;
    let mut status1: u32 = 0 as u32;
    let mut opcode: u32 = 0 as u32;
    let mut pipe_id: u32 = (0 as u32);
    let mut table: [*const u8; 27] = { let mut __init: [*const u8; 27] = core::mem::zeroed();
__init[0] = ((b"CSFRBWRAP\0".as_ptr()) as *const u8);
__init[1] = ((b"CSFIB1WRAP\0".as_ptr()) as *const u8);
__init[2] = ((b"CSFIB2WRAP\0".as_ptr()) as *const u8);
__init[3] = ((b"CSFIB3WRAP\0".as_ptr()) as *const u8);
__init[4] = ((b"SDSWRAP\0".as_ptr()) as *const u8);
__init[5] = ((b"MRBWRAP\0".as_ptr()) as *const u8);
__init[6] = ((b"VSDWRAP\0".as_ptr()) as *const u8);
__init[8] = ((b"OPCODEERROR\0".as_ptr()) as *const u8);
__init[9] = ((b"VSDPARITYERROR\0".as_ptr()) as *const u8);
__init[10] = ((b"REGISTERPROTECTIONERROR\0".as_ptr()) as *const u8);
__init[11] = ((b"ILLEGALINSTRUCTION\0".as_ptr()) as *const u8);
__init[12] = ((b"SMMUFAULT\0".as_ptr()) as *const u8);
__init[13] = ((b"VBIFRESPCLIENT\0".as_ptr()) as *const u8);
__init[19] = ((b"VBIFRESPTYPE\0".as_ptr()) as *const u8);
__init[21] = ((b"VBIFRESPREAD\0".as_ptr()) as *const u8);
__init[22] = ((b"VBIFRESP\0".as_ptr()) as *const u8);
__init[23] = ((b"RTWROVF\0".as_ptr()) as *const u8);
__init[24] = ((b"LRZRTWROVF\0".as_ptr()) as *const u8);
__init[25] = ((b"LRZRTREFCNTOVF\0".as_ptr()) as *const u8);
__init[26] = ((b"LRZRTCLRRESMISS\0".as_ptr()) as *const u8);
__init };
    match ((status) as i128) {
        65536 => '__kf_sw_1: {
            pipe_id = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        131072 => '__kf_sw_1: {
            pipe_id = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        262144 => '__kf_sw_1: {
            pipe_id = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        524288 => '__kf_sw_1: {
            pipe_id = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        1048576 => '__kf_sw_1: {
            pipe_id = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        2097152 => '__kf_sw_1: {
            pipe_id = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        4194304 => '__kf_sw_1: {
            pipe_id = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => {}
    }
    gen8_regread_aperture(device, (((2231 as i32)) as u32), (((&raw mut (sw_status))) as *mut u32), pipe_id, (0 as u32), (0 as u32));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_get_cp_swfault_status\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP SW Fault pipe_id: %u %s\n\0".as_ptr()) as *const u8), pipe_id, (if ((((sw_status) as u64)) < ((27 as u64))) { (*((((&raw mut (table))) as *const *const u8)).wrapping_offset((sw_status) as isize)) } else { ((b"UNKNOWN\0".as_ptr()) as *const u8) }));
 };
        }
    }
    if (((((sw_status) as u64)) & ((256 as u64)))) != 0 {
        gen8_regwrite_aperture(device, (((2288 as i32)) as u32), (((1 as i32)) as u32), pipe_id, (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2289 as i32)) as u32), (((&raw mut (opcode))) as *mut u32), pipe_id, (0 as u32), (0 as u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_get_cp_swfault_status\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP opcode error interrupt | opcode=0x%8.8x\n\0".as_ptr()) as *const u8), opcode);
 };
            }
        }
    }
    if (((((sw_status) as u64)) & ((1024 as u64)))) != 0 {
        gen8_regread_aperture(device, (((2127 as i32)) as u32), (((&raw mut (status1))) as *mut u32), pipe_id, (0 as u32), (0 as u32));
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_get_cp_swfault_status\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP | Protected mode error | %s | addr=%lx | status=%x\n\0".as_ptr()) as *const u8), (if ({ {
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
((((((status1) as u64)) & ((1048576 as u64)))) >> (((20 as i32)) as u32)) } }) != 0 { ((b"READ\0".as_ptr()) as *mut u8) } else { ((b"WRITE\0".as_ptr()) as *mut u8) }), { {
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
((((status1) as u64)) & ((262143 as u64))) } }, status1);
 };
            }
        }
    }
    gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
}

// source line 1969
unsafe extern "C" fn gen8_cp_hw_err_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut global_status: u32 = 0 as u32;
    let mut hw_fault: u32 = 0 as u32;
    let mut sw_fault: u32 = 0 as u32;
    kgsl_regread(device, (((2229 as i32)) as u32), (((&raw mut (global_status))) as *mut u32));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_cp_hw_err_callback\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP fault int_status_global=0x%x\n\0".as_ptr()) as *const u8), global_status);
 };
        }
    }
    hw_fault = (({ {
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
((((global_status) as u64)) & ((127 as u64))) } }) as u32);
    sw_fault = (({ {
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
((((((global_status) as u64)) & ((8323072 as u64)))) >> (((16 as i32)) as u32)) } }) as u32);
    if (hw_fault) != 0 {
        gen8_get_cp_hwfault_status(adreno_dev, hw_fault);
    } else {
        if (sw_fault) != 0 {
            gen8_get_cp_swfault_status(adreno_dev, sw_fault);
        }
    }
}

// source line 1988
unsafe extern "C" fn gen8_err_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    match ((bit) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut err_details_0: u32 = 0 as u32;
                let mut err_details_1: u32 = 0 as u32;
                kgsl_regread(device, (((2112 as i32)) as u32), (((&raw mut (err_details_0))) as *mut u32));
                kgsl_regread(device, (((2113 as i32)) as u32), (((&raw mut (err_details_1))) as *mut u32));
                {
                    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_err_callback\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"CP: AHB bus error, CP_RL_ERROR_DETAILS_0:0x%x CP_RL_ERROR_DETAILS_1:0x%x\n\0".as_ptr()) as *const u8), err_details_0, err_details_1);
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_err_callback\0".as_ptr()) as *const u8))) != 0 {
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_err_callback\0".as_ptr()) as *const u8))) != 0 {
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_err_callback\0".as_ptr()) as *const u8))) != 0 {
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_err_callback\0".as_ptr()) as *const u8))) != 0 {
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
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_err_callback\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"TSB: Write error interrupt: Address: 0x%lx MID: %lu\n\0".as_ptr()) as *const u8), (((({ {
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_err_callback\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"Unknown interrupt %d\n\0".as_ptr()) as *const u8), bit);
 };
                }
            }
        },
    }
}

// source line 2047
unsafe extern "C" fn gen8_fault_block_uche(mut device: *mut kgsl_device, mut str: *mut u8, mut size: i32, mut lpac: bool) -> *const u8 {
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
            kgsl_regread(device, (((3601 as i32)) as u32), (((&raw mut (uche_client_id))) as *mut u32));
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
            if ((((uche_client_id) as u64)) >= ((17 as u64))) {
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

// source line 2103
unsafe extern "C" fn gen8_iommu_fault_block(mut device: *mut kgsl_device, mut fsynr1: u32) -> *const u8 {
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
            return gen8_fault_block_uche(device, (((&raw mut (str))) as *mut u8), (((36u64)) as i32), ((0 as i32)) != 0);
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
            return gen8_fault_block_uche(device, (((&raw mut (str))) as *mut u8), (((36u64)) as i32), ((1 as i32)) != 0);
        },
        9 => '__kf_sw_1: {
            return ((b"UCHE_HPAC\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    snprintf((((&raw mut (str))) as *mut u8), (36u64), ((b"Unknown (mid: %u)\0".as_ptr()) as *const u8), mid);
    return (((((&raw mut (str))) as *mut u8)) as *const u8);
}

// source line 2136
unsafe extern "C" fn gen8_cp_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    if adreno_is_preemption_enabled(adreno_dev) {
        gen8_preemption_trigger(adreno_dev, ((1 as i32)) != 0);
    }
    adreno_scheduler_queue(adreno_dev);
}

// source line 2149
unsafe extern "C" fn gen8_gpc_err_int_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"RBBM: GPC error\n\0".as_ptr()) as *const u8));
 };
    adreno_irqctrl(adreno_dev, (0 as i32));
    adreno_scheduler_fault(adreno_dev, (((1 as u64)) as u32));
}

// source line 2171
unsafe extern "C" fn gen8_swfuse_violation_callback(mut adreno_dev: *mut adreno_device, mut bit: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    kgsl_regread(device, (((113 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regwrite(device, (((114 as i32)) as u32), (0 as u32));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_swfuse_violation_callback\0".as_ptr()) as *const u8))) != 0 {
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

// source line 2245
unsafe extern "C" fn gen8_irq_poll_fence(mut adreno_dev: *mut adreno_device) -> i32 {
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
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_irq_poll_fence\0".as_ptr()) as *const u8))) != 0 {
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

// source line 2282
unsafe extern "C" fn gen8_hwsched_irq_handler(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    gen8_gpu_keepalive(adreno_dev, ((1 as i32)) != 0);
    kgsl_regread(device, (((106 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regwrite(device, (((97 as i32)) as u32), status);
    ret = adreno_irq_callbacks(adreno_dev, (((&raw const (gen8_irq_funcs))) as *const adreno_irq_funcs), status);
    trace_kgsl_gen8_irq_status(adreno_dev, status);
    if (!((((((adreno_gpu_fault(adreno_dev)) as u64)) & ((2 as u64)))) != 0)) {
        gen8_gpu_keepalive(adreno_dev, ((0 as i32)) != 0);
    }
    return ret;
}

// source line 2310
unsafe extern "C" fn gen8_irq_handler(mut adreno_dev: *mut adreno_device) -> u32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        ret = (0 as u32);
        gen8_gpu_keepalive(adreno_dev, ((1 as i32)) != 0);
        if (gen8_irq_poll_fence(adreno_dev)) != 0 {
            adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
            break '__lbl_done;
        }
        kgsl_regread(device, (((106 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        kgsl_regwrite(device, (((97 as i32)) as u32), status);
        ret = adreno_irq_callbacks(adreno_dev, (((&raw const (gen8_irq_funcs))) as *const adreno_irq_funcs), status);
        trace_kgsl_gen8_irq_status(adreno_dev, status);
    } // label: done
    if (!((((((adreno_gpu_fault(adreno_dev)) as u64)) & ((2 as u64)))) != 0)) {
        gen8_gpu_keepalive(adreno_dev, ((0 as i32)) != 0);
    }
    return ret;
    0 as u32
}

// source line 2344
unsafe extern "C" fn gen8_cx_host_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut status: u32 = 0 as u32;
    kgsl_regread(device, (((161844 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    kgsl_regwrite(device, (((161841 as i32)) as u32), status);
    if (((((status) as u64)) & ((2147483648 as u64)))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_cx_host_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU req freq %u from prev freq %u unsupported for speed_bin: %d, soc_code: 0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(device)).pwrctrl).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((((*(device)).pwrctrl).active_pwrlevel) as isize))).gpu_freq, ((*((((&raw mut ((*(device)).pwrctrl).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((((*(device)).pwrctrl).previous_pwrlevel) as isize))).gpu_freq, (*(device)).speed_bin, (*(device)).soc_code);
 };
        }
    }
    if (((((status) as u64)) & ((!((2147483648 as u64)))))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_cx_host_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unhandled CX MISC interrupts 0x%lx\n\0".as_ptr()) as *const u8), ((((status) as u64)) & ((!((2147483648 as u64))))));
 };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 2362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_probe_common(mut pdev: *mut platform_device, mut adreno_dev: *mut adreno_device, mut chipid: u32, mut gpucore: *const adreno_gpu_core) -> i32 {
    let mut gpudev: *const adreno_gpudev = (*(gpucore)).gpudev;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gen8_core: *const adreno_gen8_core = (({ {
}
(((((((gpucore) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_gen8_core) }) as *const adreno_gen8_core);
    let mut ret: i32 = 0 as i32;
    (*(adreno_dev)).gpucore = gpucore;
    (*(adreno_dev)).chipid = chipid;
    adreno_reg_offset_init((*(gpudev)).reg_offsets);
    (*(adreno_dev)).hwcg_enabled = ((1 as i32)) != 0;
    (*(adreno_dev)).uche_client_pf = (((1 as i32)) as u32);
    kgsl_pwrscale_fast_bus_hint((*(gen8_core)).fast_bus_hint);
    ((*(device)).pwrctrl).cx_cfg_gdsc_offset = (((156705 as i32)) as u32);
    ((*(device)).pwrctrl).rt_bus_hint = (*(gen8_core)).rt_bus_hint;
    (*(device)).cx_host_irq_num = kgsl_request_irq_optional(pdev, ((b"cx_host_irq\0".as_ptr()) as *const u8), Some(gen8_cx_host_irq_handler), ((device) as *mut core::ffi::c_void));
    ret = adreno_device_probe(pdev, adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    if adreno_preemption_feature_set(adreno_dev) {
        ((*(adreno_dev)).preempt).preempt_level = (*(gen8_core)).preempt_level;
        ((*(adreno_dev)).preempt).skipsaverestore = ((1 as i32)) != 0;
        ((*(adreno_dev)).preempt).usesgmem = ((1 as i32)) != 0;
        set_bit((((9 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    }
    debugfs_create_file_full(((b"acd_calibrate\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (acd_cal_fops))) as *const file_operations));
    gen8_coresight_init(adreno_dev);
    (*(device)).snapshot_ctxt_record_size = (((if ((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0 { (147456 as i32) } else { (131072 as i32) })) as u64);
    return (0 as i32);
}

// source line 2436
unsafe extern "C" fn _get_pipeid(mut groupid: u32) -> u32 {
    match ((groupid) as i128) {
        45 | 46 | 47 | 51 | 52 | 53 | 54 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 | 3 | 4 | 5 | 24 | 26 | 6 | 7 | 25 | 11 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 2478
unsafe extern "C" fn gen8_acquire_cp_semaphore(mut adreno_dev: *mut adreno_device) -> bool {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut sem: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((10 as i32)) as u32)))) { break '__kf_loop_1; }
            kgsl_regwrite(device, (((2085 as i32)) as u32), (((256 as u64)) as u32));
            {
                {
                }
                core::arch::asm!("dsb sy", options(nostack));
            }
            kgsl_regread(device, (((2085 as i32)) as u32), (((&raw mut (sem))) as *mut u32));
            if (sem) != 0 {
                return ((1 as i32)) != 0;
            }
            udelay((((10 as i32)) as u64));
        }
    }
    kgsl_regread(device, (((2085 as i32)) as u32), (((&raw mut (sem))) as *mut u32));
    if (!((sem) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2508
unsafe extern "C" fn gen8_release_cp_semaphore(mut adreno_dev: *mut adreno_device) {
    kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((2085 as i32)) as u32), (0 as u32));
}

// source line 2513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_perfcounter_remove(mut adreno_dev: *mut adreno_device, mut reg: *mut adreno_perfcount_register, mut groupid: u32) -> i32 {
    let mut counters: *const adreno_perfcounters = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcounters);
    let mut gen8_dev: *mut gen8_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_device);
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lock: *mut cpu_gpu_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_gpu_lock);
    let mut offset: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut last_offset: i32 = 0 as i32;
    let mut num_removed: i32 = 0 as i32;
    let mut start_offset: i32 = 0 as i32;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut pipe: u32 = 0 as u32;
    let mut perfcntr_list_len: u16 = 0 as u16;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    '__lbl_disable_perfcounter: {
        counters = (*((*(adreno_dev)).gpucore)).perfcounters;
        gen8_dev = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
        ptr = (*((*(adreno_dev)).pwrup_reglist)).hostptr;
        lock = ((ptr) as *mut cpu_gpu_lock);
        offset = ((((((((((cpu_gpu_lock::__fld_get_ifpc_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_add(((cpu_gpu_lock::__fld_get_preemption_list_len(((lock) as *const cpu_gpu_lock))) as i32)))).wrapping_mul((2 as i32)))).wrapping_add((((((*(gen8_dev)).ext_pwrup_list_len) as i32)).wrapping_mul((3 as i32)))))) as u32);
        start_offset = ((1 as i32)).wrapping_neg();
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
        perfcntr_list_len = ((((((cpu_gpu_lock::__fld_get_dynamic_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_sub((((*(gen8_dev)).ext_pwrup_list_len) as i32)))) as u16);
        if (!((perfcntr_list_len) != 0)) {
            return ((22 as i32)).wrapping_neg();
        }
        group = (((((*(counters)).groups).wrapping_offset((groupid) as isize))) as *const adreno_perfcount_group);
        if (!(((((*(group)).flags) & ((2 as u64)))) != 0)) {
            if ((((perfcntr_list_len) as i32)) != ((2 as i32))) {
                return (0 as i32);
            }
            if (kgsl_hwlock(lock)) != 0 {
                kgsl_hwunlock(lock);
                return ((16 as i32)).wrapping_neg();
            }
            break '__lbl_disable_perfcounter;
        }
        last_offset = ((((offset).wrapping_add(((((((perfcntr_list_len) as i32)).wrapping_mul((3 as i32)))) as u32)))) as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((((perfcntr_list_len) as i32)).wrapping_sub((2 as i32)))))) { break '__kf_loop_1; }
                if (((((*(data).wrapping_offset((((offset).wrapping_add((((1 as i32)) as u32)))) as isize))) == ((*(reg)).select))) && ((((*(data).wrapping_offset((offset) as isize))) == (pipe)))) {
                    start_offset = ((offset) as i32);
                    break '__kf_loop_1;
                }
                { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u32)); offset = __nv; __nv };
            }
        }
        if ((start_offset) == (((1 as i32)).wrapping_neg())) {
            return ((2 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < ((2 as i32)))) && (((*((((&raw mut (*(reg)).reg_dependency)) as *mut u32)).wrapping_offset((i) as isize))) != 0))) { break '__kf_loop_2; }
                { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u32)); offset = __nv; __nv };
            }
        }
        if (kgsl_hwlock(lock)) != 0 {
            kgsl_hwunlock(lock);
            return ((16 as i32)).wrapping_neg();
        }
        { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u32)); offset = __nv; __nv };
        memcpy(((((((data).wrapping_offset((start_offset) as isize))) as *mut u32)) as *mut core::ffi::c_void), ((((((data).wrapping_offset((offset) as isize))) as *mut u32)) as *const core::ffi::c_void), ((((((((last_offset) as u32)).wrapping_sub(offset))) as u64)).wrapping_mul((4u64))));
        memset(((((((data).wrapping_offset((((((start_offset) as u32)).wrapping_add(((((last_offset) as u32)).wrapping_sub(offset))))) as isize))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), ((((((offset).wrapping_sub(((start_offset) as u32)))) as u64)).wrapping_mul((4u64))));
        num_removed = ((((offset).wrapping_sub(((start_offset) as u32)))) as i32);
        { let mut __base: u32 = (((3 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = ((num_removed) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
num_removed = (({ let __a: u64 = ((num_removed) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
__rem };
        { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_dynamic_list_len(__bp as *const cpu_gpu_lock); let __nv = __old.wrapping_sub(((num_removed) as u16)); cpu_gpu_lock::__fld_set_dynamic_list_len(__bp, __nv); __nv };
    } // label: disable_perfcounter
    if ((((((perfcntr_list_len) as i32)) == ((2 as i32)))) && ((!(((*(adreno_dev)).no_restore_count) != 0)))) {
        memset(((((((data).wrapping_offset((offset) as isize))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (24 as u64));
        cpu_gpu_lock::__fld_set_dynamic_list_len(((lock) as *mut cpu_gpu_lock), (*(gen8_dev)).ext_pwrup_list_len);
    }
    kgsl_hwunlock(lock);
    return (0 as i32);
    0 as i32
}

// source line 2591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_perfcounter_update(mut adreno_dev: *mut adreno_device, mut reg: *mut adreno_perfcount_register, mut update_reg: bool, mut pipe: u32, mut flags: u64) -> i32 {
    let mut gen8_dev: *mut gen8_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_device);
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut lock: *mut cpu_gpu_lock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpu_gpu_lock);
    let mut offset: u32 = 0 as u32;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut reglist_size_dwords: u64 = 0 as u64;
    let mut lock_size_dwords: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut start_offset: i32 = 0 as i32;
    let mut perfcntr_list_len: u16 = 0 as u16;
    let mut irq_flags: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut num_dependencies: u32 = 0 as u32;
    let mut pending_triplets: u32 = 0 as u32;
    let mut ret__1: bool = false;
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    '__lbl_err: {
        '__lbl_update: {
            gen8_dev = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
            ptr = (*((*(adreno_dev)).pwrup_reglist)).hostptr;
            lock = ((ptr) as *mut cpu_gpu_lock);
            offset = ((((((((((cpu_gpu_lock::__fld_get_ifpc_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_add(((cpu_gpu_lock::__fld_get_preemption_list_len(((lock) as *const cpu_gpu_lock))) as i32)))).wrapping_mul((2 as i32)))).wrapping_add((((((*(gen8_dev)).ext_pwrup_list_len) as i32)).wrapping_mul((3 as i32)))))) as u32);
            data = (((((ptr) as *mut u8).wrapping_offset(((16u64)) as isize) as *mut core::ffi::c_void)) as *mut u32);
            reglist_size_dwords = { let __a: u64 = (*((*(adreno_dev)).pwrup_reglist)).size; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            lock_size_dwords = (4 as u64);
            start_offset = ((1 as i32)).wrapping_neg();
            perfcntr_list_len = ((((((cpu_gpu_lock::__fld_get_dynamic_list_len(((lock) as *const cpu_gpu_lock))) as i32)).wrapping_sub((((*(gen8_dev)).ext_pwrup_list_len) as i32)))) as u16);
            ret = (0 as i32);
            num_dependencies = (0 as u32);
            pending_triplets = (((2 as i32)) as u32);
            if (!({ let mut ret__1: bool = ((1 as i32)) != 0;
if ((*((*((*(adreno_dev)).gpucore)).gpudev)).acquire_cp_semaphore).is_some() {
    {
        {
            (1 as i32);
            irq_flags = arch_local_irq_save();
        }
    }
    {
        __preempt_count_add((1 as i32));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
    ret__1 = (((*((*((*(adreno_dev)).gpucore)).gpudev)).acquire_cp_semaphore).unwrap_unchecked())(adreno_dev);
    if (!(ret__1)) {
        {
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            if core::hint::unlikely(__preempt_count_dec_and_test()) {
                preempt_schedule();
            }
        }
        {
            {
                (1 as i32);
                {
                }
                arch_local_irq_restore(irq_flags);
            }
        }
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_perfcounter_update\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).dev) as *const device), ((b"Timed out waiting to acquire CP semaphore: status=0x%08x\n\0".as_ptr()) as *const u8), ((ret__1) as i32));
 };
            }
        }
    }
}
ret__1 })) {
                return ((16 as i32)).wrapping_neg();
            }
            if (((flags) & ((2 as u64)))) != 0 {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) < ((2 as i32)))) && (((*((((&raw mut (*(reg)).reg_dependency)) as *mut u32)).wrapping_offset((i) as isize))) != 0))) { break '__kf_loop_1; }
                        { let __old = num_dependencies; let __nv = (__old).wrapping_add(1); num_dependencies = __nv; __old };
                    }
                }
                { let __old = pending_triplets; let __nv = __old.wrapping_add(((num_dependencies).wrapping_add((((1 as i32)) as u32)))); pending_triplets = __nv; __nv };
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((((perfcntr_list_len) as i32)).wrapping_sub((2 as i32)))))) { break '__kf_loop_2; }
                        if (((((*(data).wrapping_offset((((offset).wrapping_add((((1 as i32)) as u32)))) as isize))) == ((*(reg)).select))) && ((((*(data).wrapping_offset((offset) as isize))) == (pipe)))) {
                            start_offset = ((offset) as i32);
                            break '__kf_loop_2;
                        }
                        { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u32)); offset = __nv; __nv };
                    }
                }
            } else {
                if (perfcntr_list_len) != 0 {
                    break '__lbl_update;
                }
            }
            if ((((start_offset) == (((1 as i32)).wrapping_neg()))) && (((((((((offset).wrapping_add(((pending_triplets).wrapping_mul((((3 as i32)) as u32)))))) as u64)).wrapping_add(lock_size_dwords))) >= (reglist_size_dwords)))) {
                ret = ((28 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if (kgsl_hwlock(lock)) != 0 {
                kgsl_hwunlock(lock);
                ret = ((16 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if ((start_offset) != (((1 as i32)).wrapping_neg())) {
                (*(data).wrapping_offset((((offset).wrapping_add((((2 as i32)) as u32)))) as isize)) = (*(reg)).countable;
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) < ((2 as i32)))) && (((*((((&raw mut (*(reg)).reg_dependency)) as *mut u32)).wrapping_offset((i) as isize))) != 0))) { break '__kf_loop_3; }
                        { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u32)); offset = __nv; __nv };
                        (*(data).wrapping_offset((((offset).wrapping_add((((2 as i32)) as u32)))) as isize)) = (*(reg)).countable;
                    }
                }
                kgsl_hwunlock(lock);
                break '__lbl_update;
            }
            if (!((perfcntr_list_len) != 0)) {
                cpu_gpu_lock::__fld_set_dynamic_list_len(((lock) as *mut cpu_gpu_lock), (((((((*(gen8_dev)).ext_pwrup_list_len) as i32)).wrapping_add((2 as i32)))) as u16));
            }
            if (((flags) & ((2 as u64)))) != 0 {
                (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = pipe;
                (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (*(reg)).select;
                (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (*(reg)).countable;
                { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_dynamic_list_len(__bp as *const cpu_gpu_lock); let __nv = (__old).wrapping_add(1); cpu_gpu_lock::__fld_set_dynamic_list_len(__bp, __nv); __old };
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) < ((2 as i32)))) && (((*((((&raw mut (*(reg)).reg_dependency)) as *mut u32)).wrapping_offset((i) as isize))) != 0))) { break '__kf_loop_4; }
                        (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = pipe;
                        (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (*((((&raw mut (*(reg)).reg_dependency)) as *mut u32)).wrapping_offset((i) as isize));
                        (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (*(reg)).countable;
                        { let __bp = ((lock) as *mut cpu_gpu_lock); let __old = cpu_gpu_lock::__fld_get_dynamic_list_len(__bp as *const cpu_gpu_lock); let __nv = (__old).wrapping_add(1); cpu_gpu_lock::__fld_set_dynamic_list_len(__bp, __nv); __old };
                    }
                }
            }
            (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (0 as u32);
            (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (((1120 as i32)) as u32);
            (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (((1 as i32)) as u32);
            (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (0 as u32);
            (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (((1280 as i32)) as u32);
            (*(data).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = (((1 as i32)) as u32);
            kgsl_hwunlock(lock);
        } // label: update
        if update_reg {
            device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
            kgsl_regwrite(device, (*(reg)).select, (*(reg)).countable);
            {
                i = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) < ((2 as i32)))) && (((*((((&raw mut (*(reg)).reg_dependency)) as *mut u32)).wrapping_offset((i) as isize))) != 0))) { break '__kf_loop_5; }
                    kgsl_regwrite(device, (*((((&raw mut (*(reg)).reg_dependency)) as *mut u32)).wrapping_offset((i) as isize)), (*(reg)).countable);
                }
            }
        }
    } // label: err
    { {
    if ((*((*((*(adreno_dev)).gpucore)).gpudev)).release_cp_semaphore).is_some() {
        (((*((*((*(adreno_dev)).gpucore)).gpudev)).release_cp_semaphore).unwrap_unchecked())(adreno_dev);
        {
            core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
            if core::hint::unlikely(__preempt_count_dec_and_test()) {
                preempt_schedule();
            }
        }
        {
            {
                (1 as i32);
                {
                }
                arch_local_irq_restore(irq_flags);
            }
        }
    }
}
 };
    return ret;
    0 as i32
}

// source line 2707
unsafe extern "C" fn gen8_read_alwayson(mut adreno_dev: *mut adreno_device) -> u64 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut lo: u32 = (0 as u32);
    let mut hi: u32 = (0 as u32);
    let mut tmp: u32 = (0 as u32);
    gmu_core_regread(device, (((129089 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    gmu_core_regread(device, (((129088 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
    gmu_core_regread(device, (((129089 as i32)) as u32), (((&raw mut (tmp))) as *mut u32));
    if ((hi) != (tmp)) {
        gmu_core_regread(device, (((129088 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
        hi = tmp;
    }
    return ((((((hi) as u64)) << (((32 as i32)) as u32))) | (((lo) as u64)));
}

// source line 2728
unsafe extern "C" fn gen8_lpac_store(mut adreno_dev: *mut adreno_device, mut enable: bool) -> i32 {
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((((((*(adreno_dev)).feature_fuse) as u64)) & ((2 as u64)))) != 0))) || ((((((*(adreno_dev)).lpac_enabled) as i32)) == (((enable) as i32))))) {
        return (0 as i32);
    }
    return adreno_power_cycle_bool(adreno_dev, (((&raw mut (*(adreno_dev)).lpac_enabled)) as *mut bool), enable);
}

// source line 2741
unsafe extern "C" fn gen8_remove(mut adreno_dev: *mut adreno_device) {
    if adreno_preemption_feature_set(adreno_dev) {
        timer_delete((((&raw mut ((*(adreno_dev)).preempt).timer)) as *mut timer_list));
    }
}

// source line 2747
unsafe extern "C" fn gen8_read_bus_stats(mut device: *mut kgsl_device, mut stats: *mut kgsl_power_stats, mut busy: *mut adreno_busy_data) {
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

// source line 2780
unsafe extern "C" fn gen8_power_stats(mut adreno_dev: *mut adreno_device, mut stats: *mut kgsl_power_stats) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut busy: *mut adreno_busy_data = (((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data);
    let mut gpu_busy: u64 = ((counter_delta(device, (((130208 as i32)) as u32), (((&raw mut (*(busy)).gpu_busy)) as *mut u32))) as u64);
    (*(stats)).busy_time = ((gpu_busy).wrapping_mul((((10 as i32)) as u64)));
    { let mut __base: u32 = (((192 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = (*(stats)).busy_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
(*(stats)).busy_time = { let __a: u64 = (*(stats)).busy_time; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    if ((((*((*(adreno_dev)).gpucore)).features) & ((64 as u64)))) != 0 {
        let mut ifpc: u32 = counter_delta(device, (((130216 as i32)) as u32), (((&raw mut (*(busy)).num_ifpc)) as *mut u32));
        { let __lp = ((&raw mut (*(adreno_dev)).ifpc_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(ifpc); *__lp = __nv; __nv };
        if ((ifpc) > ((0 as u32))) {
            trace_adreno_ifpc_count((*(adreno_dev)).ifpc_count);
        }
    }
    if ((*(device)).pwrctrl).bus_control {
        gen8_read_bus_stats(device, stats, busy);
    }
    if (*(adreno_dev)).bcl_enabled {
        let mut a: u32 = 0 as u32;
        let mut b: u32 = 0 as u32;
        let mut c: u32 = 0 as u32;
        let mut bcl_throttle: u32 = 0 as u32;
        a = counter_delta(device, (((130210 as i32)) as u32), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
        b = counter_delta(device, (((130212 as i32)) as u32), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
        c = counter_delta(device, (((130214 as i32)) as u32), (((((((&raw mut (*(busy)).throttle_cycles)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32));
        if (((((a) != 0) || ((b) != 0))) || ((c) != 0)) {
            trace_kgsl_bcl_clock_throttling(((a) as i32), ((b) as i32), ((c) as i32));
        }
        bcl_throttle = counter_delta(device, (((130218 as i32)) as u32), (((&raw mut (*(busy)).bcl_throttle)) as *mut u32));
        { let __lp = ((&raw mut (*(adreno_dev)).bcl_throttle_time_us)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add({ let __a: u32 = ((bcl_throttle).wrapping_mul((((10 as i32)) as u32))); let __b: u32 = (((192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); *__lp = __nv; __nv };
    }
}

// source line 2832
unsafe extern "C" fn gen8_set_isdb_breakpoint_registers(mut adreno_dev: *mut adreno_device) {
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
        isdb_write((*(device)).qdss_gfx_virt, (((32768 as i32)) as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((36864 as i32)) as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((40960 as i32)) as u32));
        isdb_write((*(device)).qdss_gfx_virt, (((45056 as i32)) as u32));
        clk_disable_unprepare(clk);
        clk_put(clk);
        return;
    } // label: err
    (*(device)).force_panic = ((0 as i32)) != 0;
}

// source line 2881
unsafe extern "C" fn gen8_swfuse_irqctrl(mut adreno_dev: *mut adreno_device, mut state: bool) {
    kgsl_regwrite((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((114 as i32)) as u32), (((if (((state) as i32)) != 0 { (7 as i32) } else { (0 as i32) })) as u32));
}

// source line 2887
unsafe extern "C" fn gen8_lpac_fault_header(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut status: u32 = 0 as u32;
    let mut rptr: u32 = 0 as u32;
    let mut wptr: u32 = 0 as u32;
    let mut ib1sz: u32 = 0 as u32;
    let mut ib2sz: u32 = 0 as u32;
    let mut ib3sz: u32 = 0 as u32;
    let mut ib1base: u64 = 0 as u64;
    let mut ib2base: u64 = 0 as u64;
    let mut ib3base: u64 = 0 as u64;
    let mut gx_on: bool = false;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        status = (0 as u32);
        rptr = (0 as u32);
        wptr = (0 as u32);
        ib1sz = (0 as u32);
        ib2sz = (0 as u32);
        ib3sz = (0 as u32);
        ib1base = (0 as u64);
        ib2base = (0 as u64);
        ib3base = (0 as u64);
        gx_on = adreno_gx_is_on(adreno_dev);
        drawctxt = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        (*((*(drawobj)).context)).last_faulted_cmd_ts = (*(drawobj)).timestamp;
        { let __lp = ((&raw mut (*((*(drawobj)).context)).total_fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: LPAC ctx %u ctx_type %s ts %u policy %lX dispatch_queue=%d\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*((*(drawobj)).context)).id, kgsl_context_type((((*(drawctxt)).r#type) as i32)), (*(drawobj)).timestamp, (*({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) })).fault_recovery, (*((*(drawobj)).context)).gmu_dispatch_queue);
 };
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: lpac cmdline: %s\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*(((*(drawctxt)).base).proc_priv)).cmdline);
 };
        if (((!(gen8_gmu_rpmh_pwr_state_is_active(device)))) || ((!(gx_on)))) {
            break '__lbl_done;
        }
        kgsl_regread(device, (((24 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        kgsl_regread(device, (((2065 as i32)) as u32), (((&raw mut (rptr))) as *mut u32));
        kgsl_regread(device, (((2066 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
        gen8_regread64_aperture(device, (((2304 as i32)) as u32), (((2305 as i32)) as u32), (((&raw mut (ib1base))) as *mut u64), (((3 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2306 as i32)) as u32), (((&raw mut (ib1sz))) as *mut u32), (((3 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread64_aperture(device, (((2308 as i32)) as u32), (((2309 as i32)) as u32), (((&raw mut (ib2base))) as *mut u64), (((3 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2310 as i32)) as u32), (((&raw mut (ib2sz))) as *mut u32), (((3 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread64_aperture(device, (((2312 as i32)) as u32), (((2313 as i32)) as u32), (((&raw mut (ib3base))) as *mut u64), (((3 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2314 as i32)) as u32), (((&raw mut (ib3sz))) as *mut u32), (((3 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: LPAC: status %8.8X rb %4.4x/%4.4x ib1 %16.16llX/%4.4x ib2 %16.16llX/%4.4x ib3 %16.16llX/%4.4x\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), status, rptr, wptr, ib1base, ib1sz, ib2base, ib2sz, ib3base, ib3sz);
 };
    } // label: done
    trace_adreno_gpu_fault((*((*(drawobj)).context)).id, (*(drawobj)).timestamp, status, rptr, wptr, ib1base, ib1sz, ib2base, ib2sz, ((adreno_get_level((*(drawobj)).context)) as i32));
}

// source line 2937
unsafe extern "C" fn gen8_fault_header(mut adreno_dev: *mut adreno_device, mut drawobj: *mut kgsl_drawobj) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut drawctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut status: u32 = 0 as u32;
    let mut rptr: u32 = 0 as u32;
    let mut wptr: u32 = 0 as u32;
    let mut ib1sz: u32 = 0 as u32;
    let mut ib2sz: u32 = 0 as u32;
    let mut ib3sz: u32 = 0 as u32;
    let mut rptr_bv: u32 = 0 as u32;
    let mut ib1sz_bv: u32 = 0 as u32;
    let mut ib2sz_bv: u32 = 0 as u32;
    let mut ib3sz_bv: u32 = 0 as u32;
    let mut gfx_status: u32 = 0 as u32;
    let mut gfx_br_status: u32 = 0 as u32;
    let mut gfx_bv_status: u32 = 0 as u32;
    let mut ib1base: u64 = 0 as u64;
    let mut ib2base: u64 = 0 as u64;
    let mut ib3base: u64 = 0 as u64;
    let mut ib1base_bv: u64 = 0 as u64;
    let mut ib2base_bv: u64 = 0 as u64;
    let mut ib3base_bv: u64 = 0 as u64;
    let mut ctxt_id: u32 = 0 as u32;
    let mut ts: u32 = 0 as u32;
    let mut rb_id: i32 = 0 as i32;
    let mut gx_on: bool = false;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        status = (0 as u32);
        rptr = (0 as u32);
        wptr = (0 as u32);
        ib1sz = (0 as u32);
        ib2sz = (0 as u32);
        rptr_bv = (0 as u32);
        ib1sz_bv = (0 as u32);
        ib2sz_bv = (0 as u32);
        ib1base = (0 as u64);
        ib2base = (0 as u64);
        ib1base_bv = (0 as u64);
        ctxt_id = (0 as u32);
        ts = (0 as u32);
        rb_id = ((1 as i32)).wrapping_neg();
        gx_on = adreno_gx_is_on(adreno_dev);
        if !(drawobj).is_null() {
            drawctxt = { {
}
((((((((*(drawobj)).context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
            (*((*(drawobj)).context)).last_faulted_cmd_ts = (*(drawobj)).timestamp;
            { let __lp = ((&raw mut (*((*(drawobj)).context)).total_fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            ctxt_id = (*((*(drawobj)).context)).id;
            ts = (*(drawobj)).timestamp;
            rb_id = ((adreno_get_level((*(drawobj)).context)) as i32);
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: ctx %u ctx_type %s ts %u policy %lX\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*((*(drawobj)).context)).id, kgsl_context_type((((*(drawctxt)).r#type) as i32)), (*(drawobj)).timestamp, (*({ {
}
(((((((drawobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_drawobj_cmd) })).fault_recovery);
 };
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s[%d]: cmdline: %s\n\0".as_ptr()) as *const u8), (if ((!((*(drawobj)).context).is_null()) && (!((*((*(drawobj)).context)).proc_priv).is_null())) { (((&raw mut (*((*((*(drawobj)).context)).proc_priv)).comm)) as *mut u8) } else { ((b"unknown\0".as_ptr()) as *mut u8) }), pid_nr((*((*((*(drawobj)).context)).proc_priv)).pid), (*(((*(drawctxt)).base).proc_priv)).cmdline);
 };
        }
        if (((!(gen8_gmu_rpmh_pwr_state_is_active(device)))) || ((!(gx_on)))) {
            break '__lbl_done;
        }
        kgsl_regread(device, (((18 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        kgsl_regread(device, (((21 as i32)) as u32), (((&raw mut (gfx_status))) as *mut u32));
        kgsl_regread(device, (((28 as i32)) as u32), (((&raw mut (gfx_bv_status))) as *mut u32));
        kgsl_regread(device, (((26 as i32)) as u32), (((&raw mut (gfx_br_status))) as *mut u32));
        kgsl_regread(device, (((2054 as i32)) as u32), (((&raw mut (rptr))) as *mut u32));
        kgsl_regread(device, (((2055 as i32)) as u32), (((&raw mut (wptr))) as *mut u32));
        kgsl_regread(device, (((2058 as i32)) as u32), (((&raw mut (rptr_bv))) as *mut u32));
        gen8_regread64_aperture(device, (((2304 as i32)) as u32), (((2305 as i32)) as u32), (((&raw mut (ib1base))) as *mut u64), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2306 as i32)) as u32), (((&raw mut (ib1sz))) as *mut u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread64_aperture(device, (((2308 as i32)) as u32), (((2309 as i32)) as u32), (((&raw mut (ib2base))) as *mut u64), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2310 as i32)) as u32), (((&raw mut (ib2sz))) as *mut u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread64_aperture(device, (((2312 as i32)) as u32), (((2313 as i32)) as u32), (((&raw mut (ib3base))) as *mut u64), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2314 as i32)) as u32), (((&raw mut (ib3sz))) as *mut u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread64_aperture(device, (((2304 as i32)) as u32), (((2305 as i32)) as u32), (((&raw mut (ib1base_bv))) as *mut u64), (((2 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2306 as i32)) as u32), (((&raw mut (ib1sz_bv))) as *mut u32), (((2 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread64_aperture(device, (((2308 as i32)) as u32), (((2309 as i32)) as u32), (((&raw mut (ib2base_bv))) as *mut u64), (((2 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2310 as i32)) as u32), (((&raw mut (ib2sz_bv))) as *mut u32), (((2 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread64_aperture(device, (((2312 as i32)) as u32), (((2313 as i32)) as u32), (((&raw mut (ib3base_bv))) as *mut u64), (((2 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2314 as i32)) as u32), (((&raw mut (ib3sz_bv))) as *mut u32), (((2 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"status %8.8X gfx_status %8.8X gfx_br_status %8.8X gfx_bv_status %8.8X\n\0".as_ptr()) as *const u8), status, gfx_status, gfx_br_status, gfx_bv_status);
 };
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"BR: rb %4.4x/%4.4x ib1 %16.16llX/%4.4x ib2 %16.16llX/%4.4x ib3 %16.16llX/%4.4x\n\0".as_ptr()) as *const u8), rptr, wptr, ib1base, ib1sz, ib2base, ib2sz, ib3base, ib3sz);
 };
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"BV: rb %4.4x/%4.4x ib1 %16.16llX/%4.4x ib2 %16.16llX/%4.4x ib3 %16.16llX/%4.4x\n\0".as_ptr()) as *const u8), rptr_bv, wptr, ib1base_bv, ib1sz_bv, ib2base_bv, ib2sz_bv, ib3base_bv, ib3sz_bv);
 };
    } // label: done
    trace_adreno_gpu_fault(ctxt_id, ts, status, rptr, wptr, ib1base, ib1sz, ib2base, ib2sz, rb_id);
}

