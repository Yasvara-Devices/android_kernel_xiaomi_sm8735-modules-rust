// ===========================================================================
// LAYER 1: Module Core Logic — adreno_gen8_snapshot
// Source: qcom/opensource/graphics-kernel/adreno_gen8_snapshot.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut gen8_capturescript: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    pub static mut gen8_crashdump_registers: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    pub static mut gen8_cd_reg_end: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    pub static mut gen8_snapshot_block_list: *const gen8_snapshot_block_list = (core::ptr::null::<core::ffi::c_void>() as *const gen8_snapshot_block_list);
    pub static mut gen8_crashdump_timedout: bool = false;
    pub static mut tmc_virt: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut gen8_0_0_ahb_registers: [gen8_reg_list; 4] = unsafe { { let mut __init: [gen8_reg_list; 4] = core::mem::zeroed();
__init[0].slice_region = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_gbif_registers))) as *const u32);
__init[1].slice_region = (0 as u32);
__init[1].regs = (((&raw const (gen8_0_0_ahb_precd_gpu_registers))) as *const u32);
__init[2].slice_region = (((1 as i32)) as u32);
__init[2].regs = (((&raw const (gen8_0_0_ahb_precd_gpu_slice_slice_registers))) as *const u32);
__init[3].slice_region = (0 as u32);
__init[3].regs = (((&raw const (gen8_0_0_ahb_secure_gpu_registers))) as *const u32);
__init } };
    pub static gen8_0_0_gbif_registers: [u32; 18] = unsafe { { let mut __init: [u32; 18] = core::mem::zeroed();
__init[0] = (((15360 as i32)) as u32);
__init[1] = (((15371 as i32)) as u32);
__init[2] = (((15424 as i32)) as u32);
__init[3] = (((15426 as i32)) as u32);
__init[4] = (((15429 as i32)) as u32);
__init[5] = (((15431 as i32)) as u32);
__init[6] = (((15433 as i32)) as u32);
__init[7] = (((15438 as i32)) as u32);
__init[8] = (((15440 as i32)) as u32);
__init[9] = (((15447 as i32)) as u32);
__init[10] = (((15552 as i32)) as u32);
__init[11] = (((15556 as i32)) as u32);
__init[12] = (((15558 as i32)) as u32);
__init[13] = (((15573 as i32)) as u32);
__init[14] = (((15584 as i32)) as u32);
__init[15] = (((15589 as i32)) as u32);
__init[16] = (!((0 as u32)));
__init[17] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_ahb_precd_gpu_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((18 as i32)) as u32);
__init[1] = (((19 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_ahb_precd_gpu_slice_slice_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((1408 as i32)) as u32);
__init[1] = (((1410 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_ahb_secure_gpu_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((62464 as i32)) as u32);
__init[1] = (((62464 as i32)) as u32);
__init[2] = (((63488 as i32)) as u32);
__init[3] = (((63491 as i32)) as u32);
__init[4] = (((64512 as i32)) as u32);
__init[5] = (((64513 as i32)) as u32);
__init[6] = (!((0 as u32)));
__init[7] = (!((0 as u32)));
__init } };
    pub static gen8_debugbus_blocks: [u32; 152] = unsafe { { let mut __init: [u32; 152] = core::mem::zeroed();
__init[0] = (((9 as i32)) as u32);
__init[1] = (((10 as i32)) as u32);
__init[2] = (((11 as i32)) as u32);
__init[3] = (((12 as i32)) as u32);
__init[4] = (((13 as i32)) as u32);
__init[5] = (((14 as i32)) as u32);
__init[6] = (((15 as i32)) as u32);
__init[7] = (((20 as i32)) as u32);
__init[8] = (((21 as i32)) as u32);
__init[9] = (((24 as i32)) as u32);
__init[10] = (((25 as i32)) as u32);
__init[11] = (((40 as i32)) as u32);
__init[12] = (((41 as i32)) as u32);
__init[13] = (((42 as i32)) as u32);
__init[14] = (((56 as i32)) as u32);
__init[15] = (((57 as i32)) as u32);
__init[16] = (((58 as i32)) as u32);
__init[17] = (((59 as i32)) as u32);
__init[18] = (((60 as i32)) as u32);
__init[19] = (((61 as i32)) as u32);
__init[20] = (((80 as i32)) as u32);
__init[21] = (((81 as i32)) as u32);
__init[22] = (((82 as i32)) as u32);
__init[23] = (((128 as i32)) as u32);
__init[24] = (((129 as i32)) as u32);
__init[25] = (((130 as i32)) as u32);
__init[26] = (((131 as i32)) as u32);
__init[27] = (((132 as i32)) as u32);
__init[28] = (((133 as i32)) as u32);
__init[29] = (((134 as i32)) as u32);
__init[30] = (((135 as i32)) as u32);
__init[31] = (((136 as i32)) as u32);
__init[32] = (((137 as i32)) as u32);
__init[33] = (((138 as i32)) as u32);
__init[34] = (((139 as i32)) as u32);
__init[35] = (((140 as i32)) as u32);
__init[36] = (((141 as i32)) as u32);
__init[37] = (((142 as i32)) as u32);
__init[38] = (((143 as i32)) as u32);
__init[39] = (((144 as i32)) as u32);
__init[40] = (((145 as i32)) as u32);
__init[41] = (((146 as i32)) as u32);
__init[42] = (((147 as i32)) as u32);
__init[43] = (((148 as i32)) as u32);
__init[44] = (((149 as i32)) as u32);
__init[45] = (((150 as i32)) as u32);
__init[46] = (((151 as i32)) as u32);
__init[47] = (((152 as i32)) as u32);
__init[48] = (((160 as i32)) as u32);
__init[49] = (((161 as i32)) as u32);
__init[50] = (((166 as i32)) as u32);
__init[51] = (((167 as i32)) as u32);
__init[52] = (((168 as i32)) as u32);
__init[53] = (((169 as i32)) as u32);
__init[54] = (((178 as i32)) as u32);
__init[55] = (((179 as i32)) as u32);
__init[56] = (((180 as i32)) as u32);
__init[57] = (((181 as i32)) as u32);
__init[58] = (((190 as i32)) as u32);
__init[59] = (((191 as i32)) as u32);
__init[60] = (((196 as i32)) as u32);
__init[61] = (((197 as i32)) as u32);
__init[62] = (((202 as i32)) as u32);
__init[63] = (((203 as i32)) as u32);
__init[64] = (((208 as i32)) as u32);
__init[65] = (((209 as i32)) as u32);
__init[66] = (((256 as i32)) as u32);
__init[67] = (((257 as i32)) as u32);
__init[68] = (((258 as i32)) as u32);
__init[69] = (((259 as i32)) as u32);
__init[70] = (((260 as i32)) as u32);
__init[71] = (((261 as i32)) as u32);
__init[72] = (((262 as i32)) as u32);
__init[73] = (((263 as i32)) as u32);
__init[74] = (((264 as i32)) as u32);
__init[75] = (((265 as i32)) as u32);
__init[76] = (((266 as i32)) as u32);
__init[77] = (((267 as i32)) as u32);
__init[78] = (((268 as i32)) as u32);
__init[79] = (((269 as i32)) as u32);
__init[80] = (((270 as i32)) as u32);
__init[81] = (((271 as i32)) as u32);
__init[82] = (((272 as i32)) as u32);
__init[83] = (((273 as i32)) as u32);
__init[84] = (((274 as i32)) as u32);
__init[85] = (((275 as i32)) as u32);
__init[86] = (((276 as i32)) as u32);
__init[87] = (((277 as i32)) as u32);
__init[88] = (((278 as i32)) as u32);
__init[89] = (((279 as i32)) as u32);
__init[90] = (((280 as i32)) as u32);
__init[91] = (((288 as i32)) as u32);
__init[92] = (((289 as i32)) as u32);
__init[93] = (((294 as i32)) as u32);
__init[94] = (((295 as i32)) as u32);
__init[95] = (((296 as i32)) as u32);
__init[96] = (((297 as i32)) as u32);
__init[97] = (((306 as i32)) as u32);
__init[98] = (((307 as i32)) as u32);
__init[99] = (((308 as i32)) as u32);
__init[100] = (((309 as i32)) as u32);
__init[101] = (((318 as i32)) as u32);
__init[102] = (((319 as i32)) as u32);
__init[103] = (((324 as i32)) as u32);
__init[104] = (((325 as i32)) as u32);
__init[105] = (((330 as i32)) as u32);
__init[106] = (((331 as i32)) as u32);
__init[107] = (((336 as i32)) as u32);
__init[108] = (((337 as i32)) as u32);
__init[109] = (((384 as i32)) as u32);
__init[110] = (((385 as i32)) as u32);
__init[111] = (((386 as i32)) as u32);
__init[112] = (((387 as i32)) as u32);
__init[113] = (((388 as i32)) as u32);
__init[114] = (((389 as i32)) as u32);
__init[115] = (((390 as i32)) as u32);
__init[116] = (((391 as i32)) as u32);
__init[117] = (((392 as i32)) as u32);
__init[118] = (((393 as i32)) as u32);
__init[119] = (((394 as i32)) as u32);
__init[120] = (((395 as i32)) as u32);
__init[121] = (((396 as i32)) as u32);
__init[122] = (((397 as i32)) as u32);
__init[123] = (((398 as i32)) as u32);
__init[124] = (((399 as i32)) as u32);
__init[125] = (((400 as i32)) as u32);
__init[126] = (((401 as i32)) as u32);
__init[127] = (((402 as i32)) as u32);
__init[128] = (((403 as i32)) as u32);
__init[129] = (((404 as i32)) as u32);
__init[130] = (((405 as i32)) as u32);
__init[131] = (((406 as i32)) as u32);
__init[132] = (((407 as i32)) as u32);
__init[133] = (((408 as i32)) as u32);
__init[134] = (((416 as i32)) as u32);
__init[135] = (((417 as i32)) as u32);
__init[136] = (((422 as i32)) as u32);
__init[137] = (((423 as i32)) as u32);
__init[138] = (((424 as i32)) as u32);
__init[139] = (((425 as i32)) as u32);
__init[140] = (((434 as i32)) as u32);
__init[141] = (((435 as i32)) as u32);
__init[142] = (((436 as i32)) as u32);
__init[143] = (((437 as i32)) as u32);
__init[144] = (((446 as i32)) as u32);
__init[145] = (((447 as i32)) as u32);
__init[146] = (((452 as i32)) as u32);
__init[147] = (((453 as i32)) as u32);
__init[148] = (((458 as i32)) as u32);
__init[149] = (((459 as i32)) as u32);
__init[150] = (((464 as i32)) as u32);
__init[151] = (((465 as i32)) as u32);
__init } };
    pub static gen8_gbif_debugbus_blocks: [u32; 1] = unsafe { { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((8 as i32)) as u32);
__init } };
    pub static gen8_cx_debugbus_blocks: [u32; 3] = unsafe { { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((2 as i32)) as u32);
__init[2] = (((3 as i32)) as u32);
__init } };
    pub static mut gen8_0_0_external_core_regs: [*const u32; 6] = unsafe { { let mut __init: [*const u32; 6] = core::mem::zeroed();
__init[0] = (((&raw const (gen8_0_0_gdpm_lkg_registers))) as *const u32);
__init[1] = (((&raw const (gen8_0_0_gpu_cc_ahb2phy_broadcast_swman_registers))) as *const u32);
__init[2] = (((&raw const (gen8_0_0_gpu_cc_ahb2phy_swman_registers))) as *const u32);
__init[3] = (((&raw const (gen8_0_0_gpu_cc_gpu_cc_reg_registers))) as *const u32);
__init[4] = (((&raw const (gen8_0_0_gpu_cc_pll0_cm_pll_taycan_common_registers))) as *const u32);
__init[5] = (((&raw const (gen8_0_0_cpr_registers))) as *const u32);
__init } };
    pub static gen8_0_0_gdpm_lkg_registers: [u32; 18] = unsafe { { let mut __init: [u32; 18] = core::mem::zeroed();
__init[0] = (((138240 as i32)) as u32);
__init[1] = (((138240 as i32)) as u32);
__init[2] = (((138248 as i32)) as u32);
__init[3] = (((138249 as i32)) as u32);
__init[4] = (((138254 as i32)) as u32);
__init[5] = (((138255 as i32)) as u32);
__init[6] = (((138319 as i32)) as u32);
__init[7] = (((138320 as i32)) as u32);
__init[8] = (((138322 as i32)) as u32);
__init[9] = (((138322 as i32)) as u32);
__init[10] = (((138324 as i32)) as u32);
__init[11] = (((138326 as i32)) as u32);
__init[12] = (((138328 as i32)) as u32);
__init[13] = (((138330 as i32)) as u32);
__init[14] = (((138332 as i32)) as u32);
__init[15] = (((138336 as i32)) as u32);
__init[16] = (!((0 as u32)));
__init[17] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gpu_cc_ahb2phy_broadcast_swman_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((150528 as i32)) as u32);
__init[1] = (((150783 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gpu_cc_ahb2phy_swman_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((149504 as i32)) as u32);
__init[1] = (((149509 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gpu_cc_gpu_cc_reg_registers: [u32; 52] = unsafe { { let mut __init: [u32; 52] = core::mem::zeroed();
__init[0] = (((152576 as i32)) as u32);
__init[1] = (((152580 as i32)) as u32);
__init[2] = (((153600 as i32)) as u32);
__init[3] = (((153604 as i32)) as u32);
__init[4] = (((154624 as i32)) as u32);
__init[5] = (((154628 as i32)) as u32);
__init[6] = (((155648 as i32)) as u32);
__init[7] = (((155652 as i32)) as u32);
__init[8] = (((156672 as i32)) as u32);
__init[9] = (((156678 as i32)) as u32);
__init[10] = (((156693 as i32)) as u32);
__init[11] = (((156701 as i32)) as u32);
__init[12] = (((156703 as i32)) as u32);
__init[13] = (((156736 as i32)) as u32);
__init[14] = (((156739 as i32)) as u32);
__init[15] = (((156740 as i32)) as u32);
__init[16] = (((156792 as i32)) as u32);
__init[17] = (((156794 as i32)) as u32);
__init[18] = (((156809 as i32)) as u32);
__init[19] = (((156810 as i32)) as u32);
__init[20] = (((156828 as i32)) as u32);
__init[21] = (((156830 as i32)) as u32);
__init[22] = (((156832 as i32)) as u32);
__init[23] = (((156833 as i32)) as u32);
__init[24] = (((156869 as i32)) as u32);
__init[25] = (((156871 as i32)) as u32);
__init[26] = (((156904 as i32)) as u32);
__init[27] = (((156906 as i32)) as u32);
__init[28] = (((156921 as i32)) as u32);
__init[29] = (((156924 as i32)) as u32);
__init[30] = (((156939 as i32)) as u32);
__init[31] = (((156939 as i32)) as u32);
__init[32] = (((156956 as i32)) as u32);
__init[33] = (((156958 as i32)) as u32);
__init[34] = (((156992 as i32)) as u32);
__init[35] = (((157003 as i32)) as u32);
__init[36] = (((157012 as i32)) as u32);
__init[37] = (((157014 as i32)) as u32);
__init[38] = (((157016 as i32)) as u32);
__init[39] = (((157020 as i32)) as u32);
__init[40] = (((157022 as i32)) as u32);
__init[41] = (((157023 as i32)) as u32);
__init[42] = (((157027 as i32)) as u32);
__init[43] = (((157027 as i32)) as u32);
__init[44] = (((157037 as i32)) as u32);
__init[45] = (((157043 as i32)) as u32);
__init[46] = (((157046 as i32)) as u32);
__init[47] = (((157046 as i32)) as u32);
__init[48] = (((157048 as i32)) as u32);
__init[49] = (((157050 as i32)) as u32);
__init[50] = (!((0 as u32)));
__init[51] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gpu_cc_pll0_cm_pll_taycan_common_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((147456 as i32)) as u32);
__init[1] = (((147469 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cpr_registers: [u32; 42] = unsafe { { let mut __init: [u32; 42] = core::mem::zeroed();
__init[0] = (((157696 as i32)) as u32);
__init[1] = (((157701 as i32)) as u32);
__init[2] = (((157704 as i32)) as u32);
__init[3] = (((157708 as i32)) as u32);
__init[4] = (((157716 as i32)) as u32);
__init[5] = (((157716 as i32)) as u32);
__init[6] = (((157724 as i32)) as u32);
__init[7] = (((157724 as i32)) as u32);
__init[8] = (((157728 as i32)) as u32);
__init[9] = (((157752 as i32)) as u32);
__init[10] = (((157760 as i32)) as u32);
__init[11] = (((157760 as i32)) as u32);
__init[12] = (((157768 as i32)) as u32);
__init[13] = (((157768 as i32)) as u32);
__init[14] = (((157776 as i32)) as u32);
__init[15] = (((157776 as i32)) as u32);
__init[16] = (((157824 as i32)) as u32);
__init[17] = (((157855 as i32)) as u32);
__init[18] = (((158080 as i32)) as u32);
__init[19] = (((158128 as i32)) as u32);
__init[20] = (((158144 as i32)) as u32);
__init[21] = (((158152 as i32)) as u32);
__init[22] = (((158176 as i32)) as u32);
__init[23] = (((158190 as i32)) as u32);
__init[24] = (((158203 as i32)) as u32);
__init[25] = (((158207 as i32)) as u32);
__init[26] = (((158210 as i32)) as u32);
__init[27] = (((158215 as i32)) as u32);
__init[28] = (((158217 as i32)) as u32);
__init[29] = (((158219 as i32)) as u32);
__init[30] = (((158224 as i32)) as u32);
__init[31] = (((158479 as i32)) as u32);
__init[32] = (((160832 as i32)) as u32);
__init[33] = (((160833 as i32)) as u32);
__init[34] = (((160836 as i32)) as u32);
__init[35] = (((160836 as i32)) as u32);
__init[36] = (((160896 as i32)) as u32);
__init[37] = (((160930 as i32)) as u32);
__init[38] = (((160940 as i32)) as u32);
__init[39] = (((160964 as i32)) as u32);
__init[40] = (!((0 as u32)));
__init[41] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gmu_registers: [u32; 314] = unsafe { { let mut __init: [u32; 314] = core::mem::zeroed();
__init[0] = (((65537 as i32)) as u32);
__init[1] = (((65537 as i32)) as u32);
__init[2] = (((65539 as i32)) as u32);
__init[3] = (((65539 as i32)) as u32);
__init[4] = (((66561 as i32)) as u32);
__init[5] = (((66561 as i32)) as u32);
__init[6] = (((66563 as i32)) as u32);
__init[7] = (((66563 as i32)) as u32);
__init[8] = (((67585 as i32)) as u32);
__init[9] = (((67585 as i32)) as u32);
__init[10] = (((67587 as i32)) as u32);
__init[11] = (((67587 as i32)) as u32);
__init[12] = (((68609 as i32)) as u32);
__init[13] = (((68609 as i32)) as u32);
__init[14] = (((68611 as i32)) as u32);
__init[15] = (((68611 as i32)) as u32);
__init[16] = (((69633 as i32)) as u32);
__init[17] = (((69633 as i32)) as u32);
__init[18] = (((69635 as i32)) as u32);
__init[19] = (((69635 as i32)) as u32);
__init[20] = (((70657 as i32)) as u32);
__init[21] = (((70657 as i32)) as u32);
__init[22] = (((70659 as i32)) as u32);
__init[23] = (((70659 as i32)) as u32);
__init[24] = (((71681 as i32)) as u32);
__init[25] = (((71681 as i32)) as u32);
__init[26] = (((71683 as i32)) as u32);
__init[27] = (((71683 as i32)) as u32);
__init[28] = (((72705 as i32)) as u32);
__init[29] = (((72705 as i32)) as u32);
__init[30] = (((72707 as i32)) as u32);
__init[31] = (((72707 as i32)) as u32);
__init[32] = (((128000 as i32)) as u32);
__init[33] = (((128011 as i32)) as u32);
__init[34] = (((128015 as i32)) as u32);
__init[35] = (((128017 as i32)) as u32);
__init[36] = (((128256 as i32)) as u32);
__init[37] = (((128256 as i32)) as u32);
__init[38] = (((128263 as i32)) as u32);
__init[39] = (((128263 as i32)) as u32);
__init[40] = (((128265 as i32)) as u32);
__init[41] = (((128267 as i32)) as u32);
__init[42] = (((128768 as i32)) as u32);
__init[43] = (((128769 as i32)) as u32);
__init[44] = (((128772 as i32)) as u32);
__init[45] = (((128774 as i32)) as u32);
__init[46] = (((128776 as i32)) as u32);
__init[47] = (((128777 as i32)) as u32);
__init[48] = (((128780 as i32)) as u32);
__init[49] = (((128781 as i32)) as u32);
__init[50] = (((128784 as i32)) as u32);
__init[51] = (((128785 as i32)) as u32);
__init[52] = (((128787 as i32)) as u32);
__init[53] = (((128790 as i32)) as u32);
__init[54] = (((128792 as i32)) as u32);
__init[55] = (((128797 as i32)) as u32);
__init[56] = (((128800 as i32)) as u32);
__init[57] = (((128805 as i32)) as u32);
__init[58] = (((128809 as i32)) as u32);
__init[59] = (((128809 as i32)) as u32);
__init[60] = (((128816 as i32)) as u32);
__init[61] = (((128839 as i32)) as u32);
__init[62] = (((128848 as i32)) as u32);
__init[63] = (((128858 as i32)) as u32);
__init[64] = (((128860 as i32)) as u32);
__init[65] = (((128860 as i32)) as u32);
__init[66] = (((128896 as i32)) as u32);
__init[67] = (((128897 as i32)) as u32);
__init[68] = (((128900 as i32)) as u32);
__init[69] = (((128907 as i32)) as u32);
__init[70] = (((128912 as i32)) as u32);
__init[71] = (((128919 as i32)) as u32);
__init[72] = (((128928 as i32)) as u32);
__init[73] = (((128935 as i32)) as u32);
__init[74] = (((128944 as i32)) as u32);
__init[75] = (((128951 as i32)) as u32);
__init[76] = (((128992 as i32)) as u32);
__init[77] = (((128993 as i32)) as u32);
__init[78] = (((128996 as i32)) as u32);
__init[79] = (((128997 as i32)) as u32);
__init[80] = (((129000 as i32)) as u32);
__init[81] = (((129001 as i32)) as u32);
__init[82] = (((129004 as i32)) as u32);
__init[83] = (((129005 as i32)) as u32);
__init[84] = (((129024 as i32)) as u32);
__init[85] = (((129028 as i32)) as u32);
__init[86] = (((129031 as i32)) as u32);
__init[87] = (((129032 as i32)) as u32);
__init[88] = (((129035 as i32)) as u32);
__init[89] = (((129036 as i32)) as u32);
__init[90] = (((129039 as i32)) as u32);
__init[91] = (((129039 as i32)) as u32);
__init[92] = (((129041 as i32)) as u32);
__init[93] = (((129041 as i32)) as u32);
__init[94] = (((129043 as i32)) as u32);
__init[95] = (((129047 as i32)) as u32);
__init[96] = (((129049 as i32)) as u32);
__init[97] = (((129052 as i32)) as u32);
__init[98] = (((129060 as i32)) as u32);
__init[99] = (((129072 as i32)) as u32);
__init[100] = (((129088 as i32)) as u32);
__init[101] = (((129090 as i32)) as u32);
__init[102] = (((129096 as i32)) as u32);
__init[103] = (((129096 as i32)) as u32);
__init[104] = (((129100 as i32)) as u32);
__init[105] = (((129100 as i32)) as u32);
__init[106] = (((129104 as i32)) as u32);
__init[107] = (((129104 as i32)) as u32);
__init[108] = (((129112 as i32)) as u32);
__init[109] = (((129113 as i32)) as u32);
__init[110] = (((129128 as i32)) as u32);
__init[111] = (((129129 as i32)) as u32);
__init[112] = (((129144 as i32)) as u32);
__init[113] = (((129155 as i32)) as u32);
__init[114] = (((129328 as i32)) as u32);
__init[115] = (((129329 as i32)) as u32);
__init[116] = (((129332 as i32)) as u32);
__init[117] = (((129333 as i32)) as u32);
__init[118] = (((129336 as i32)) as u32);
__init[119] = (((129337 as i32)) as u32);
__init[120] = (((129340 as i32)) as u32);
__init[121] = (((129341 as i32)) as u32);
__init[122] = (((129344 as i32)) as u32);
__init[123] = (((129345 as i32)) as u32);
__init[124] = (((129347 as i32)) as u32);
__init[125] = (((129347 as i32)) as u32);
__init[126] = (((129352 as i32)) as u32);
__init[127] = (((129354 as i32)) as u32);
__init[128] = (((129359 as i32)) as u32);
__init[129] = (((129361 as i32)) as u32);
__init[130] = (((129364 as i32)) as u32);
__init[131] = (((129365 as i32)) as u32);
__init[132] = (((129373 as i32)) as u32);
__init[133] = (((129373 as i32)) as u32);
__init[134] = (((129378 as i32)) as u32);
__init[135] = (((129387 as i32)) as u32);
__init[136] = (((129392 as i32)) as u32);
__init[137] = (((129392 as i32)) as u32);
__init[138] = (((129404 as i32)) as u32);
__init[139] = (((129406 as i32)) as u32);
__init[140] = (((129408 as i32)) as u32);
__init[141] = (((129409 as i32)) as u32);
__init[142] = (((129412 as i32)) as u32);
__init[143] = (((129414 as i32)) as u32);
__init[144] = (((129426 as i32)) as u32);
__init[145] = (((129427 as i32)) as u32);
__init[146] = (((129430 as i32)) as u32);
__init[147] = (((129438 as i32)) as u32);
__init[148] = (((129472 as i32)) as u32);
__init[149] = (((129487 as i32)) as u32);
__init[150] = (((129520 as i32)) as u32);
__init[151] = (((129521 as i32)) as u32);
__init[152] = (((129528 as i32)) as u32);
__init[153] = (((129530 as i32)) as u32);
__init[154] = (((129532 as i32)) as u32);
__init[155] = (((129532 as i32)) as u32);
__init[156] = (((129536 as i32)) as u32);
__init[157] = (((129539 as i32)) as u32);
__init[158] = (((130048 as i32)) as u32);
__init[159] = (((130049 as i32)) as u32);
__init[160] = (((130052 as i32)) as u32);
__init[161] = (((130055 as i32)) as u32);
__init[162] = (((130064 as i32)) as u32);
__init[163] = (((130064 as i32)) as u32);
__init[164] = (((130068 as i32)) as u32);
__init[165] = (((130068 as i32)) as u32);
__init[166] = (((130072 as i32)) as u32);
__init[167] = (((130073 as i32)) as u32);
__init[168] = (((130080 as i32)) as u32);
__init[169] = (((130080 as i32)) as u32);
__init[170] = (((130084 as i32)) as u32);
__init[171] = (((130086 as i32)) as u32);
__init[172] = (((130096 as i32)) as u32);
__init[173] = (((130099 as i32)) as u32);
__init[174] = (((130104 as i32)) as u32);
__init[175] = (((130107 as i32)) as u32);
__init[176] = (((130112 as i32)) as u32);
__init[177] = (((130121 as i32)) as u32);
__init[178] = (((130128 as i32)) as u32);
__init[179] = (((130137 as i32)) as u32);
__init[180] = (((130144 as i32)) as u32);
__init[181] = (((130175 as i32)) as u32);
__init[182] = (((130208 as i32)) as u32);
__init[183] = (((130287 as i32)) as u32);
__init[184] = (((131072 as i32)) as u32);
__init[185] = (((131079 as i32)) as u32);
__init[186] = (((131088 as i32)) as u32);
__init[187] = (((131093 as i32)) as u32);
__init[188] = (((131096 as i32)) as u32);
__init[189] = (((131098 as i32)) as u32);
__init[190] = (((131100 as i32)) as u32);
__init[191] = (((131101 as i32)) as u32);
__init[192] = (((131104 as i32)) as u32);
__init[193] = (((131105 as i32)) as u32);
__init[194] = (((131108 as i32)) as u32);
__init[195] = (((131109 as i32)) as u32);
__init[196] = (((131114 as i32)) as u32);
__init[197] = (((131116 as i32)) as u32);
__init[198] = (((131120 as i32)) as u32);
__init[199] = (((131121 as i32)) as u32);
__init[200] = (((131124 as i32)) as u32);
__init[201] = (((131126 as i32)) as u32);
__init[202] = (((131200 as i32)) as u32);
__init[203] = (((131207 as i32)) as u32);
__init[204] = (((131840 as i32)) as u32);
__init[205] = (((131841 as i32)) as u32);
__init[206] = (((131844 as i32)) as u32);
__init[207] = (((131845 as i32)) as u32);
__init[208] = (((131848 as i32)) as u32);
__init[209] = (((131852 as i32)) as u32);
__init[210] = (((131856 as i32)) as u32);
__init[211] = (((131860 as i32)) as u32);
__init[212] = (((131864 as i32)) as u32);
__init[213] = (((131866 as i32)) as u32);
__init[214] = (((131872 as i32)) as u32);
__init[215] = (((131874 as i32)) as u32);
__init[216] = (((131876 as i32)) as u32);
__init[217] = (((131878 as i32)) as u32);
__init[218] = (((131880 as i32)) as u32);
__init[219] = (((131882 as i32)) as u32);
__init[220] = (((131888 as i32)) as u32);
__init[221] = (((131891 as i32)) as u32);
__init[222] = (((131896 as i32)) as u32);
__init[223] = (((131896 as i32)) as u32);
__init[224] = (((131904 as i32)) as u32);
__init[225] = (((131909 as i32)) as u32);
__init[226] = (((131912 as i32)) as u32);
__init[227] = (((131920 as i32)) as u32);
__init[228] = (((131924 as i32)) as u32);
__init[229] = (((131931 as i32)) as u32);
__init[230] = (((131936 as i32)) as u32);
__init[231] = (((131943 as i32)) as u32);
__init[232] = (((131952 as i32)) as u32);
__init[233] = (((131959 as i32)) as u32);
__init[234] = (((145409 as i32)) as u32);
__init[235] = (((145409 as i32)) as u32);
__init[236] = (((145411 as i32)) as u32);
__init[237] = (((145411 as i32)) as u32);
__init[238] = (((145413 as i32)) as u32);
__init[239] = (((145413 as i32)) as u32);
__init[240] = (((145415 as i32)) as u32);
__init[241] = (((145415 as i32)) as u32);
__init[242] = (((145417 as i32)) as u32);
__init[243] = (((145417 as i32)) as u32);
__init[244] = (((145419 as i32)) as u32);
__init[245] = (((145419 as i32)) as u32);
__init[246] = (((145421 as i32)) as u32);
__init[247] = (((145421 as i32)) as u32);
__init[248] = (((145423 as i32)) as u32);
__init[249] = (((145423 as i32)) as u32);
__init[250] = (((145425 as i32)) as u32);
__init[251] = (((145425 as i32)) as u32);
__init[252] = (((145427 as i32)) as u32);
__init[253] = (((145427 as i32)) as u32);
__init[254] = (((145429 as i32)) as u32);
__init[255] = (((145429 as i32)) as u32);
__init[256] = (((145431 as i32)) as u32);
__init[257] = (((145431 as i32)) as u32);
__init[258] = (((145433 as i32)) as u32);
__init[259] = (((145433 as i32)) as u32);
__init[260] = (((145435 as i32)) as u32);
__init[261] = (((145435 as i32)) as u32);
__init[262] = (((145437 as i32)) as u32);
__init[263] = (((145437 as i32)) as u32);
__init[264] = (((145439 as i32)) as u32);
__init[265] = (((145440 as i32)) as u32);
__init[266] = (((145442 as i32)) as u32);
__init[267] = (((145442 as i32)) as u32);
__init[268] = (((145444 as i32)) as u32);
__init[269] = (((145444 as i32)) as u32);
__init[270] = (((145446 as i32)) as u32);
__init[271] = (((145446 as i32)) as u32);
__init[272] = (((145448 as i32)) as u32);
__init[273] = (((145448 as i32)) as u32);
__init[274] = (((145450 as i32)) as u32);
__init[275] = (((145450 as i32)) as u32);
__init[276] = (((145452 as i32)) as u32);
__init[277] = (((145452 as i32)) as u32);
__init[278] = (((145454 as i32)) as u32);
__init[279] = (((145454 as i32)) as u32);
__init[280] = (((145456 as i32)) as u32);
__init[281] = (((145456 as i32)) as u32);
__init[282] = (((145458 as i32)) as u32);
__init[283] = (((145458 as i32)) as u32);
__init[284] = (((145460 as i32)) as u32);
__init[285] = (((145460 as i32)) as u32);
__init[286] = (((145462 as i32)) as u32);
__init[287] = (((145462 as i32)) as u32);
__init[288] = (((145464 as i32)) as u32);
__init[289] = (((145464 as i32)) as u32);
__init[290] = (((145466 as i32)) as u32);
__init[291] = (((145466 as i32)) as u32);
__init[292] = (((145468 as i32)) as u32);
__init[293] = (((145468 as i32)) as u32);
__init[294] = (((145470 as i32)) as u32);
__init[295] = (((145470 as i32)) as u32);
__init[296] = (((145472 as i32)) as u32);
__init[297] = (((145479 as i32)) as u32);
__init[298] = (((146176 as i32)) as u32);
__init[299] = (((146177 as i32)) as u32);
__init[300] = (((146179 as i32)) as u32);
__init[301] = (((146179 as i32)) as u32);
__init[302] = (((146181 as i32)) as u32);
__init[303] = (((146190 as i32)) as u32);
__init[304] = (((146192 as i32)) as u32);
__init[305] = (((146195 as i32)) as u32);
__init[306] = (((146197 as i32)) as u32);
__init[307] = (((146198 as i32)) as u32);
__init[308] = (((146216 as i32)) as u32);
__init[309] = (((146216 as i32)) as u32);
__init[310] = (((146224 as i32)) as u32);
__init[311] = (((146224 as i32)) as u32);
__init[312] = (!((0 as u32)));
__init[313] = (!((0 as u32)));
__init } };
    pub static mut gen8_gmu_gx_registers: [gen8_reg_list; 7] = unsafe { { let mut __init: [gen8_reg_list; 7] = core::mem::zeroed();
__init[0].slice_region = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_gmugx_registers))) as *const u32);
__init[1].slice_region = (0 as u32);
__init[1].regs = (((&raw const (gen8_0_0_gx_clkctl_ahb2phy_broadcast_swman_registers))) as *const u32);
__init[2].slice_region = (0 as u32);
__init[2].regs = (((&raw const (gen8_0_0_gx_clkctl_ahb2phy_swman_registers))) as *const u32);
__init[3].slice_region = (0 as u32);
__init[3].regs = (((&raw const (gen8_0_0_gx_clkctl_pll0_cm_pll_taycan_common_registers))) as *const u32);
__init[4].slice_region = (0 as u32);
__init[4].regs = (((&raw const (gen8_0_0_gx_clkctl_gx_clkctl_reg_registers))) as *const u32);
__init[5].slice_region = (0 as u32);
__init[5].regs = (((&raw const (gen8_0_0_acd_acd_mnd_registers))) as *const u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].regs = (((&raw const (gen8_0_0_gmugx_slice_registers))) as *const u32);
__init } };
    pub static gen8_0_0_gmugx_registers: [u32; 32] = unsafe { { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (((56320 as i32)) as u32);
__init[1] = (((56333 as i32)) as u32);
__init[2] = (((56336 as i32)) as u32);
__init[3] = (((56337 as i32)) as u32);
__init[4] = (((56339 as i32)) as u32);
__init[5] = (((56341 as i32)) as u32);
__init[6] = (((56344 as i32)) as u32);
__init[7] = (((56346 as i32)) as u32);
__init[8] = (((56348 as i32)) as u32);
__init[9] = (((56367 as i32)) as u32);
__init[10] = (((56384 as i32)) as u32);
__init[11] = (((56386 as i32)) as u32);
__init[12] = (((56416 as i32)) as u32);
__init[13] = (((56447 as i32)) as u32);
__init[14] = (((56456 as i32)) as u32);
__init[15] = (((56464 as i32)) as u32);
__init[16] = (((56472 as i32)) as u32);
__init[17] = (((56473 as i32)) as u32);
__init[18] = (((56480 as i32)) as u32);
__init[19] = (((56511 as i32)) as u32);
__init[20] = (((56520 as i32)) as u32);
__init[21] = (((56528 as i32)) as u32);
__init[22] = (((56536 as i32)) as u32);
__init[23] = (((56537 as i32)) as u32);
__init[24] = (((56544 as i32)) as u32);
__init[25] = (((56575 as i32)) as u32);
__init[26] = (((56584 as i32)) as u32);
__init[27] = (((56592 as i32)) as u32);
__init[28] = (((56600 as i32)) as u32);
__init[29] = (((56601 as i32)) as u32);
__init[30] = (!((0 as u32)));
__init[31] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gx_clkctl_ahb2phy_broadcast_swman_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((105472 as i32)) as u32);
__init[1] = (((105727 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gx_clkctl_ahb2phy_swman_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((104448 as i32)) as u32);
__init[1] = (((104453 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gx_clkctl_pll0_cm_pll_taycan_common_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((102400 as i32)) as u32);
__init[1] = (((102413 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gx_clkctl_gx_clkctl_reg_registers: [u32; 24] = unsafe { { let mut __init: [u32; 24] = core::mem::zeroed();
__init[0] = (((106496 as i32)) as u32);
__init[1] = (((106500 as i32)) as u32);
__init[2] = (((106504 as i32)) as u32);
__init[3] = (((106516 as i32)) as u32);
__init[4] = (((106519 as i32)) as u32);
__init[5] = (((106519 as i32)) as u32);
__init[6] = (((106521 as i32)) as u32);
__init[7] = (((106521 as i32)) as u32);
__init[8] = (((106530 as i32)) as u32);
__init[9] = (((106530 as i32)) as u32);
__init[10] = (((106532 as i32)) as u32);
__init[11] = (((106537 as i32)) as u32);
__init[12] = (((106559 as i32)) as u32);
__init[13] = (((106589 as i32)) as u32);
__init[14] = (((106592 as i32)) as u32);
__init[15] = (((106595 as i32)) as u32);
__init[16] = (((106597 as i32)) as u32);
__init[17] = (((106598 as i32)) as u32);
__init[18] = (((106600 as i32)) as u32);
__init[19] = (((106614 as i32)) as u32);
__init[20] = (((106616 as i32)) as u32);
__init[21] = (((106619 as i32)) as u32);
__init[22] = (!((0 as u32)));
__init[23] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_acd_acd_mnd_registers: [u32; 24] = unsafe { { let mut __init: [u32; 24] = core::mem::zeroed();
__init[0] = (((107520 as i32)) as u32);
__init[1] = (((107542 as i32)) as u32);
__init[2] = (((107552 as i32)) as u32);
__init[3] = (((107565 as i32)) as u32);
__init[4] = (((107568 as i32)) as u32);
__init[5] = (((107569 as i32)) as u32);
__init[6] = (((107573 as i32)) as u32);
__init[7] = (((107573 as i32)) as u32);
__init[8] = (((107575 as i32)) as u32);
__init[9] = (((107575 as i32)) as u32);
__init[10] = (((107578 as i32)) as u32);
__init[11] = (((107578 as i32)) as u32);
__init[12] = (((107586 as i32)) as u32);
__init[13] = (((107595 as i32)) as u32);
__init[14] = (((107598 as i32)) as u32);
__init[15] = (((107603 as i32)) as u32);
__init[16] = (((107606 as i32)) as u32);
__init[17] = (((107608 as i32)) as u32);
__init[18] = (((107611 as i32)) as u32);
__init[19] = (((107613 as i32)) as u32);
__init[20] = (((107615 as i32)) as u32);
__init[21] = (((107618 as i32)) as u32);
__init[22] = (!((0 as u32)));
__init[23] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gmugx_slice_registers: [u32; 48] = unsafe { { let mut __init: [u32; 48] = core::mem::zeroed();
__init[0] = (((58368 as i32)) as u32);
__init[1] = (((58369 as i32)) as u32);
__init[2] = (((58372 as i32)) as u32);
__init[3] = (((58378 as i32)) as u32);
__init[4] = (((58382 as i32)) as u32);
__init[5] = (((58415 as i32)) as u32);
__init[6] = (((58424 as i32)) as u32);
__init[7] = (((58432 as i32)) as u32);
__init[8] = (((58440 as i32)) as u32);
__init[9] = (((58441 as i32)) as u32);
__init[10] = (((58448 as i32)) as u32);
__init[11] = (((58479 as i32)) as u32);
__init[12] = (((58488 as i32)) as u32);
__init[13] = (((58496 as i32)) as u32);
__init[14] = (((58504 as i32)) as u32);
__init[15] = (((58505 as i32)) as u32);
__init[16] = (((58512 as i32)) as u32);
__init[17] = (((58543 as i32)) as u32);
__init[18] = (((58552 as i32)) as u32);
__init[19] = (((58560 as i32)) as u32);
__init[20] = (((58568 as i32)) as u32);
__init[21] = (((58569 as i32)) as u32);
__init[22] = (((58576 as i32)) as u32);
__init[23] = (((58607 as i32)) as u32);
__init[24] = (((58616 as i32)) as u32);
__init[25] = (((58624 as i32)) as u32);
__init[26] = (((58632 as i32)) as u32);
__init[27] = (((58633 as i32)) as u32);
__init[28] = (((58640 as i32)) as u32);
__init[29] = (((58671 as i32)) as u32);
__init[30] = (((58680 as i32)) as u32);
__init[31] = (((58688 as i32)) as u32);
__init[32] = (((58696 as i32)) as u32);
__init[33] = (((58697 as i32)) as u32);
__init[34] = (((58704 as i32)) as u32);
__init[35] = (((58735 as i32)) as u32);
__init[36] = (((58744 as i32)) as u32);
__init[37] = (((58752 as i32)) as u32);
__init[38] = (((58760 as i32)) as u32);
__init[39] = (((58761 as i32)) as u32);
__init[40] = (((58768 as i32)) as u32);
__init[41] = (((58799 as i32)) as u32);
__init[42] = (((58808 as i32)) as u32);
__init[43] = (((58816 as i32)) as u32);
__init[44] = (((58824 as i32)) as u32);
__init[45] = (((58825 as i32)) as u32);
__init[46] = (!((0 as u32)));
__init[47] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_rscc_rsc_registers: [u32; 204] = unsafe { { let mut __init: [u32; 204] = core::mem::zeroed();
__init[0] = (((81920 as i32)) as u32);
__init[1] = (((81972 as i32)) as u32);
__init[2] = (((81974 as i32)) as u32);
__init[3] = (((81974 as i32)) as u32);
__init[4] = (((81984 as i32)) as u32);
__init[5] = (((81986 as i32)) as u32);
__init[6] = (((81988 as i32)) as u32);
__init[7] = (((81989 as i32)) as u32);
__init[8] = (((81991 as i32)) as u32);
__init[9] = (((81991 as i32)) as u32);
__init[10] = (((82048 as i32)) as u32);
__init[11] = (((82052 as i32)) as u32);
__init[12] = (((82057 as i32)) as u32);
__init[13] = (((82060 as i32)) as u32);
__init[14] = (((82065 as i32)) as u32);
__init[15] = (((82068 as i32)) as u32);
__init[16] = (((82073 as i32)) as u32);
__init[17] = (((82076 as i32)) as u32);
__init[18] = (((82081 as i32)) as u32);
__init[19] = (((82084 as i32)) as u32);
__init[20] = (((82089 as i32)) as u32);
__init[21] = (((82092 as i32)) as u32);
__init[22] = (((82097 as i32)) as u32);
__init[23] = (((82100 as i32)) as u32);
__init[24] = (((82105 as i32)) as u32);
__init[25] = (((82108 as i32)) as u32);
__init[26] = (((82176 as i32)) as u32);
__init[27] = (((82180 as i32)) as u32);
__init[28] = (((82196 as i32)) as u32);
__init[29] = (((82201 as i32)) as u32);
__init[30] = (((82212 as i32)) as u32);
__init[31] = (((82226 as i32)) as u32);
__init[32] = (((82260 as i32)) as u32);
__init[33] = (((82283 as i32)) as u32);
__init[34] = (((82752 as i32)) as u32);
__init[35] = (((82753 as i32)) as u32);
__init[36] = (((82756 as i32)) as u32);
__init[37] = (((82756 as i32)) as u32);
__init[38] = (((82758 as i32)) as u32);
__init[39] = (((82812 as i32)) as u32);
__init[40] = (((82928 as i32)) as u32);
__init[41] = (((82936 as i32)) as u32);
__init[42] = (((82938 as i32)) as u32);
__init[43] = (((82942 as i32)) as u32);
__init[44] = (((82944 as i32)) as u32);
__init[45] = (((82948 as i32)) as u32);
__init[46] = (((82950 as i32)) as u32);
__init[47] = (((82954 as i32)) as u32);
__init[48] = (((82956 as i32)) as u32);
__init[49] = (((82960 as i32)) as u32);
__init[50] = (((82962 as i32)) as u32);
__init[51] = (((82966 as i32)) as u32);
__init[52] = (((82968 as i32)) as u32);
__init[53] = (((82972 as i32)) as u32);
__init[54] = (((82974 as i32)) as u32);
__init[55] = (((82978 as i32)) as u32);
__init[56] = (((82980 as i32)) as u32);
__init[57] = (((82980 as i32)) as u32);
__init[58] = (((83096 as i32)) as u32);
__init[59] = (((83104 as i32)) as u32);
__init[60] = (((83106 as i32)) as u32);
__init[61] = (((83110 as i32)) as u32);
__init[62] = (((83112 as i32)) as u32);
__init[63] = (((83116 as i32)) as u32);
__init[64] = (((83118 as i32)) as u32);
__init[65] = (((83122 as i32)) as u32);
__init[66] = (((83124 as i32)) as u32);
__init[67] = (((83128 as i32)) as u32);
__init[68] = (((83130 as i32)) as u32);
__init[69] = (((83134 as i32)) as u32);
__init[70] = (((83136 as i32)) as u32);
__init[71] = (((83140 as i32)) as u32);
__init[72] = (((83142 as i32)) as u32);
__init[73] = (((83146 as i32)) as u32);
__init[74] = (((83148 as i32)) as u32);
__init[75] = (((83148 as i32)) as u32);
__init[76] = (((83264 as i32)) as u32);
__init[77] = (((83272 as i32)) as u32);
__init[78] = (((83274 as i32)) as u32);
__init[79] = (((83278 as i32)) as u32);
__init[80] = (((83280 as i32)) as u32);
__init[81] = (((83284 as i32)) as u32);
__init[82] = (((83286 as i32)) as u32);
__init[83] = (((83290 as i32)) as u32);
__init[84] = (((83292 as i32)) as u32);
__init[85] = (((83296 as i32)) as u32);
__init[86] = (((83298 as i32)) as u32);
__init[87] = (((83302 as i32)) as u32);
__init[88] = (((83304 as i32)) as u32);
__init[89] = (((83308 as i32)) as u32);
__init[90] = (((83310 as i32)) as u32);
__init[91] = (((83314 as i32)) as u32);
__init[92] = (((83316 as i32)) as u32);
__init[93] = (((83316 as i32)) as u32);
__init[94] = (((83432 as i32)) as u32);
__init[95] = (((83440 as i32)) as u32);
__init[96] = (((83442 as i32)) as u32);
__init[97] = (((83446 as i32)) as u32);
__init[98] = (((83448 as i32)) as u32);
__init[99] = (((83452 as i32)) as u32);
__init[100] = (((83454 as i32)) as u32);
__init[101] = (((83458 as i32)) as u32);
__init[102] = (((83460 as i32)) as u32);
__init[103] = (((83464 as i32)) as u32);
__init[104] = (((83466 as i32)) as u32);
__init[105] = (((83470 as i32)) as u32);
__init[106] = (((83472 as i32)) as u32);
__init[107] = (((83476 as i32)) as u32);
__init[108] = (((83478 as i32)) as u32);
__init[109] = (((83482 as i32)) as u32);
__init[110] = (((83484 as i32)) as u32);
__init[111] = (((83484 as i32)) as u32);
__init[112] = (((83600 as i32)) as u32);
__init[113] = (((83608 as i32)) as u32);
__init[114] = (((83610 as i32)) as u32);
__init[115] = (((83614 as i32)) as u32);
__init[116] = (((83616 as i32)) as u32);
__init[117] = (((83620 as i32)) as u32);
__init[118] = (((83622 as i32)) as u32);
__init[119] = (((83626 as i32)) as u32);
__init[120] = (((83628 as i32)) as u32);
__init[121] = (((83632 as i32)) as u32);
__init[122] = (((83634 as i32)) as u32);
__init[123] = (((83638 as i32)) as u32);
__init[124] = (((83640 as i32)) as u32);
__init[125] = (((83644 as i32)) as u32);
__init[126] = (((83646 as i32)) as u32);
__init[127] = (((83650 as i32)) as u32);
__init[128] = (((83652 as i32)) as u32);
__init[129] = (((83652 as i32)) as u32);
__init[130] = (((83768 as i32)) as u32);
__init[131] = (((83776 as i32)) as u32);
__init[132] = (((83778 as i32)) as u32);
__init[133] = (((83782 as i32)) as u32);
__init[134] = (((83784 as i32)) as u32);
__init[135] = (((83788 as i32)) as u32);
__init[136] = (((83790 as i32)) as u32);
__init[137] = (((83794 as i32)) as u32);
__init[138] = (((83796 as i32)) as u32);
__init[139] = (((83800 as i32)) as u32);
__init[140] = (((83802 as i32)) as u32);
__init[141] = (((83806 as i32)) as u32);
__init[142] = (((83808 as i32)) as u32);
__init[143] = (((83812 as i32)) as u32);
__init[144] = (((83814 as i32)) as u32);
__init[145] = (((83818 as i32)) as u32);
__init[146] = (((83820 as i32)) as u32);
__init[147] = (((83820 as i32)) as u32);
__init[148] = (((83936 as i32)) as u32);
__init[149] = (((83944 as i32)) as u32);
__init[150] = (((83946 as i32)) as u32);
__init[151] = (((83950 as i32)) as u32);
__init[152] = (((83952 as i32)) as u32);
__init[153] = (((83956 as i32)) as u32);
__init[154] = (((83958 as i32)) as u32);
__init[155] = (((83962 as i32)) as u32);
__init[156] = (((83964 as i32)) as u32);
__init[157] = (((83968 as i32)) as u32);
__init[158] = (((83970 as i32)) as u32);
__init[159] = (((83974 as i32)) as u32);
__init[160] = (((83976 as i32)) as u32);
__init[161] = (((83980 as i32)) as u32);
__init[162] = (((83982 as i32)) as u32);
__init[163] = (((83986 as i32)) as u32);
__init[164] = (((83988 as i32)) as u32);
__init[165] = (((83988 as i32)) as u32);
__init[166] = (((84104 as i32)) as u32);
__init[167] = (((84112 as i32)) as u32);
__init[168] = (((84114 as i32)) as u32);
__init[169] = (((84118 as i32)) as u32);
__init[170] = (((84120 as i32)) as u32);
__init[171] = (((84124 as i32)) as u32);
__init[172] = (((84126 as i32)) as u32);
__init[173] = (((84130 as i32)) as u32);
__init[174] = (((84132 as i32)) as u32);
__init[175] = (((84136 as i32)) as u32);
__init[176] = (((84138 as i32)) as u32);
__init[177] = (((84142 as i32)) as u32);
__init[178] = (((84144 as i32)) as u32);
__init[179] = (((84148 as i32)) as u32);
__init[180] = (((84150 as i32)) as u32);
__init[181] = (((84154 as i32)) as u32);
__init[182] = (((84156 as i32)) as u32);
__init[183] = (((84156 as i32)) as u32);
__init[184] = (((84272 as i32)) as u32);
__init[185] = (((84280 as i32)) as u32);
__init[186] = (((84282 as i32)) as u32);
__init[187] = (((84286 as i32)) as u32);
__init[188] = (((84288 as i32)) as u32);
__init[189] = (((84292 as i32)) as u32);
__init[190] = (((84294 as i32)) as u32);
__init[191] = (((84298 as i32)) as u32);
__init[192] = (((84300 as i32)) as u32);
__init[193] = (((84304 as i32)) as u32);
__init[194] = (((84306 as i32)) as u32);
__init[195] = (((84310 as i32)) as u32);
__init[196] = (((84312 as i32)) as u32);
__init[197] = (((84316 as i32)) as u32);
__init[198] = (((84318 as i32)) as u32);
__init[199] = (((84322 as i32)) as u32);
__init[200] = (((84324 as i32)) as u32);
__init[201] = (((84324 as i32)) as u32);
__init[202] = (!((0 as u32)));
__init[203] = (!((0 as u32)));
__init } };
    pub static mut gen8_0_0_reg_list: [gen8_reg_list; 6] = unsafe { { let mut __init: [gen8_reg_list; 6] = core::mem::zeroed();
__init[0].slice_region = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_gpu_registers))) as *const u32);
__init[1].slice_region = (((1 as i32)) as u32);
__init[1].regs = (((&raw const (gen8_0_0_gpu_slice_registers))) as *const u32);
__init[2].slice_region = (0 as u32);
__init[2].regs = (((&raw const (gen8_0_0_dbgc_registers))) as *const u32);
__init[3].slice_region = (((1 as i32)) as u32);
__init[3].regs = (((&raw const (gen8_0_0_dbgc_slice_registers))) as *const u32);
__init[4].slice_region = (0 as u32);
__init[4].regs = (((&raw const (gen8_0_0_cx_dbgc_registers))) as *const u32);
__init[5].slice_region = (0 as u32);
__init[5].regs = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
__init } };
    pub static gen8_0_0_gpu_registers: [u32; 236] = unsafe { { let mut __init: [u32; 236] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((2 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[4] = (((8 as i32)) as u32);
__init[5] = (((13 as i32)) as u32);
__init[6] = (((16 as i32)) as u32);
__init[7] = (((19 as i32)) as u32);
__init[8] = (((21 as i32)) as u32);
__init[9] = (((22 as i32)) as u32);
__init[10] = (((24 as i32)) as u32);
__init[11] = (((24 as i32)) as u32);
__init[12] = (((26 as i32)) as u32);
__init[13] = (((26 as i32)) as u32);
__init[14] = (((28 as i32)) as u32);
__init[15] = (((28 as i32)) as u32);
__init[16] = (((40 as i32)) as u32);
__init[17] = (((43 as i32)) as u32);
__init[18] = (((45 as i32)) as u32);
__init[19] = (((57 as i32)) as u32);
__init[20] = (((64 as i32)) as u32);
__init[21] = (((83 as i32)) as u32);
__init[22] = (((98 as i32)) as u32);
__init[23] = (((102 as i32)) as u32);
__init[24] = (((105 as i32)) as u32);
__init[25] = (((110 as i32)) as u32);
__init[26] = (((113 as i32)) as u32);
__init[27] = (((114 as i32)) as u32);
__init[28] = (((116 as i32)) as u32);
__init[29] = (((116 as i32)) as u32);
__init[30] = (((118 as i32)) as u32);
__init[31] = (((124 as i32)) as u32);
__init[32] = (((127 as i32)) as u32);
__init[33] = (((154 as i32)) as u32);
__init[34] = (((157 as i32)) as u32);
__init[35] = (((175 as i32)) as u32);
__init[36] = (((178 as i32)) as u32);
__init[37] = (((212 as i32)) as u32);
__init[38] = (((215 as i32)) as u32);
__init[39] = (((226 as i32)) as u32);
__init[40] = (((229 as i32)) as u32);
__init[41] = (((230 as i32)) as u32);
__init[42] = (((233 as i32)) as u32);
__init[43] = (((241 as i32)) as u32);
__init[44] = (((244 as i32)) as u32);
__init[45] = (((246 as i32)) as u32);
__init[46] = (((249 as i32)) as u32);
__init[47] = (((264 as i32)) as u32);
__init[48] = (((267 as i32)) as u32);
__init[49] = (((270 as i32)) as u32);
__init[50] = (((273 as i32)) as u32);
__init[51] = (((273 as i32)) as u32);
__init[52] = (((276 as i32)) as u32);
__init[53] = (((284 as i32)) as u32);
__init[54] = (((287 as i32)) as u32);
__init[55] = (((289 as i32)) as u32);
__init[56] = (((293 as i32)) as u32);
__init[57] = (((293 as i32)) as u32);
__init[58] = (((295 as i32)) as u32);
__init[59] = (((295 as i32)) as u32);
__init[60] = (((297 as i32)) as u32);
__init[61] = (((297 as i32)) as u32);
__init[62] = (((299 as i32)) as u32);
__init[63] = (((305 as i32)) as u32);
__init[64] = (((308 as i32)) as u32);
__init[65] = (((312 as i32)) as u32);
__init[66] = (((314 as i32)) as u32);
__init[67] = (((314 as i32)) as u32);
__init[68] = (((316 as i32)) as u32);
__init[69] = (((319 as i32)) as u32);
__init[70] = (((322 as i32)) as u32);
__init[71] = (((336 as i32)) as u32);
__init[72] = (((339 as i32)) as u32);
__init[73] = (((341 as i32)) as u32);
__init[74] = (((344 as i32)) as u32);
__init[75] = (((345 as i32)) as u32);
__init[76] = (((348 as i32)) as u32);
__init[77] = (((348 as i32)) as u32);
__init[78] = (((358 as i32)) as u32);
__init[79] = (((377 as i32)) as u32);
__init[80] = (((414 as i32)) as u32);
__init[81] = (((419 as i32)) as u32);
__init[82] = (((432 as i32)) as u32);
__init[83] = (((713 as i32)) as u32);
__init[84] = (((738 as i32)) as u32);
__init[85] = (((875 as i32)) as u32);
__init[86] = (((896 as i32)) as u32);
__init[87] = (((923 as i32)) as u32);
__init[88] = (((932 as i32)) as u32);
__init[89] = (((939 as i32)) as u32);
__init[90] = (((948 as i32)) as u32);
__init[91] = (((965 as i32)) as u32);
__init[92] = (((974 as i32)) as u32);
__init[93] = (((975 as i32)) as u32);
__init[94] = (((992 as i32)) as u32);
__init[95] = (((992 as i32)) as u32);
__init[96] = (((1008 as i32)) as u32);
__init[97] = (((1008 as i32)) as u32);
__init[98] = (((1088 as i32)) as u32);
__init[99] = (((1092 as i32)) as u32);
__init[100] = (((1120 as i32)) as u32);
__init[101] = (((1120 as i32)) as u32);
__init[102] = (((3074 as i32)) as u32);
__init[103] = (((3076 as i32)) as u32);
__init[104] = (((3078 as i32)) as u32);
__init[105] = (((3078 as i32)) as u32);
__init[106] = (((3088 as i32)) as u32);
__init[107] = (((3289 as i32)) as u32);
__init[108] = (((3296 as i32)) as u32);
__init[109] = (((3340 as i32)) as u32);
__init[110] = (((3568 as i32)) as u32);
__init[111] = (((3572 as i32)) as u32);
__init[112] = (((3585 as i32)) as u32);
__init[113] = (((3588 as i32)) as u32);
__init[114] = (((3590 as i32)) as u32);
__init[115] = (((3593 as i32)) as u32);
__init[116] = (((3598 as i32)) as u32);
__init[117] = (((3603 as i32)) as u32);
__init[118] = (((3605 as i32)) as u32);
__init[119] = (((3606 as i32)) as u32);
__init[120] = (((3616 as i32)) as u32);
__init[121] = (((3639 as i32)) as u32);
__init[122] = (((60416 as i32)) as u32);
__init[123] = (((60417 as i32)) as u32);
__init[124] = (((60421 as i32)) as u32);
__init[125] = (((60421 as i32)) as u32);
__init[126] = (((60423 as i32)) as u32);
__init[127] = (((60423 as i32)) as u32);
__init[128] = (((60426 as i32)) as u32);
__init[129] = (((60426 as i32)) as u32);
__init[130] = (((60434 as i32)) as u32);
__init[131] = (((60434 as i32)) as u32);
__init[132] = (((60454 as i32)) as u32);
__init[133] = (((60456 as i32)) as u32);
__init[134] = (((60459 as i32)) as u32);
__init[135] = (((60461 as i32)) as u32);
__init[136] = (((60463 as i32)) as u32);
__init[137] = (((60463 as i32)) as u32);
__init[138] = (((60480 as i32)) as u32);
__init[139] = (((60481 as i32)) as u32);
__init[140] = (((60485 as i32)) as u32);
__init[141] = (((60485 as i32)) as u32);
__init[142] = (((60487 as i32)) as u32);
__init[143] = (((60487 as i32)) as u32);
__init[144] = (((60490 as i32)) as u32);
__init[145] = (((60490 as i32)) as u32);
__init[146] = (((60498 as i32)) as u32);
__init[147] = (((60498 as i32)) as u32);
__init[148] = (((60518 as i32)) as u32);
__init[149] = (((60520 as i32)) as u32);
__init[150] = (((60523 as i32)) as u32);
__init[151] = (((60525 as i32)) as u32);
__init[152] = (((60527 as i32)) as u32);
__init[153] = (((60527 as i32)) as u32);
__init[154] = (((60544 as i32)) as u32);
__init[155] = (((60545 as i32)) as u32);
__init[156] = (((60549 as i32)) as u32);
__init[157] = (((60549 as i32)) as u32);
__init[158] = (((60551 as i32)) as u32);
__init[159] = (((60551 as i32)) as u32);
__init[160] = (((60554 as i32)) as u32);
__init[161] = (((60554 as i32)) as u32);
__init[162] = (((60562 as i32)) as u32);
__init[163] = (((60562 as i32)) as u32);
__init[164] = (((60582 as i32)) as u32);
__init[165] = (((60584 as i32)) as u32);
__init[166] = (((60587 as i32)) as u32);
__init[167] = (((60589 as i32)) as u32);
__init[168] = (((60591 as i32)) as u32);
__init[169] = (((60591 as i32)) as u32);
__init[170] = (((60608 as i32)) as u32);
__init[171] = (((60609 as i32)) as u32);
__init[172] = (((60613 as i32)) as u32);
__init[173] = (((60613 as i32)) as u32);
__init[174] = (((60615 as i32)) as u32);
__init[175] = (((60615 as i32)) as u32);
__init[176] = (((60618 as i32)) as u32);
__init[177] = (((60618 as i32)) as u32);
__init[178] = (((60626 as i32)) as u32);
__init[179] = (((60626 as i32)) as u32);
__init[180] = (((60646 as i32)) as u32);
__init[181] = (((60648 as i32)) as u32);
__init[182] = (((60651 as i32)) as u32);
__init[183] = (((60653 as i32)) as u32);
__init[184] = (((60655 as i32)) as u32);
__init[185] = (((60655 as i32)) as u32);
__init[186] = (((60672 as i32)) as u32);
__init[187] = (((60673 as i32)) as u32);
__init[188] = (((60677 as i32)) as u32);
__init[189] = (((60677 as i32)) as u32);
__init[190] = (((60679 as i32)) as u32);
__init[191] = (((60679 as i32)) as u32);
__init[192] = (((60682 as i32)) as u32);
__init[193] = (((60682 as i32)) as u32);
__init[194] = (((60690 as i32)) as u32);
__init[195] = (((60690 as i32)) as u32);
__init[196] = (((60710 as i32)) as u32);
__init[197] = (((60712 as i32)) as u32);
__init[198] = (((60715 as i32)) as u32);
__init[199] = (((60717 as i32)) as u32);
__init[200] = (((60719 as i32)) as u32);
__init[201] = (((60719 as i32)) as u32);
__init[202] = (((60736 as i32)) as u32);
__init[203] = (((60737 as i32)) as u32);
__init[204] = (((60741 as i32)) as u32);
__init[205] = (((60741 as i32)) as u32);
__init[206] = (((60743 as i32)) as u32);
__init[207] = (((60743 as i32)) as u32);
__init[208] = (((60746 as i32)) as u32);
__init[209] = (((60746 as i32)) as u32);
__init[210] = (((60754 as i32)) as u32);
__init[211] = (((60754 as i32)) as u32);
__init[212] = (((60774 as i32)) as u32);
__init[213] = (((60776 as i32)) as u32);
__init[214] = (((60779 as i32)) as u32);
__init[215] = (((60781 as i32)) as u32);
__init[216] = (((60783 as i32)) as u32);
__init[217] = (((60783 as i32)) as u32);
__init[218] = (((60800 as i32)) as u32);
__init[219] = (((60801 as i32)) as u32);
__init[220] = (((60805 as i32)) as u32);
__init[221] = (((60805 as i32)) as u32);
__init[222] = (((60807 as i32)) as u32);
__init[223] = (((60807 as i32)) as u32);
__init[224] = (((60810 as i32)) as u32);
__init[225] = (((60810 as i32)) as u32);
__init[226] = (((60818 as i32)) as u32);
__init[227] = (((60818 as i32)) as u32);
__init[228] = (((60838 as i32)) as u32);
__init[229] = (((60840 as i32)) as u32);
__init[230] = (((60843 as i32)) as u32);
__init[231] = (((60845 as i32)) as u32);
__init[232] = (((60847 as i32)) as u32);
__init[233] = (((60847 as i32)) as u32);
__init[234] = (!((0 as u32)));
__init[235] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gpu_slice_registers: [u32; 26] = unsafe { { let mut __init: [u32; 26] = core::mem::zeroed();
__init[0] = (((1280 as i32)) as u32);
__init[1] = (((1280 as i32)) as u32);
__init[2] = (((1408 as i32)) as u32);
__init[3] = (((1412 as i32)) as u32);
__init[4] = (((1414 as i32)) as u32);
__init[5] = (((1419 as i32)) as u32);
__init[6] = (((1423 as i32)) as u32);
__init[7] = (((1433 as i32)) as u32);
__init[8] = (((1440 as i32)) as u32);
__init[9] = (((1459 as i32)) as u32);
__init[10] = (((1472 as i32)) as u32);
__init[11] = (((1472 as i32)) as u32);
__init[12] = (((1474 as i32)) as u32);
__init[13] = (((1478 as i32)) as u32);
__init[14] = (((1504 as i32)) as u32);
__init[15] = (((1507 as i32)) as u32);
__init[16] = (((1516 as i32)) as u32);
__init[17] = (((1516 as i32)) as u32);
__init[18] = (((3841 as i32)) as u32);
__init[19] = (((3842 as i32)) as u32);
__init[20] = (((3844 as i32)) as u32);
__init[21] = (((3852 as i32)) as u32);
__init[22] = (((3872 as i32)) as u32);
__init[23] = (((3895 as i32)) as u32);
__init[24] = (!((0 as u32)));
__init[25] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_dbgc_registers: [u32; 44] = unsafe { { let mut __init: [u32; 44] = core::mem::zeroed();
__init[0] = (((1536 as i32)) as u32);
__init[1] = (((1564 as i32)) as u32);
__init[2] = (((1566 as i32)) as u32);
__init[3] = (((1597 as i32)) as u32);
__init[4] = (((1600 as i32)) as u32);
__init[5] = (((1604 as i32)) as u32);
__init[6] = (((1616 as i32)) as u32);
__init[7] = (((1621 as i32)) as u32);
__init[8] = (((1632 as i32)) as u32);
__init[9] = (((1632 as i32)) as u32);
__init[10] = (((1634 as i32)) as u32);
__init[11] = (((1640 as i32)) as u32);
__init[12] = (((1642 as i32)) as u32);
__init[13] = (((1642 as i32)) as u32);
__init[14] = (((1664 as i32)) as u32);
__init[15] = (((1669 as i32)) as u32);
__init[16] = (((1792 as i32)) as u32);
__init[17] = (((1796 as i32)) as u32);
__init[18] = (((1799 as i32)) as u32);
__init[19] = (((1802 as i32)) as u32);
__init[20] = (((1807 as i32)) as u32);
__init[21] = (((1814 as i32)) as u32);
__init[22] = (((1824 as i32)) as u32);
__init[23] = (((1828 as i32)) as u32);
__init[24] = (((1840 as i32)) as u32);
__init[25] = (((1842 as i32)) as u32);
__init[26] = (((1856 as i32)) as u32);
__init[27] = (((1856 as i32)) as u32);
__init[28] = (((1858 as i32)) as u32);
__init[29] = (((1866 as i32)) as u32);
__init[30] = (((1872 as i32)) as u32);
__init[31] = (((1877 as i32)) as u32);
__init[32] = (((1881 as i32)) as u32);
__init[33] = (((1884 as i32)) as u32);
__init[34] = (((1888 as i32)) as u32);
__init[35] = (((1891 as i32)) as u32);
__init[36] = (((1904 as i32)) as u32);
__init[37] = (((1904 as i32)) as u32);
__init[38] = (((1920 as i32)) as u32);
__init[39] = (((1933 as i32)) as u32);
__init[40] = (((1936 as i32)) as u32);
__init[41] = (((1936 as i32)) as u32);
__init[42] = (!((0 as u32)));
__init[43] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_dbgc_slice_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((1952 as i32)) as u32);
__init[1] = (((2005 as i32)) as u32);
__init[2] = (((2016 as i32)) as u32);
__init[3] = (((2022 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cx_dbgc_registers: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((99328 as i32)) as u32);
__init[1] = (((99356 as i32)) as u32);
__init[2] = (((99358 as i32)) as u32);
__init[3] = (((99389 as i32)) as u32);
__init[4] = (((99392 as i32)) as u32);
__init[5] = (((99396 as i32)) as u32);
__init[6] = (((99408 as i32)) as u32);
__init[7] = (((99413 as i32)) as u32);
__init[8] = (((99434 as i32)) as u32);
__init[9] = (((99434 as i32)) as u32);
__init[10] = (((99712 as i32)) as u32);
__init[11] = (((99713 as i32)) as u32);
__init[12] = (!((0 as u32)));
__init[13] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cx_misc_registers: [u32; 16] = unsafe { { let mut __init: [u32; 16] = core::mem::zeroed();
__init[0] = (((161792 as i32)) as u32);
__init[1] = (((161792 as i32)) as u32);
__init[2] = (((161808 as i32)) as u32);
__init[3] = (((161812 as i32)) as u32);
__init[4] = (((161824 as i32)) as u32);
__init[5] = (((161828 as i32)) as u32);
__init[6] = (((161832 as i32)) as u32);
__init[7] = (((161834 as i32)) as u32);
__init[8] = (((161842 as i32)) as u32);
__init[9] = (((161879 as i32)) as u32);
__init[10] = (((161920 as i32)) as u32);
__init[11] = (((161923 as i32)) as u32);
__init[12] = (((162816 as i32)) as u32);
__init[13] = (((162817 as i32)) as u32);
__init[14] = (!((0 as u32)));
__init[15] = (!((0 as u32)));
__init } };
    pub static mut gen8_0_0_shader_blocks: [gen8_shader_block; 99] = unsafe { { let mut __init: [gen8_shader_block; 99] = core::mem::zeroed();
__init[0].statetype = (((9 as i32)) as u32);
__init[0].size = (((512 as i32)) as u32);
__init[0].num_sps = (((2 as i32)) as u32);
__init[0].num_usptps = (((1 as i32)) as u32);
__init[0].pipeid = (((1 as i32)) as u32);
__init[0].location = (((3 as i32)) as u32);
__init[0].slice_region = (((1 as i32)) as u32);
__init[0].num_ctx = (((1 as i32)) as u32);
__init[1].statetype = (((10 as i32)) as u32);
__init[1].size = (((128 as i32)) as u32);
__init[1].num_sps = (((2 as i32)) as u32);
__init[1].num_usptps = (((1 as i32)) as u32);
__init[1].pipeid = (((1 as i32)) as u32);
__init[1].location = (((3 as i32)) as u32);
__init[1].slice_region = (((1 as i32)) as u32);
__init[1].num_ctx = (((1 as i32)) as u32);
__init[2].statetype = (((11 as i32)) as u32);
__init[2].size = (((128 as i32)) as u32);
__init[2].num_sps = (((2 as i32)) as u32);
__init[2].num_usptps = (((1 as i32)) as u32);
__init[2].pipeid = (((1 as i32)) as u32);
__init[2].location = (((3 as i32)) as u32);
__init[2].slice_region = (((1 as i32)) as u32);
__init[2].num_ctx = (((1 as i32)) as u32);
__init[3].statetype = (((31 as i32)) as u32);
__init[3].size = (((2048 as i32)) as u32);
__init[3].num_sps = (((2 as i32)) as u32);
__init[3].num_usptps = (((1 as i32)) as u32);
__init[3].pipeid = (((1 as i32)) as u32);
__init[3].location = (((3 as i32)) as u32);
__init[3].slice_region = (((1 as i32)) as u32);
__init[3].num_ctx = (((1 as i32)) as u32);
__init[4].statetype = (((39 as i32)) as u32);
__init[4].size = (((2048 as i32)) as u32);
__init[4].num_sps = (((2 as i32)) as u32);
__init[4].num_usptps = (((1 as i32)) as u32);
__init[4].pipeid = (((1 as i32)) as u32);
__init[4].location = (((3 as i32)) as u32);
__init[4].slice_region = (((1 as i32)) as u32);
__init[4].num_ctx = (((1 as i32)) as u32);
__init[5].statetype = (((40 as i32)) as u32);
__init[5].size = (((2048 as i32)) as u32);
__init[5].num_sps = (((2 as i32)) as u32);
__init[5].num_usptps = (((1 as i32)) as u32);
__init[5].pipeid = (((1 as i32)) as u32);
__init[5].location = (((3 as i32)) as u32);
__init[5].slice_region = (((1 as i32)) as u32);
__init[5].num_ctx = (((1 as i32)) as u32);
__init[6].statetype = (((41 as i32)) as u32);
__init[6].size = (((2048 as i32)) as u32);
__init[6].num_sps = (((2 as i32)) as u32);
__init[6].num_usptps = (((1 as i32)) as u32);
__init[6].pipeid = (((1 as i32)) as u32);
__init[6].location = (((3 as i32)) as u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].num_ctx = (((1 as i32)) as u32);
__init[7].statetype = (((42 as i32)) as u32);
__init[7].size = (((2048 as i32)) as u32);
__init[7].num_sps = (((2 as i32)) as u32);
__init[7].num_usptps = (((1 as i32)) as u32);
__init[7].pipeid = (((1 as i32)) as u32);
__init[7].location = (((3 as i32)) as u32);
__init[7].slice_region = (((1 as i32)) as u32);
__init[7].num_ctx = (((1 as i32)) as u32);
__init[8].statetype = (((43 as i32)) as u32);
__init[8].size = (((2048 as i32)) as u32);
__init[8].num_sps = (((2 as i32)) as u32);
__init[8].num_usptps = (((1 as i32)) as u32);
__init[8].pipeid = (((1 as i32)) as u32);
__init[8].location = (((3 as i32)) as u32);
__init[8].slice_region = (((1 as i32)) as u32);
__init[8].num_ctx = (((1 as i32)) as u32);
__init[9].statetype = (((44 as i32)) as u32);
__init[9].size = (((2048 as i32)) as u32);
__init[9].num_sps = (((2 as i32)) as u32);
__init[9].num_usptps = (((1 as i32)) as u32);
__init[9].pipeid = (((1 as i32)) as u32);
__init[9].location = (((3 as i32)) as u32);
__init[9].slice_region = (((1 as i32)) as u32);
__init[9].num_ctx = (((1 as i32)) as u32);
__init[10].statetype = (((45 as i32)) as u32);
__init[10].size = (((2048 as i32)) as u32);
__init[10].num_sps = (((2 as i32)) as u32);
__init[10].num_usptps = (((1 as i32)) as u32);
__init[10].pipeid = (((1 as i32)) as u32);
__init[10].location = (((3 as i32)) as u32);
__init[10].slice_region = (((1 as i32)) as u32);
__init[10].num_ctx = (((1 as i32)) as u32);
__init[11].statetype = (((46 as i32)) as u32);
__init[11].size = (((2048 as i32)) as u32);
__init[11].num_sps = (((2 as i32)) as u32);
__init[11].num_usptps = (((1 as i32)) as u32);
__init[11].pipeid = (((1 as i32)) as u32);
__init[11].location = (((3 as i32)) as u32);
__init[11].slice_region = (((1 as i32)) as u32);
__init[11].num_ctx = (((1 as i32)) as u32);
__init[12].statetype = (((47 as i32)) as u32);
__init[12].size = (((2048 as i32)) as u32);
__init[12].num_sps = (((2 as i32)) as u32);
__init[12].num_usptps = (((1 as i32)) as u32);
__init[12].pipeid = (((1 as i32)) as u32);
__init[12].location = (((3 as i32)) as u32);
__init[12].slice_region = (((1 as i32)) as u32);
__init[12].num_ctx = (((1 as i32)) as u32);
__init[13].statetype = (((48 as i32)) as u32);
__init[13].size = (((2048 as i32)) as u32);
__init[13].num_sps = (((2 as i32)) as u32);
__init[13].num_usptps = (((1 as i32)) as u32);
__init[13].pipeid = (((1 as i32)) as u32);
__init[13].location = (((3 as i32)) as u32);
__init[13].slice_region = (((1 as i32)) as u32);
__init[13].num_ctx = (((1 as i32)) as u32);
__init[14].statetype = (((49 as i32)) as u32);
__init[14].size = (((912 as i32)) as u32);
__init[14].num_sps = (((2 as i32)) as u32);
__init[14].num_usptps = (((1 as i32)) as u32);
__init[14].pipeid = (((1 as i32)) as u32);
__init[14].location = (((3 as i32)) as u32);
__init[14].slice_region = (((1 as i32)) as u32);
__init[14].num_ctx = (((1 as i32)) as u32);
__init[15].statetype = (((50 as i32)) as u32);
__init[15].size = (((2048 as i32)) as u32);
__init[15].num_sps = (((2 as i32)) as u32);
__init[15].num_usptps = (((1 as i32)) as u32);
__init[15].pipeid = (((1 as i32)) as u32);
__init[15].location = (((3 as i32)) as u32);
__init[15].slice_region = (((1 as i32)) as u32);
__init[15].num_ctx = (((1 as i32)) as u32);
__init[16].statetype = (((51 as i32)) as u32);
__init[16].size = (((2048 as i32)) as u32);
__init[16].num_sps = (((2 as i32)) as u32);
__init[16].num_usptps = (((1 as i32)) as u32);
__init[16].pipeid = (((1 as i32)) as u32);
__init[16].location = (((3 as i32)) as u32);
__init[16].slice_region = (((1 as i32)) as u32);
__init[16].num_ctx = (((1 as i32)) as u32);
__init[17].statetype = (((52 as i32)) as u32);
__init[17].size = (((256 as i32)) as u32);
__init[17].num_sps = (((2 as i32)) as u32);
__init[17].num_usptps = (((1 as i32)) as u32);
__init[17].pipeid = (((1 as i32)) as u32);
__init[17].location = (((3 as i32)) as u32);
__init[17].slice_region = (((1 as i32)) as u32);
__init[17].num_ctx = (((1 as i32)) as u32);
__init[18].statetype = (((53 as i32)) as u32);
__init[18].size = (((2048 as i32)) as u32);
__init[18].num_sps = (((2 as i32)) as u32);
__init[18].num_usptps = (((1 as i32)) as u32);
__init[18].pipeid = (((1 as i32)) as u32);
__init[18].location = (((3 as i32)) as u32);
__init[18].slice_region = (((1 as i32)) as u32);
__init[18].num_ctx = (((1 as i32)) as u32);
__init[19].statetype = (((54 as i32)) as u32);
__init[19].size = (((128 as i32)) as u32);
__init[19].num_sps = (((2 as i32)) as u32);
__init[19].num_usptps = (((1 as i32)) as u32);
__init[19].pipeid = (((1 as i32)) as u32);
__init[19].location = (((3 as i32)) as u32);
__init[19].slice_region = (((1 as i32)) as u32);
__init[19].num_ctx = (((1 as i32)) as u32);
__init[20].statetype = (((55 as i32)) as u32);
__init[20].size = (((128 as i32)) as u32);
__init[20].num_sps = (((2 as i32)) as u32);
__init[20].num_usptps = (((1 as i32)) as u32);
__init[20].pipeid = (((1 as i32)) as u32);
__init[20].location = (((3 as i32)) as u32);
__init[20].slice_region = (((1 as i32)) as u32);
__init[20].num_ctx = (((1 as i32)) as u32);
__init[21].statetype = (((56 as i32)) as u32);
__init[21].size = (((64 as i32)) as u32);
__init[21].num_sps = (((2 as i32)) as u32);
__init[21].num_usptps = (((1 as i32)) as u32);
__init[21].pipeid = (((1 as i32)) as u32);
__init[21].location = (((3 as i32)) as u32);
__init[21].slice_region = (((1 as i32)) as u32);
__init[21].num_ctx = (((1 as i32)) as u32);
__init[22].statetype = (((57 as i32)) as u32);
__init[22].size = (((512 as i32)) as u32);
__init[22].num_sps = (((2 as i32)) as u32);
__init[22].num_usptps = (((1 as i32)) as u32);
__init[22].pipeid = (((1 as i32)) as u32);
__init[22].location = (((3 as i32)) as u32);
__init[22].slice_region = (((1 as i32)) as u32);
__init[22].num_ctx = (((1 as i32)) as u32);
__init[23].statetype = (((58 as i32)) as u32);
__init[23].size = (((128 as i32)) as u32);
__init[23].num_sps = (((2 as i32)) as u32);
__init[23].num_usptps = (((1 as i32)) as u32);
__init[23].pipeid = (((1 as i32)) as u32);
__init[23].location = (((3 as i32)) as u32);
__init[23].slice_region = (((1 as i32)) as u32);
__init[23].num_ctx = (((1 as i32)) as u32);
__init[24].statetype = (((59 as i32)) as u32);
__init[24].size = (((2048 as i32)) as u32);
__init[24].num_sps = (((2 as i32)) as u32);
__init[24].num_usptps = (((1 as i32)) as u32);
__init[24].pipeid = (((1 as i32)) as u32);
__init[24].location = (((3 as i32)) as u32);
__init[24].slice_region = (((1 as i32)) as u32);
__init[24].num_ctx = (((1 as i32)) as u32);
__init[25].statetype = (((60 as i32)) as u32);
__init[25].size = (((2048 as i32)) as u32);
__init[25].num_sps = (((2 as i32)) as u32);
__init[25].num_usptps = (((1 as i32)) as u32);
__init[25].pipeid = (((1 as i32)) as u32);
__init[25].location = (((3 as i32)) as u32);
__init[25].slice_region = (((1 as i32)) as u32);
__init[25].num_ctx = (((1 as i32)) as u32);
__init[26].statetype = (((61 as i32)) as u32);
__init[26].size = (((2048 as i32)) as u32);
__init[26].num_sps = (((2 as i32)) as u32);
__init[26].num_usptps = (((1 as i32)) as u32);
__init[26].pipeid = (((1 as i32)) as u32);
__init[26].location = (((3 as i32)) as u32);
__init[26].slice_region = (((1 as i32)) as u32);
__init[26].num_ctx = (((1 as i32)) as u32);
__init[27].statetype = (((62 as i32)) as u32);
__init[27].size = (((2048 as i32)) as u32);
__init[27].num_sps = (((2 as i32)) as u32);
__init[27].num_usptps = (((1 as i32)) as u32);
__init[27].pipeid = (((1 as i32)) as u32);
__init[27].location = (((3 as i32)) as u32);
__init[27].slice_region = (((1 as i32)) as u32);
__init[27].num_ctx = (((1 as i32)) as u32);
__init[28].statetype = (((63 as i32)) as u32);
__init[28].size = (((2048 as i32)) as u32);
__init[28].num_sps = (((2 as i32)) as u32);
__init[28].num_usptps = (((1 as i32)) as u32);
__init[28].pipeid = (((1 as i32)) as u32);
__init[28].location = (((3 as i32)) as u32);
__init[28].slice_region = (((1 as i32)) as u32);
__init[28].num_ctx = (((1 as i32)) as u32);
__init[29].statetype = (((64 as i32)) as u32);
__init[29].size = (((1536 as i32)) as u32);
__init[29].num_sps = (((1 as i32)) as u32);
__init[29].num_usptps = (((1 as i32)) as u32);
__init[29].pipeid = (((1 as i32)) as u32);
__init[29].location = (0 as u32);
__init[29].slice_region = (0 as u32);
__init[29].num_ctx = (((1 as i32)) as u32);
__init[30].statetype = (((64 as i32)) as u32);
__init[30].size = (((32 as i32)) as u32);
__init[30].num_sps = (((1 as i32)) as u32);
__init[30].num_usptps = (((1 as i32)) as u32);
__init[30].pipeid = (((2 as i32)) as u32);
__init[30].location = (0 as u32);
__init[30].slice_region = (0 as u32);
__init[30].num_ctx = (((1 as i32)) as u32);
__init[31].statetype = (((65 as i32)) as u32);
__init[31].size = (((160 as i32)) as u32);
__init[31].num_sps = (((1 as i32)) as u32);
__init[31].num_usptps = (((1 as i32)) as u32);
__init[31].pipeid = (((1 as i32)) as u32);
__init[31].location = (0 as u32);
__init[31].slice_region = (0 as u32);
__init[31].num_ctx = (((1 as i32)) as u32);
__init[32].statetype = (((65 as i32)) as u32);
__init[32].size = (((12 as i32)) as u32);
__init[32].num_sps = (((1 as i32)) as u32);
__init[32].num_usptps = (((1 as i32)) as u32);
__init[32].pipeid = (((2 as i32)) as u32);
__init[32].location = (0 as u32);
__init[32].slice_region = (0 as u32);
__init[32].num_ctx = (((1 as i32)) as u32);
__init[33].statetype = (((65 as i32)) as u32);
__init[33].size = (((8 as i32)) as u32);
__init[33].num_sps = (((1 as i32)) as u32);
__init[33].num_usptps = (((1 as i32)) as u32);
__init[33].pipeid = (((3 as i32)) as u32);
__init[33].location = (0 as u32);
__init[33].slice_region = (0 as u32);
__init[33].num_ctx = (((1 as i32)) as u32);
__init[34].statetype = (((66 as i32)) as u32);
__init[34].size = (((72 as i32)) as u32);
__init[34].num_sps = (((1 as i32)) as u32);
__init[34].num_usptps = (((1 as i32)) as u32);
__init[34].pipeid = (((1 as i32)) as u32);
__init[34].location = (0 as u32);
__init[34].slice_region = (0 as u32);
__init[34].num_ctx = (((1 as i32)) as u32);
__init[35].statetype = (((66 as i32)) as u32);
__init[35].size = (((72 as i32)) as u32);
__init[35].num_sps = (((1 as i32)) as u32);
__init[35].num_usptps = (((1 as i32)) as u32);
__init[35].pipeid = (((2 as i32)) as u32);
__init[35].location = (0 as u32);
__init[35].slice_region = (0 as u32);
__init[35].num_ctx = (((1 as i32)) as u32);
__init[36].statetype = (((66 as i32)) as u32);
__init[36].size = (((32 as i32)) as u32);
__init[36].num_sps = (((1 as i32)) as u32);
__init[36].num_usptps = (((1 as i32)) as u32);
__init[36].pipeid = (((3 as i32)) as u32);
__init[36].location = (0 as u32);
__init[36].slice_region = (0 as u32);
__init[36].num_ctx = (((1 as i32)) as u32);
__init[37].statetype = (((67 as i32)) as u32);
__init[37].size = (((512 as i32)) as u32);
__init[37].num_sps = (((1 as i32)) as u32);
__init[37].num_usptps = (((1 as i32)) as u32);
__init[37].pipeid = (((1 as i32)) as u32);
__init[37].location = (0 as u32);
__init[37].slice_region = (0 as u32);
__init[37].num_ctx = (((1 as i32)) as u32);
__init[38].statetype = (((68 as i32)) as u32);
__init[38].size = (((1140 as i32)) as u32);
__init[38].num_sps = (((1 as i32)) as u32);
__init[38].num_usptps = (((1 as i32)) as u32);
__init[38].pipeid = (((1 as i32)) as u32);
__init[38].location = (0 as u32);
__init[38].slice_region = (0 as u32);
__init[38].num_ctx = (((1 as i32)) as u32);
__init[39].statetype = (((69 as i32)) as u32);
__init[39].size = (((256 as i32)) as u32);
__init[39].num_sps = (((1 as i32)) as u32);
__init[39].num_usptps = (((1 as i32)) as u32);
__init[39].pipeid = (((1 as i32)) as u32);
__init[39].location = (0 as u32);
__init[39].slice_region = (0 as u32);
__init[39].num_ctx = (((1 as i32)) as u32);
__init[40].statetype = (((69 as i32)) as u32);
__init[40].size = (((256 as i32)) as u32);
__init[40].num_sps = (((1 as i32)) as u32);
__init[40].num_usptps = (((1 as i32)) as u32);
__init[40].pipeid = (((2 as i32)) as u32);
__init[40].location = (0 as u32);
__init[40].slice_region = (0 as u32);
__init[40].num_ctx = (((1 as i32)) as u32);
__init[41].statetype = (((70 as i32)) as u32);
__init[41].size = (((256 as i32)) as u32);
__init[41].num_sps = (((1 as i32)) as u32);
__init[41].num_usptps = (((1 as i32)) as u32);
__init[41].pipeid = (((1 as i32)) as u32);
__init[41].location = (0 as u32);
__init[41].slice_region = (0 as u32);
__init[41].num_ctx = (((1 as i32)) as u32);
__init[42].statetype = (((71 as i32)) as u32);
__init[42].size = (((1024 as i32)) as u32);
__init[42].num_sps = (((1 as i32)) as u32);
__init[42].num_usptps = (((1 as i32)) as u32);
__init[42].pipeid = (((1 as i32)) as u32);
__init[42].location = (0 as u32);
__init[42].slice_region = (0 as u32);
__init[42].num_ctx = (((1 as i32)) as u32);
__init[43].statetype = (((71 as i32)) as u32);
__init[43].size = (((1024 as i32)) as u32);
__init[43].num_sps = (((1 as i32)) as u32);
__init[43].num_usptps = (((1 as i32)) as u32);
__init[43].pipeid = (((2 as i32)) as u32);
__init[43].location = (0 as u32);
__init[43].slice_region = (0 as u32);
__init[43].num_ctx = (((1 as i32)) as u32);
__init[44].statetype = (((72 as i32)) as u32);
__init[44].size = (((2048 as i32)) as u32);
__init[44].num_sps = (((1 as i32)) as u32);
__init[44].num_usptps = (((1 as i32)) as u32);
__init[44].pipeid = (((1 as i32)) as u32);
__init[44].location = (0 as u32);
__init[44].slice_region = (0 as u32);
__init[44].num_ctx = (((1 as i32)) as u32);
__init[45].statetype = (((73 as i32)) as u32);
__init[45].size = (((448 as i32)) as u32);
__init[45].num_sps = (((1 as i32)) as u32);
__init[45].num_usptps = (((1 as i32)) as u32);
__init[45].pipeid = (((1 as i32)) as u32);
__init[45].location = (0 as u32);
__init[45].slice_region = (0 as u32);
__init[45].num_ctx = (((1 as i32)) as u32);
__init[46].statetype = (((73 as i32)) as u32);
__init[46].size = (((448 as i32)) as u32);
__init[46].num_sps = (((1 as i32)) as u32);
__init[46].num_usptps = (((1 as i32)) as u32);
__init[46].pipeid = (((2 as i32)) as u32);
__init[46].location = (0 as u32);
__init[46].slice_region = (0 as u32);
__init[46].num_ctx = (((1 as i32)) as u32);
__init[47].statetype = (((74 as i32)) as u32);
__init[47].size = (((768 as i32)) as u32);
__init[47].num_sps = (((1 as i32)) as u32);
__init[47].num_usptps = (((1 as i32)) as u32);
__init[47].pipeid = (((1 as i32)) as u32);
__init[47].location = (0 as u32);
__init[47].slice_region = (0 as u32);
__init[47].num_ctx = (((1 as i32)) as u32);
__init[48].statetype = (((74 as i32)) as u32);
__init[48].size = (((384 as i32)) as u32);
__init[48].num_sps = (((1 as i32)) as u32);
__init[48].num_usptps = (((1 as i32)) as u32);
__init[48].pipeid = (((3 as i32)) as u32);
__init[48].location = (0 as u32);
__init[48].slice_region = (0 as u32);
__init[48].num_ctx = (((1 as i32)) as u32);
__init[49].statetype = (((75 as i32)) as u32);
__init[49].size = (((64 as i32)) as u32);
__init[49].num_sps = (((1 as i32)) as u32);
__init[49].num_usptps = (((1 as i32)) as u32);
__init[49].pipeid = (((1 as i32)) as u32);
__init[49].location = (0 as u32);
__init[49].slice_region = (0 as u32);
__init[49].num_ctx = (((1 as i32)) as u32);
__init[50].statetype = (((75 as i32)) as u32);
__init[50].size = (((64 as i32)) as u32);
__init[50].num_sps = (((1 as i32)) as u32);
__init[50].num_usptps = (((1 as i32)) as u32);
__init[50].pipeid = (((2 as i32)) as u32);
__init[50].location = (0 as u32);
__init[50].slice_region = (0 as u32);
__init[50].num_ctx = (((1 as i32)) as u32);
__init[51].statetype = (((76 as i32)) as u32);
__init[51].size = (((64 as i32)) as u32);
__init[51].num_sps = (((1 as i32)) as u32);
__init[51].num_usptps = (((1 as i32)) as u32);
__init[51].pipeid = (((1 as i32)) as u32);
__init[51].location = (0 as u32);
__init[51].slice_region = (0 as u32);
__init[51].num_ctx = (((1 as i32)) as u32);
__init[52].statetype = (((76 as i32)) as u32);
__init[52].size = (((64 as i32)) as u32);
__init[52].num_sps = (((1 as i32)) as u32);
__init[52].num_usptps = (((1 as i32)) as u32);
__init[52].pipeid = (((3 as i32)) as u32);
__init[52].location = (0 as u32);
__init[52].slice_region = (0 as u32);
__init[52].num_ctx = (((1 as i32)) as u32);
__init[53].statetype = (((77 as i32)) as u32);
__init[53].size = (((16 as i32)) as u32);
__init[53].num_sps = (((1 as i32)) as u32);
__init[53].num_usptps = (((1 as i32)) as u32);
__init[53].pipeid = (((1 as i32)) as u32);
__init[53].location = (0 as u32);
__init[53].slice_region = (0 as u32);
__init[53].num_ctx = (((1 as i32)) as u32);
__init[54].statetype = (((77 as i32)) as u32);
__init[54].size = (((16 as i32)) as u32);
__init[54].num_sps = (((1 as i32)) as u32);
__init[54].num_usptps = (((1 as i32)) as u32);
__init[54].pipeid = (((2 as i32)) as u32);
__init[54].location = (0 as u32);
__init[54].slice_region = (0 as u32);
__init[54].num_ctx = (((1 as i32)) as u32);
__init[55].statetype = (((78 as i32)) as u32);
__init[55].size = (((16 as i32)) as u32);
__init[55].num_sps = (((1 as i32)) as u32);
__init[55].num_usptps = (((1 as i32)) as u32);
__init[55].pipeid = (((1 as i32)) as u32);
__init[55].location = (0 as u32);
__init[55].slice_region = (0 as u32);
__init[55].num_ctx = (((1 as i32)) as u32);
__init[56].statetype = (((78 as i32)) as u32);
__init[56].size = (((16 as i32)) as u32);
__init[56].num_sps = (((1 as i32)) as u32);
__init[56].num_usptps = (((1 as i32)) as u32);
__init[56].pipeid = (((3 as i32)) as u32);
__init[56].location = (0 as u32);
__init[56].slice_region = (0 as u32);
__init[56].num_ctx = (((1 as i32)) as u32);
__init[57].statetype = (((79 as i32)) as u32);
__init[57].size = (((1344 as i32)) as u32);
__init[57].num_sps = (((1 as i32)) as u32);
__init[57].num_usptps = (((1 as i32)) as u32);
__init[57].pipeid = (((1 as i32)) as u32);
__init[57].location = (0 as u32);
__init[57].slice_region = (0 as u32);
__init[57].num_ctx = (((1 as i32)) as u32);
__init[58].statetype = (((79 as i32)) as u32);
__init[58].size = (((1344 as i32)) as u32);
__init[58].num_sps = (((1 as i32)) as u32);
__init[58].num_usptps = (((1 as i32)) as u32);
__init[58].pipeid = (((2 as i32)) as u32);
__init[58].location = (0 as u32);
__init[58].slice_region = (0 as u32);
__init[58].num_ctx = (((1 as i32)) as u32);
__init[59].statetype = (((80 as i32)) as u32);
__init[59].size = (((2048 as i32)) as u32);
__init[59].num_sps = (((1 as i32)) as u32);
__init[59].num_usptps = (((1 as i32)) as u32);
__init[59].pipeid = (((1 as i32)) as u32);
__init[59].location = (0 as u32);
__init[59].slice_region = (0 as u32);
__init[59].num_ctx = (((1 as i32)) as u32);
__init[60].statetype = (((80 as i32)) as u32);
__init[60].size = (((176 as i32)) as u32);
__init[60].num_sps = (((1 as i32)) as u32);
__init[60].num_usptps = (((1 as i32)) as u32);
__init[60].pipeid = (((3 as i32)) as u32);
__init[60].location = (0 as u32);
__init[60].slice_region = (0 as u32);
__init[60].num_ctx = (((1 as i32)) as u32);
__init[61].statetype = (((81 as i32)) as u32);
__init[61].size = (((2048 as i32)) as u32);
__init[61].num_sps = (((1 as i32)) as u32);
__init[61].num_usptps = (((1 as i32)) as u32);
__init[61].pipeid = (((1 as i32)) as u32);
__init[61].location = (0 as u32);
__init[61].slice_region = (0 as u32);
__init[61].num_ctx = (((1 as i32)) as u32);
__init[62].statetype = (((82 as i32)) as u32);
__init[62].size = (((2048 as i32)) as u32);
__init[62].num_sps = (((1 as i32)) as u32);
__init[62].num_usptps = (((1 as i32)) as u32);
__init[62].pipeid = (((1 as i32)) as u32);
__init[62].location = (0 as u32);
__init[62].slice_region = (0 as u32);
__init[62].num_ctx = (((1 as i32)) as u32);
__init[63].statetype = (((82 as i32)) as u32);
__init[63].size = (((2048 as i32)) as u32);
__init[63].num_sps = (((1 as i32)) as u32);
__init[63].num_usptps = (((1 as i32)) as u32);
__init[63].pipeid = (((2 as i32)) as u32);
__init[63].location = (0 as u32);
__init[63].slice_region = (0 as u32);
__init[63].num_ctx = (((1 as i32)) as u32);
__init[64].statetype = (((82 as i32)) as u32);
__init[64].size = (((512 as i32)) as u32);
__init[64].num_sps = (((1 as i32)) as u32);
__init[64].num_usptps = (((1 as i32)) as u32);
__init[64].pipeid = (((3 as i32)) as u32);
__init[64].location = (0 as u32);
__init[64].slice_region = (0 as u32);
__init[64].num_ctx = (((1 as i32)) as u32);
__init[65].statetype = (((83 as i32)) as u32);
__init[65].size = (((2048 as i32)) as u32);
__init[65].num_sps = (((1 as i32)) as u32);
__init[65].num_usptps = (((1 as i32)) as u32);
__init[65].pipeid = (((1 as i32)) as u32);
__init[65].location = (0 as u32);
__init[65].slice_region = (0 as u32);
__init[65].num_ctx = (((1 as i32)) as u32);
__init[66].statetype = (((83 as i32)) as u32);
__init[66].size = (((2048 as i32)) as u32);
__init[66].num_sps = (((1 as i32)) as u32);
__init[66].num_usptps = (((1 as i32)) as u32);
__init[66].pipeid = (((2 as i32)) as u32);
__init[66].location = (0 as u32);
__init[66].slice_region = (0 as u32);
__init[66].num_ctx = (((1 as i32)) as u32);
__init[67].statetype = (((84 as i32)) as u32);
__init[67].size = (((2048 as i32)) as u32);
__init[67].num_sps = (((1 as i32)) as u32);
__init[67].num_usptps = (((1 as i32)) as u32);
__init[67].pipeid = (((1 as i32)) as u32);
__init[67].location = (0 as u32);
__init[67].slice_region = (0 as u32);
__init[67].num_ctx = (((1 as i32)) as u32);
__init[68].statetype = (((84 as i32)) as u32);
__init[68].size = (((2048 as i32)) as u32);
__init[68].num_sps = (((1 as i32)) as u32);
__init[68].num_usptps = (((1 as i32)) as u32);
__init[68].pipeid = (((3 as i32)) as u32);
__init[68].location = (0 as u32);
__init[68].slice_region = (0 as u32);
__init[68].num_ctx = (((1 as i32)) as u32);
__init[69].statetype = (((85 as i32)) as u32);
__init[69].size = (((96 as i32)) as u32);
__init[69].num_sps = (((1 as i32)) as u32);
__init[69].num_usptps = (((1 as i32)) as u32);
__init[69].pipeid = (((1 as i32)) as u32);
__init[69].location = (0 as u32);
__init[69].slice_region = (0 as u32);
__init[69].num_ctx = (((1 as i32)) as u32);
__init[70].statetype = (((85 as i32)) as u32);
__init[70].size = (((96 as i32)) as u32);
__init[70].num_sps = (((1 as i32)) as u32);
__init[70].num_usptps = (((1 as i32)) as u32);
__init[70].pipeid = (((2 as i32)) as u32);
__init[70].location = (0 as u32);
__init[70].slice_region = (0 as u32);
__init[70].num_ctx = (((1 as i32)) as u32);
__init[71].statetype = (((86 as i32)) as u32);
__init[71].size = (((1536 as i32)) as u32);
__init[71].num_sps = (((1 as i32)) as u32);
__init[71].num_usptps = (((1 as i32)) as u32);
__init[71].pipeid = (((1 as i32)) as u32);
__init[71].location = (0 as u32);
__init[71].slice_region = (0 as u32);
__init[71].num_ctx = (((1 as i32)) as u32);
__init[72].statetype = (((86 as i32)) as u32);
__init[72].size = (((18 as i32)) as u32);
__init[72].num_sps = (((1 as i32)) as u32);
__init[72].num_usptps = (((1 as i32)) as u32);
__init[72].pipeid = (((3 as i32)) as u32);
__init[72].location = (0 as u32);
__init[72].slice_region = (0 as u32);
__init[72].num_ctx = (((1 as i32)) as u32);
__init[73].statetype = (((87 as i32)) as u32);
__init[73].size = (((64 as i32)) as u32);
__init[73].num_sps = (((1 as i32)) as u32);
__init[73].num_usptps = (((1 as i32)) as u32);
__init[73].pipeid = (((1 as i32)) as u32);
__init[73].location = (0 as u32);
__init[73].slice_region = (0 as u32);
__init[73].num_ctx = (((1 as i32)) as u32);
__init[74].statetype = (((87 as i32)) as u32);
__init[74].size = (((16 as i32)) as u32);
__init[74].num_sps = (((1 as i32)) as u32);
__init[74].num_usptps = (((1 as i32)) as u32);
__init[74].pipeid = (((2 as i32)) as u32);
__init[74].location = (0 as u32);
__init[74].slice_region = (0 as u32);
__init[74].num_ctx = (((1 as i32)) as u32);
__init[75].statetype = (((87 as i32)) as u32);
__init[75].size = (((4 as i32)) as u32);
__init[75].num_sps = (((1 as i32)) as u32);
__init[75].num_usptps = (((1 as i32)) as u32);
__init[75].pipeid = (((3 as i32)) as u32);
__init[75].location = (0 as u32);
__init[75].slice_region = (0 as u32);
__init[75].num_ctx = (((1 as i32)) as u32);
__init[76].statetype = (((88 as i32)) as u32);
__init[76].size = (((64 as i32)) as u32);
__init[76].num_sps = (((1 as i32)) as u32);
__init[76].num_usptps = (((1 as i32)) as u32);
__init[76].pipeid = (((1 as i32)) as u32);
__init[76].location = (0 as u32);
__init[76].slice_region = (0 as u32);
__init[76].num_ctx = (((1 as i32)) as u32);
__init[77].statetype = (((88 as i32)) as u32);
__init[77].size = (((64 as i32)) as u32);
__init[77].num_sps = (((1 as i32)) as u32);
__init[77].num_usptps = (((1 as i32)) as u32);
__init[77].pipeid = (((2 as i32)) as u32);
__init[77].location = (0 as u32);
__init[77].slice_region = (0 as u32);
__init[77].num_ctx = (((1 as i32)) as u32);
__init[78].statetype = (((89 as i32)) as u32);
__init[78].size = (((96 as i32)) as u32);
__init[78].num_sps = (((1 as i32)) as u32);
__init[78].num_usptps = (((1 as i32)) as u32);
__init[78].pipeid = (((1 as i32)) as u32);
__init[78].location = (0 as u32);
__init[78].slice_region = (0 as u32);
__init[78].num_ctx = (((1 as i32)) as u32);
__init[79].statetype = (((89 as i32)) as u32);
__init[79].size = (((32 as i32)) as u32);
__init[79].num_sps = (((1 as i32)) as u32);
__init[79].num_usptps = (((1 as i32)) as u32);
__init[79].pipeid = (((3 as i32)) as u32);
__init[79].location = (0 as u32);
__init[79].slice_region = (0 as u32);
__init[79].num_ctx = (((1 as i32)) as u32);
__init[80].statetype = (((90 as i32)) as u32);
__init[80].size = (((960 as i32)) as u32);
__init[80].num_sps = (((1 as i32)) as u32);
__init[80].num_usptps = (((1 as i32)) as u32);
__init[80].pipeid = (((1 as i32)) as u32);
__init[80].location = (0 as u32);
__init[80].slice_region = (0 as u32);
__init[80].num_ctx = (((1 as i32)) as u32);
__init[81].statetype = (((90 as i32)) as u32);
__init[81].size = (((640 as i32)) as u32);
__init[81].num_sps = (((1 as i32)) as u32);
__init[81].num_usptps = (((1 as i32)) as u32);
__init[81].pipeid = (((2 as i32)) as u32);
__init[81].location = (0 as u32);
__init[81].slice_region = (0 as u32);
__init[81].num_ctx = (((1 as i32)) as u32);
__init[82].statetype = (((90 as i32)) as u32);
__init[82].size = (((80 as i32)) as u32);
__init[82].num_sps = (((1 as i32)) as u32);
__init[82].num_usptps = (((1 as i32)) as u32);
__init[82].pipeid = (((3 as i32)) as u32);
__init[82].location = (0 as u32);
__init[82].slice_region = (0 as u32);
__init[82].num_ctx = (((1 as i32)) as u32);
__init[83].statetype = (((91 as i32)) as u32);
__init[83].size = (((20 as i32)) as u32);
__init[83].num_sps = (((1 as i32)) as u32);
__init[83].num_usptps = (((1 as i32)) as u32);
__init[83].pipeid = (((1 as i32)) as u32);
__init[83].location = (0 as u32);
__init[83].slice_region = (0 as u32);
__init[83].num_ctx = (((1 as i32)) as u32);
__init[84].statetype = (((91 as i32)) as u32);
__init[84].size = (((12 as i32)) as u32);
__init[84].num_sps = (((1 as i32)) as u32);
__init[84].num_usptps = (((1 as i32)) as u32);
__init[84].pipeid = (((2 as i32)) as u32);
__init[84].location = (0 as u32);
__init[84].slice_region = (0 as u32);
__init[84].num_ctx = (((1 as i32)) as u32);
__init[85].statetype = (((92 as i32)) as u32);
__init[85].size = (((2048 as i32)) as u32);
__init[85].num_sps = (((1 as i32)) as u32);
__init[85].num_usptps = (((1 as i32)) as u32);
__init[85].pipeid = (((1 as i32)) as u32);
__init[85].location = (0 as u32);
__init[85].slice_region = (0 as u32);
__init[85].num_ctx = (((1 as i32)) as u32);
__init[86].statetype = (((93 as i32)) as u32);
__init[86].size = (((1024 as i32)) as u32);
__init[86].num_sps = (((1 as i32)) as u32);
__init[86].num_usptps = (((1 as i32)) as u32);
__init[86].pipeid = (((1 as i32)) as u32);
__init[86].location = (0 as u32);
__init[86].slice_region = (0 as u32);
__init[86].num_ctx = (((1 as i32)) as u32);
__init[87].statetype = (((94 as i32)) as u32);
__init[87].size = (((392 as i32)) as u32);
__init[87].num_sps = (((1 as i32)) as u32);
__init[87].num_usptps = (((1 as i32)) as u32);
__init[87].pipeid = (((1 as i32)) as u32);
__init[87].location = (0 as u32);
__init[87].slice_region = (0 as u32);
__init[87].num_ctx = (((1 as i32)) as u32);
__init[88].statetype = (((94 as i32)) as u32);
__init[88].size = (((392 as i32)) as u32);
__init[88].num_sps = (((1 as i32)) as u32);
__init[88].num_usptps = (((1 as i32)) as u32);
__init[88].pipeid = (((2 as i32)) as u32);
__init[88].location = (0 as u32);
__init[88].slice_region = (0 as u32);
__init[88].num_ctx = (((1 as i32)) as u32);
__init[89].statetype = (((94 as i32)) as u32);
__init[89].size = (((192 as i32)) as u32);
__init[89].num_sps = (((1 as i32)) as u32);
__init[89].num_usptps = (((1 as i32)) as u32);
__init[89].pipeid = (((3 as i32)) as u32);
__init[89].location = (0 as u32);
__init[89].slice_region = (0 as u32);
__init[89].num_ctx = (((1 as i32)) as u32);
__init[90].statetype = (((95 as i32)) as u32);
__init[90].size = (((2048 as i32)) as u32);
__init[90].num_sps = (((1 as i32)) as u32);
__init[90].num_usptps = (((1 as i32)) as u32);
__init[90].pipeid = (((1 as i32)) as u32);
__init[90].location = (0 as u32);
__init[90].slice_region = (0 as u32);
__init[90].num_ctx = (((1 as i32)) as u32);
__init[91].statetype = (((96 as i32)) as u32);
__init[91].size = (((32 as i32)) as u32);
__init[91].num_sps = (((1 as i32)) as u32);
__init[91].num_usptps = (((1 as i32)) as u32);
__init[91].pipeid = (((1 as i32)) as u32);
__init[91].location = (0 as u32);
__init[91].slice_region = (0 as u32);
__init[91].num_ctx = (((1 as i32)) as u32);
__init[92].statetype = (((97 as i32)) as u32);
__init[92].size = (((128 as i32)) as u32);
__init[92].num_sps = (((1 as i32)) as u32);
__init[92].num_usptps = (((1 as i32)) as u32);
__init[92].pipeid = (((1 as i32)) as u32);
__init[92].location = (0 as u32);
__init[92].slice_region = (0 as u32);
__init[92].num_ctx = (((1 as i32)) as u32);
__init[93].statetype = (((97 as i32)) as u32);
__init[93].size = (((128 as i32)) as u32);
__init[93].num_sps = (((1 as i32)) as u32);
__init[93].num_usptps = (((1 as i32)) as u32);
__init[93].pipeid = (((2 as i32)) as u32);
__init[93].location = (0 as u32);
__init[93].slice_region = (0 as u32);
__init[93].num_ctx = (((1 as i32)) as u32);
__init[94].statetype = (((97 as i32)) as u32);
__init[94].size = (((128 as i32)) as u32);
__init[94].num_sps = (((1 as i32)) as u32);
__init[94].num_usptps = (((1 as i32)) as u32);
__init[94].pipeid = (((3 as i32)) as u32);
__init[94].location = (0 as u32);
__init[94].slice_region = (0 as u32);
__init[94].num_ctx = (((1 as i32)) as u32);
__init[95].statetype = (((98 as i32)) as u32);
__init[95].size = (((16 as i32)) as u32);
__init[95].num_sps = (((1 as i32)) as u32);
__init[95].num_usptps = (((1 as i32)) as u32);
__init[95].pipeid = (((1 as i32)) as u32);
__init[95].location = (0 as u32);
__init[95].slice_region = (0 as u32);
__init[95].num_ctx = (((1 as i32)) as u32);
__init[96].statetype = (((99 as i32)) as u32);
__init[96].size = (((52 as i32)) as u32);
__init[96].num_sps = (((1 as i32)) as u32);
__init[96].num_usptps = (((1 as i32)) as u32);
__init[96].pipeid = (((1 as i32)) as u32);
__init[96].location = (0 as u32);
__init[96].slice_region = (0 as u32);
__init[96].num_ctx = (((1 as i32)) as u32);
__init[97].statetype = (((99 as i32)) as u32);
__init[97].size = (((52 as i32)) as u32);
__init[97].num_sps = (((1 as i32)) as u32);
__init[97].num_usptps = (((1 as i32)) as u32);
__init[97].pipeid = (((2 as i32)) as u32);
__init[97].location = (0 as u32);
__init[97].slice_region = (0 as u32);
__init[97].num_ctx = (((1 as i32)) as u32);
__init[98].statetype = (((99 as i32)) as u32);
__init[98].size = (((32 as i32)) as u32);
__init[98].num_sps = (((1 as i32)) as u32);
__init[98].num_usptps = (((1 as i32)) as u32);
__init[98].pipeid = (((3 as i32)) as u32);
__init[98].location = (0 as u32);
__init[98].slice_region = (0 as u32);
__init[98].num_ctx = (((1 as i32)) as u32);
__init } };
    pub static mut gen8_0_0_cp_clusters: [gen8_cluster_registers; 10] = unsafe { { let mut __init: [gen8_cluster_registers; 10] = core::mem::zeroed();
__init[0].cluster_id = (0 as u32);
__init[0].slice_region = (0 as u32);
__init[0].pipe_id = (0 as u32);
__init[0].context_id = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_cp_cp_pipe_none_registers))) as *const u32);
__init[1].cluster_id = (0 as u32);
__init[1].slice_region = (0 as u32);
__init[1].pipe_id = (((1 as i32)) as u32);
__init[1].context_id = (0 as u32);
__init[1].regs = (((&raw const (gen8_0_0_cp_cp_pipe_br_registers))) as *const u32);
__init[2].cluster_id = (0 as u32);
__init[2].slice_region = (((1 as i32)) as u32);
__init[2].pipe_id = (((1 as i32)) as u32);
__init[2].context_id = (0 as u32);
__init[2].regs = (((&raw const (gen8_0_0_cp_slice_cp_pipe_br_registers))) as *const u32);
__init[3].cluster_id = (0 as u32);
__init[3].slice_region = (0 as u32);
__init[3].pipe_id = (((2 as i32)) as u32);
__init[3].context_id = (0 as u32);
__init[3].regs = (((&raw const (gen8_0_0_cp_cp_pipe_bv_registers))) as *const u32);
__init[4].cluster_id = (0 as u32);
__init[4].slice_region = (((1 as i32)) as u32);
__init[4].pipe_id = (((2 as i32)) as u32);
__init[4].context_id = (0 as u32);
__init[4].regs = (((&raw const (gen8_0_0_cp_slice_cp_pipe_bv_registers))) as *const u32);
__init[5].cluster_id = (0 as u32);
__init[5].slice_region = (0 as u32);
__init[5].pipe_id = (((3 as i32)) as u32);
__init[5].context_id = (0 as u32);
__init[5].regs = (((&raw const (gen8_0_0_cp_cp_pipe_lpac_registers))) as *const u32);
__init[6].cluster_id = (0 as u32);
__init[6].slice_region = (0 as u32);
__init[6].pipe_id = (((4 as i32)) as u32);
__init[6].context_id = (0 as u32);
__init[6].regs = (((&raw const (gen8_0_0_cp_cp_pipe_aqe0_registers))) as *const u32);
__init[7].cluster_id = (0 as u32);
__init[7].slice_region = (0 as u32);
__init[7].pipe_id = (((5 as i32)) as u32);
__init[7].context_id = (0 as u32);
__init[7].regs = (((&raw const (gen8_0_0_cp_cp_pipe_aqe1_registers))) as *const u32);
__init[8].cluster_id = (0 as u32);
__init[8].slice_region = (0 as u32);
__init[8].pipe_id = (((6 as i32)) as u32);
__init[8].context_id = (0 as u32);
__init[8].regs = (((&raw const (gen8_0_0_cp_cp_pipe_dde_br_registers))) as *const u32);
__init[9].cluster_id = (0 as u32);
__init[9].slice_region = (0 as u32);
__init[9].pipe_id = (((7 as i32)) as u32);
__init[9].context_id = (0 as u32);
__init[9].regs = (((&raw const (gen8_0_0_cp_cp_pipe_dde_bv_registers))) as *const u32);
__init } };
    pub static gen8_0_0_cp_cp_pipe_none_registers: [u32; 30] = unsafe { { let mut __init: [u32; 30] = core::mem::zeroed();
__init[0] = (((2048 as i32)) as u32);
__init[1] = (((2078 as i32)) as u32);
__init[2] = (((2080 as i32)) as u32);
__init[3] = (((2093 as i32)) as u32);
__init[4] = (((2104 as i32)) as u32);
__init[5] = (((2110 as i32)) as u32);
__init[6] = (((2112 as i32)) as u32);
__init[7] = (((2119 as i32)) as u32);
__init[8] = (((2123 as i32)) as u32);
__init[9] = (((2124 as i32)) as u32);
__init[10] = (((2128 as i32)) as u32);
__init[11] = (((2191 as i32)) as u32);
__init[12] = (((2229 as i32)) as u32);
__init[13] = (((2230 as i32)) as u32);
__init[14] = (((2240 as i32)) as u32);
__init[15] = (((2251 as i32)) as u32);
__init[16] = (((2256 as i32)) as u32);
__init[17] = (((2276 as i32)) as u32);
__init[18] = (((2279 as i32)) as u32);
__init[19] = (((2286 as i32)) as u32);
__init[20] = (((2298 as i32)) as u32);
__init[21] = (((2301 as i32)) as u32);
__init[22] = (((2344 as i32)) as u32);
__init[23] = (((2345 as i32)) as u32);
__init[24] = (((2392 as i32)) as u32);
__init[25] = (((2395 as i32)) as u32);
__init[26] = (((2432 as i32)) as u32);
__init[27] = (((2559 as i32)) as u32);
__init[28] = (!((0 as u32)));
__init[29] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cp_cp_pipe_br_registers: [u32; 18] = unsafe { { let mut __init: [u32; 18] = core::mem::zeroed();
__init[0] = (((2096 as i32)) as u32);
__init[1] = (((2103 as i32)) as u32);
__init[2] = (((2125 as i32)) as u32);
__init[3] = (((2127 as i32)) as u32);
__init[4] = (((2208 as i32)) as u32);
__init[5] = (((2228 as i32)) as u32);
__init[6] = (((2231 as i32)) as u32);
__init[7] = (((2235 as i32)) as u32);
__init[8] = (((2288 as i32)) as u32);
__init[9] = (((2297 as i32)) as u32);
__init[10] = (((2304 as i32)) as u32);
__init[11] = (((2334 as i32)) as u32);
__init[12] = (((2336 as i32)) as u32);
__init[13] = (((2342 as i32)) as u32);
__init[14] = (((2352 as i32)) as u32);
__init[15] = (((2362 as i32)) as u32);
__init[16] = (!((0 as u32)));
__init[17] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cp_slice_cp_pipe_br_registers: [u32; 10] = unsafe { { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (((2816 as i32)) as u32);
__init[1] = (((2828 as i32)) as u32);
__init[2] = (((2832 as i32)) as u32);
__init[3] = (((2832 as i32)) as u32);
__init[4] = (((2944 as i32)) as u32);
__init[5] = (((2948 as i32)) as u32);
__init[6] = (((2960 as i32)) as u32);
__init[7] = (((2963 as i32)) as u32);
__init[8] = (!((0 as u32)));
__init[9] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cp_cp_pipe_bv_registers: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((2096 as i32)) as u32);
__init[1] = (((2101 as i32)) as u32);
__init[2] = (((2125 as i32)) as u32);
__init[3] = (((2127 as i32)) as u32);
__init[4] = (((2224 as i32)) as u32);
__init[5] = (((2228 as i32)) as u32);
__init[6] = (((2231 as i32)) as u32);
__init[7] = (((2235 as i32)) as u32);
__init[8] = (((2288 as i32)) as u32);
__init[9] = (((2297 as i32)) as u32);
__init[10] = (((2304 as i32)) as u32);
__init[11] = (((2323 as i32)) as u32);
__init[12] = (((2328 as i32)) as u32);
__init[13] = (((2333 as i32)) as u32);
__init[14] = (((2336 as i32)) as u32);
__init[15] = (((2341 as i32)) as u32);
__init[16] = (((2352 as i32)) as u32);
__init[17] = (((2362 as i32)) as u32);
__init[18] = (!((0 as u32)));
__init[19] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cp_slice_cp_pipe_bv_registers: [u32; 10] = unsafe { { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (((2816 as i32)) as u32);
__init[1] = (((2828 as i32)) as u32);
__init[2] = (((2832 as i32)) as u32);
__init[3] = (((2832 as i32)) as u32);
__init[4] = (((2944 as i32)) as u32);
__init[5] = (((2948 as i32)) as u32);
__init[6] = (((2960 as i32)) as u32);
__init[7] = (((2963 as i32)) as u32);
__init[8] = (!((0 as u32)));
__init[9] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cp_cp_pipe_lpac_registers: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((2096 as i32)) as u32);
__init[1] = (((2103 as i32)) as u32);
__init[2] = (((2125 as i32)) as u32);
__init[3] = (((2127 as i32)) as u32);
__init[4] = (((2208 as i32)) as u32);
__init[5] = (((2228 as i32)) as u32);
__init[6] = (((2231 as i32)) as u32);
__init[7] = (((2235 as i32)) as u32);
__init[8] = (((2288 as i32)) as u32);
__init[9] = (((2293 as i32)) as u32);
__init[10] = (((2296 as i32)) as u32);
__init[11] = (((2297 as i32)) as u32);
__init[12] = (((2304 as i32)) as u32);
__init[13] = (((2323 as i32)) as u32);
__init[14] = (((2328 as i32)) as u32);
__init[15] = (((2333 as i32)) as u32);
__init[16] = (((2336 as i32)) as u32);
__init[17] = (((2341 as i32)) as u32);
__init[18] = (!((0 as u32)));
__init[19] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cp_cp_pipe_aqe0_registers: [u32; 22] = unsafe { { let mut __init: [u32; 22] = core::mem::zeroed();
__init[0] = (((2125 as i32)) as u32);
__init[1] = (((2125 as i32)) as u32);
__init[2] = (((2224 as i32)) as u32);
__init[3] = (((2228 as i32)) as u32);
__init[4] = (((2231 as i32)) as u32);
__init[5] = (((2233 as i32)) as u32);
__init[6] = (((2235 as i32)) as u32);
__init[7] = (((2235 as i32)) as u32);
__init[8] = (((2288 as i32)) as u32);
__init[9] = (((2289 as i32)) as u32);
__init[10] = (((2292 as i32)) as u32);
__init[11] = (((2293 as i32)) as u32);
__init[12] = (((2296 as i32)) as u32);
__init[13] = (((2297 as i32)) as u32);
__init[14] = (((2320 as i32)) as u32);
__init[15] = (((2323 as i32)) as u32);
__init[16] = (((2333 as i32)) as u32);
__init[17] = (((2333 as i32)) as u32);
__init[18] = (((2341 as i32)) as u32);
__init[19] = (((2341 as i32)) as u32);
__init[20] = (!((0 as u32)));
__init[21] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cp_cp_pipe_aqe1_registers: [u32; 22] = unsafe { { let mut __init: [u32; 22] = core::mem::zeroed();
__init[0] = (((2125 as i32)) as u32);
__init[1] = (((2125 as i32)) as u32);
__init[2] = (((2224 as i32)) as u32);
__init[3] = (((2228 as i32)) as u32);
__init[4] = (((2231 as i32)) as u32);
__init[5] = (((2233 as i32)) as u32);
__init[6] = (((2235 as i32)) as u32);
__init[7] = (((2235 as i32)) as u32);
__init[8] = (((2288 as i32)) as u32);
__init[9] = (((2289 as i32)) as u32);
__init[10] = (((2292 as i32)) as u32);
__init[11] = (((2293 as i32)) as u32);
__init[12] = (((2296 as i32)) as u32);
__init[13] = (((2297 as i32)) as u32);
__init[14] = (((2320 as i32)) as u32);
__init[15] = (((2323 as i32)) as u32);
__init[16] = (((2333 as i32)) as u32);
__init[17] = (((2333 as i32)) as u32);
__init[18] = (((2341 as i32)) as u32);
__init[19] = (((2341 as i32)) as u32);
__init[20] = (!((0 as u32)));
__init[21] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cp_cp_pipe_dde_br_registers: [u32; 28] = unsafe { { let mut __init: [u32; 28] = core::mem::zeroed();
__init[0] = (((2125 as i32)) as u32);
__init[1] = (((2125 as i32)) as u32);
__init[2] = (((2224 as i32)) as u32);
__init[3] = (((2228 as i32)) as u32);
__init[4] = (((2231 as i32)) as u32);
__init[5] = (((2233 as i32)) as u32);
__init[6] = (((2235 as i32)) as u32);
__init[7] = (((2235 as i32)) as u32);
__init[8] = (((2288 as i32)) as u32);
__init[9] = (((2289 as i32)) as u32);
__init[10] = (((2292 as i32)) as u32);
__init[11] = (((2293 as i32)) as u32);
__init[12] = (((2296 as i32)) as u32);
__init[13] = (((2297 as i32)) as u32);
__init[14] = (((2302 as i32)) as u32);
__init[15] = (((2303 as i32)) as u32);
__init[16] = (((2320 as i32)) as u32);
__init[17] = (((2323 as i32)) as u32);
__init[18] = (((2328 as i32)) as u32);
__init[19] = (((2328 as i32)) as u32);
__init[20] = (((2332 as i32)) as u32);
__init[21] = (((2334 as i32)) as u32);
__init[22] = (((2336 as i32)) as u32);
__init[23] = (((2337 as i32)) as u32);
__init[24] = (((2340 as i32)) as u32);
__init[25] = (((2341 as i32)) as u32);
__init[26] = (!((0 as u32)));
__init[27] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_cp_cp_pipe_dde_bv_registers: [u32; 28] = unsafe { { let mut __init: [u32; 28] = core::mem::zeroed();
__init[0] = (((2125 as i32)) as u32);
__init[1] = (((2125 as i32)) as u32);
__init[2] = (((2224 as i32)) as u32);
__init[3] = (((2228 as i32)) as u32);
__init[4] = (((2231 as i32)) as u32);
__init[5] = (((2233 as i32)) as u32);
__init[6] = (((2235 as i32)) as u32);
__init[7] = (((2235 as i32)) as u32);
__init[8] = (((2288 as i32)) as u32);
__init[9] = (((2289 as i32)) as u32);
__init[10] = (((2292 as i32)) as u32);
__init[11] = (((2293 as i32)) as u32);
__init[12] = (((2296 as i32)) as u32);
__init[13] = (((2297 as i32)) as u32);
__init[14] = (((2302 as i32)) as u32);
__init[15] = (((2303 as i32)) as u32);
__init[16] = (((2320 as i32)) as u32);
__init[17] = (((2323 as i32)) as u32);
__init[18] = (((2328 as i32)) as u32);
__init[19] = (((2328 as i32)) as u32);
__init[20] = (((2332 as i32)) as u32);
__init[21] = (((2333 as i32)) as u32);
__init[22] = (((2336 as i32)) as u32);
__init[23] = (((2337 as i32)) as u32);
__init[24] = (((2340 as i32)) as u32);
__init[25] = (((2341 as i32)) as u32);
__init[26] = (!((0 as u32)));
__init[27] = (!((0 as u32)));
__init } };
    pub static mut gen8_0_0_mvc_clusters: [gen8_cluster_registers; 48] = unsafe { { let mut __init: [gen8_cluster_registers; 48] = core::mem::zeroed();
__init[0].cluster_id = (0 as u32);
__init[0].slice_region = (0 as u32);
__init[0].pipe_id = (((1 as i32)) as u32);
__init[0].context_id = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_non_context_pipe_br_registers))) as *const u32);
__init[1].cluster_id = (0 as u32);
__init[1].slice_region = (((1 as i32)) as u32);
__init[1].pipe_id = (((1 as i32)) as u32);
__init[1].context_id = (0 as u32);
__init[1].regs = (((&raw const (gen8_0_0_non_context_slice_pipe_br_registers))) as *const u32);
__init[2].cluster_id = (0 as u32);
__init[2].slice_region = (0 as u32);
__init[2].pipe_id = (((2 as i32)) as u32);
__init[2].context_id = (0 as u32);
__init[2].regs = (((&raw const (gen8_0_0_non_context_pipe_bv_registers))) as *const u32);
__init[3].cluster_id = (0 as u32);
__init[3].slice_region = (((1 as i32)) as u32);
__init[3].pipe_id = (((2 as i32)) as u32);
__init[3].context_id = (0 as u32);
__init[3].regs = (((&raw const (gen8_0_0_non_context_slice_pipe_bv_registers))) as *const u32);
__init[4].cluster_id = (0 as u32);
__init[4].slice_region = (0 as u32);
__init[4].pipe_id = (((3 as i32)) as u32);
__init[4].context_id = (0 as u32);
__init[4].regs = (((&raw const (gen8_0_0_non_context_pipe_lpac_registers))) as *const u32);
__init[5].cluster_id = (0 as u32);
__init[5].slice_region = (0 as u32);
__init[5].pipe_id = (((1 as i32)) as u32);
__init[5].context_id = (0 as u32);
__init[5].regs = (((&raw const (gen8_0_0_non_context_rb_pipe_br_rbp_registers))) as *const u32);
__init[5].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[6].cluster_id = (0 as u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].pipe_id = (((1 as i32)) as u32);
__init[6].context_id = (0 as u32);
__init[6].regs = (((&raw const (gen8_0_0_non_context_rb_slice_pipe_br_rac_registers))) as *const u32);
__init[6].sel = (((&raw const (gen8_0_0_rb_rac_sel))) as *const sel_reg);
__init[7].cluster_id = (0 as u32);
__init[7].slice_region = (((1 as i32)) as u32);
__init[7].pipe_id = (((1 as i32)) as u32);
__init[7].context_id = (0 as u32);
__init[7].regs = (((&raw const (gen8_0_0_non_context_rb_slice_pipe_br_rbp_registers))) as *const u32);
__init[7].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[8].cluster_id = (((9 as i32)) as u32);
__init[8].slice_region = (((1 as i32)) as u32);
__init[8].pipe_id = (((1 as i32)) as u32);
__init[8].context_id = (((2 as i32)) as u32);
__init[8].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rac_registers))) as *const u32);
__init[8].sel = (((&raw const (gen8_0_0_rb_rac_sel))) as *const sel_reg);
__init[9].cluster_id = (((9 as i32)) as u32);
__init[9].slice_region = (((1 as i32)) as u32);
__init[9].pipe_id = (((1 as i32)) as u32);
__init[9].context_id = (((3 as i32)) as u32);
__init[9].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rac_registers))) as *const u32);
__init[9].sel = (((&raw const (gen8_0_0_rb_rac_sel))) as *const sel_reg);
__init[10].cluster_id = (((9 as i32)) as u32);
__init[10].slice_region = (((1 as i32)) as u32);
__init[10].pipe_id = (((1 as i32)) as u32);
__init[10].context_id = (((2 as i32)) as u32);
__init[10].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rbp_registers))) as *const u32);
__init[10].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[11].cluster_id = (((9 as i32)) as u32);
__init[11].slice_region = (((1 as i32)) as u32);
__init[11].pipe_id = (((1 as i32)) as u32);
__init[11].context_id = (((3 as i32)) as u32);
__init[11].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rbp_registers))) as *const u32);
__init[11].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[12].cluster_id = (((4 as i32)) as u32);
__init[12].slice_region = (((1 as i32)) as u32);
__init[12].pipe_id = (((1 as i32)) as u32);
__init[12].context_id = (((2 as i32)) as u32);
__init[12].regs = (((&raw const (gen8_0_0_gras_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[13].cluster_id = (((4 as i32)) as u32);
__init[13].slice_region = (((1 as i32)) as u32);
__init[13].pipe_id = (((1 as i32)) as u32);
__init[13].context_id = (((3 as i32)) as u32);
__init[13].regs = (((&raw const (gen8_0_0_gras_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[14].cluster_id = (((6 as i32)) as u32);
__init[14].slice_region = (((1 as i32)) as u32);
__init[14].pipe_id = (((1 as i32)) as u32);
__init[14].context_id = (((2 as i32)) as u32);
__init[14].regs = (((&raw const (gen8_0_0_gras_slice_pipe_br_cluster_gras_registers))) as *const u32);
__init[15].cluster_id = (((6 as i32)) as u32);
__init[15].slice_region = (((1 as i32)) as u32);
__init[15].pipe_id = (((1 as i32)) as u32);
__init[15].context_id = (((3 as i32)) as u32);
__init[15].regs = (((&raw const (gen8_0_0_gras_slice_pipe_br_cluster_gras_registers))) as *const u32);
__init[16].cluster_id = (((4 as i32)) as u32);
__init[16].slice_region = (((1 as i32)) as u32);
__init[16].pipe_id = (((2 as i32)) as u32);
__init[16].context_id = (((2 as i32)) as u32);
__init[16].regs = (((&raw const (gen8_0_0_gras_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[17].cluster_id = (((4 as i32)) as u32);
__init[17].slice_region = (((1 as i32)) as u32);
__init[17].pipe_id = (((2 as i32)) as u32);
__init[17].context_id = (((3 as i32)) as u32);
__init[17].regs = (((&raw const (gen8_0_0_gras_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[18].cluster_id = (((6 as i32)) as u32);
__init[18].slice_region = (((1 as i32)) as u32);
__init[18].pipe_id = (((2 as i32)) as u32);
__init[18].context_id = (((2 as i32)) as u32);
__init[18].regs = (((&raw const (gen8_0_0_gras_slice_pipe_bv_cluster_gras_registers))) as *const u32);
__init[19].cluster_id = (((6 as i32)) as u32);
__init[19].slice_region = (((1 as i32)) as u32);
__init[19].pipe_id = (((2 as i32)) as u32);
__init[19].context_id = (((3 as i32)) as u32);
__init[19].regs = (((&raw const (gen8_0_0_gras_slice_pipe_bv_cluster_gras_registers))) as *const u32);
__init[20].cluster_id = (((1 as i32)) as u32);
__init[20].slice_region = (0 as u32);
__init[20].pipe_id = (((1 as i32)) as u32);
__init[20].context_id = (((2 as i32)) as u32);
__init[20].regs = (((&raw const (gen8_0_0_pc_pipe_br_cluster_fe_us_registers))) as *const u32);
__init[21].cluster_id = (((1 as i32)) as u32);
__init[21].slice_region = (0 as u32);
__init[21].pipe_id = (((1 as i32)) as u32);
__init[21].context_id = (((3 as i32)) as u32);
__init[21].regs = (((&raw const (gen8_0_0_pc_pipe_br_cluster_fe_us_registers))) as *const u32);
__init[22].cluster_id = (((2 as i32)) as u32);
__init[22].slice_region = (((1 as i32)) as u32);
__init[22].pipe_id = (((1 as i32)) as u32);
__init[22].context_id = (((2 as i32)) as u32);
__init[22].regs = (((&raw const (gen8_0_0_pc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[23].cluster_id = (((2 as i32)) as u32);
__init[23].slice_region = (((1 as i32)) as u32);
__init[23].pipe_id = (((1 as i32)) as u32);
__init[23].context_id = (((3 as i32)) as u32);
__init[23].regs = (((&raw const (gen8_0_0_pc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[24].cluster_id = (((1 as i32)) as u32);
__init[24].slice_region = (0 as u32);
__init[24].pipe_id = (((2 as i32)) as u32);
__init[24].context_id = (((2 as i32)) as u32);
__init[24].regs = (((&raw const (gen8_0_0_pc_pipe_bv_cluster_fe_us_registers))) as *const u32);
__init[25].cluster_id = (((1 as i32)) as u32);
__init[25].slice_region = (0 as u32);
__init[25].pipe_id = (((2 as i32)) as u32);
__init[25].context_id = (((3 as i32)) as u32);
__init[25].regs = (((&raw const (gen8_0_0_pc_pipe_bv_cluster_fe_us_registers))) as *const u32);
__init[26].cluster_id = (((2 as i32)) as u32);
__init[26].slice_region = (((1 as i32)) as u32);
__init[26].pipe_id = (((2 as i32)) as u32);
__init[26].context_id = (((2 as i32)) as u32);
__init[26].regs = (((&raw const (gen8_0_0_pc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[27].cluster_id = (((2 as i32)) as u32);
__init[27].slice_region = (((1 as i32)) as u32);
__init[27].pipe_id = (((2 as i32)) as u32);
__init[27].context_id = (((3 as i32)) as u32);
__init[27].regs = (((&raw const (gen8_0_0_pc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[28].cluster_id = (((2 as i32)) as u32);
__init[28].slice_region = (((1 as i32)) as u32);
__init[28].pipe_id = (((1 as i32)) as u32);
__init[28].context_id = (((2 as i32)) as u32);
__init[28].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[29].cluster_id = (((2 as i32)) as u32);
__init[29].slice_region = (((1 as i32)) as u32);
__init[29].pipe_id = (((1 as i32)) as u32);
__init[29].context_id = (((3 as i32)) as u32);
__init[29].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[30].cluster_id = (((2 as i32)) as u32);
__init[30].slice_region = (((1 as i32)) as u32);
__init[30].pipe_id = (((2 as i32)) as u32);
__init[30].context_id = (((2 as i32)) as u32);
__init[30].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[31].cluster_id = (((2 as i32)) as u32);
__init[31].slice_region = (((1 as i32)) as u32);
__init[31].pipe_id = (((2 as i32)) as u32);
__init[31].context_id = (((3 as i32)) as u32);
__init[31].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[32].cluster_id = (((2 as i32)) as u32);
__init[32].slice_region = (((1 as i32)) as u32);
__init[32].pipe_id = (((1 as i32)) as u32);
__init[32].context_id = (((2 as i32)) as u32);
__init[32].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[33].cluster_id = (((2 as i32)) as u32);
__init[33].slice_region = (((1 as i32)) as u32);
__init[33].pipe_id = (((1 as i32)) as u32);
__init[33].context_id = (((3 as i32)) as u32);
__init[33].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[34].cluster_id = (((4 as i32)) as u32);
__init[34].slice_region = (((1 as i32)) as u32);
__init[34].pipe_id = (((1 as i32)) as u32);
__init[34].context_id = (((2 as i32)) as u32);
__init[34].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[35].cluster_id = (((4 as i32)) as u32);
__init[35].slice_region = (((1 as i32)) as u32);
__init[35].pipe_id = (((1 as i32)) as u32);
__init[35].context_id = (((3 as i32)) as u32);
__init[35].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[36].cluster_id = (((5 as i32)) as u32);
__init[36].slice_region = (0 as u32);
__init[36].pipe_id = (((1 as i32)) as u32);
__init[36].context_id = (((2 as i32)) as u32);
__init[36].regs = (((&raw const (gen8_0_0_vpc_pipe_br_cluster_vpc_us_registers))) as *const u32);
__init[37].cluster_id = (((5 as i32)) as u32);
__init[37].slice_region = (0 as u32);
__init[37].pipe_id = (((1 as i32)) as u32);
__init[37].context_id = (((3 as i32)) as u32);
__init[37].regs = (((&raw const (gen8_0_0_vpc_pipe_br_cluster_vpc_us_registers))) as *const u32);
__init[38].cluster_id = (((8 as i32)) as u32);
__init[38].slice_region = (((1 as i32)) as u32);
__init[38].pipe_id = (((1 as i32)) as u32);
__init[38].context_id = (((2 as i32)) as u32);
__init[38].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_ps_registers))) as *const u32);
__init[39].cluster_id = (((8 as i32)) as u32);
__init[39].slice_region = (((1 as i32)) as u32);
__init[39].pipe_id = (((1 as i32)) as u32);
__init[39].context_id = (((3 as i32)) as u32);
__init[39].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_ps_registers))) as *const u32);
__init[40].cluster_id = (((2 as i32)) as u32);
__init[40].slice_region = (((1 as i32)) as u32);
__init[40].pipe_id = (((2 as i32)) as u32);
__init[40].context_id = (((2 as i32)) as u32);
__init[40].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[41].cluster_id = (((2 as i32)) as u32);
__init[41].slice_region = (((1 as i32)) as u32);
__init[41].pipe_id = (((2 as i32)) as u32);
__init[41].context_id = (((3 as i32)) as u32);
__init[41].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[42].cluster_id = (((4 as i32)) as u32);
__init[42].slice_region = (((1 as i32)) as u32);
__init[42].pipe_id = (((2 as i32)) as u32);
__init[42].context_id = (((2 as i32)) as u32);
__init[42].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[43].cluster_id = (((4 as i32)) as u32);
__init[43].slice_region = (((1 as i32)) as u32);
__init[43].pipe_id = (((2 as i32)) as u32);
__init[43].context_id = (((3 as i32)) as u32);
__init[43].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[44].cluster_id = (((5 as i32)) as u32);
__init[44].slice_region = (0 as u32);
__init[44].pipe_id = (((2 as i32)) as u32);
__init[44].context_id = (((2 as i32)) as u32);
__init[44].regs = (((&raw const (gen8_0_0_vpc_pipe_bv_cluster_vpc_us_registers))) as *const u32);
__init[45].cluster_id = (((5 as i32)) as u32);
__init[45].slice_region = (0 as u32);
__init[45].pipe_id = (((2 as i32)) as u32);
__init[45].context_id = (((3 as i32)) as u32);
__init[45].regs = (((&raw const (gen8_0_0_vpc_pipe_bv_cluster_vpc_us_registers))) as *const u32);
__init[46].cluster_id = (((8 as i32)) as u32);
__init[46].slice_region = (((1 as i32)) as u32);
__init[46].pipe_id = (((2 as i32)) as u32);
__init[46].context_id = (((2 as i32)) as u32);
__init[46].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_ps_registers))) as *const u32);
__init[47].cluster_id = (((8 as i32)) as u32);
__init[47].slice_region = (((1 as i32)) as u32);
__init[47].pipe_id = (((2 as i32)) as u32);
__init[47].context_id = (((3 as i32)) as u32);
__init[47].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_ps_registers))) as *const u32);
__init } };
    pub static gen8_0_0_non_context_pipe_br_registers: [u32; 24] = unsafe { { let mut __init: [u32; 24] = core::mem::zeroed();
__init[0] = (((38400 as i32)) as u32);
__init[1] = (((38405 as i32)) as u32);
__init[2] = (((38416 as i32)) as u32);
__init[3] = (((38423 as i32)) as u32);
__init[4] = (((38432 as i32)) as u32);
__init[5] = (((38439 as i32)) as u32);
__init[6] = (((38512 as i32)) as u32);
__init[7] = (((38523 as i32)) as u32);
__init[8] = (((40448 as i32)) as u32);
__init[9] = (((40452 as i32)) as u32);
__init[10] = (((40454 as i32)) as u32);
__init[11] = (((40469 as i32)) as u32);
__init[12] = (((40471 as i32)) as u32);
__init[13] = (((40483 as i32)) as u32);
__init[14] = (((40496 as i32)) as u32);
__init[15] = (((40511 as i32)) as u32);
__init[16] = (((40528 as i32)) as u32);
__init[17] = (((40537 as i32)) as u32);
__init[18] = (((40544 as i32)) as u32);
__init[19] = (((40549 as i32)) as u32);
__init[20] = (((53760 as i32)) as u32);
__init[21] = (((54783 as i32)) as u32);
__init[22] = (!((0 as u32)));
__init[23] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_non_context_slice_pipe_br_registers: [u32; 44] = unsafe { { let mut __init: [u32; 44] = core::mem::zeroed();
__init[0] = (((34304 as i32)) as u32);
__init[1] = (((34306 as i32)) as u32);
__init[2] = (((34320 as i32)) as u32);
__init[3] = (((34323 as i32)) as u32);
__init[4] = (((34560 as i32)) as u32);
__init[5] = (((34563 as i32)) as u32);
__init[6] = (((34576 as i32)) as u32);
__init[7] = (((34579 as i32)) as u32);
__init[8] = (((34592 as i32)) as u32);
__init[9] = (((34595 as i32)) as u32);
__init[10] = (((34608 as i32)) as u32);
__init[11] = (((34611 as i32)) as u32);
__init[12] = (((34624 as i32)) as u32);
__init[13] = (((34628 as i32)) as u32);
__init[14] = (((38528 as i32)) as u32);
__init[15] = (((38529 as i32)) as u32);
__init[16] = (((38544 as i32)) as u32);
__init[17] = (((38555 as i32)) as u32);
__init[18] = (((38720 as i32)) as u32);
__init[19] = (((38725 as i32)) as u32);
__init[20] = (((38736 as i32)) as u32);
__init[21] = (((38747 as i32)) as u32);
__init[22] = (((38768 as i32)) as u32);
__init[23] = (((38895 as i32)) as u32);
__init[24] = (((40704 as i32)) as u32);
__init[25] = (((40719 as i32)) as u32);
__init[26] = (((40736 as i32)) as u32);
__init[27] = (((40739 as i32)) as u32);
__init[28] = (((40752 as i32)) as u32);
__init[29] = (((40753 as i32)) as u32);
__init[30] = (((42496 as i32)) as u32);
__init[31] = (((42496 as i32)) as u32);
__init[32] = (((42499 as i32)) as u32);
__init[33] = (((42499 as i32)) as u32);
__init[34] = (((42512 as i32)) as u32);
__init[35] = (((42527 as i32)) as u32);
__init[36] = (((42544 as i32)) as u32);
__init[37] = (((42546 as i32)) as u32);
__init[38] = (((42552 as i32)) as u32);
__init[39] = (((42556 as i32)) as u32);
__init[40] = (((42560 as i32)) as u32);
__init[41] = (((42623 as i32)) as u32);
__init[42] = (!((0 as u32)));
__init[43] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_non_context_pipe_bv_registers: [u32; 24] = unsafe { { let mut __init: [u32; 24] = core::mem::zeroed();
__init[0] = (((38400 as i32)) as u32);
__init[1] = (((38405 as i32)) as u32);
__init[2] = (((38416 as i32)) as u32);
__init[3] = (((38423 as i32)) as u32);
__init[4] = (((38432 as i32)) as u32);
__init[5] = (((38439 as i32)) as u32);
__init[6] = (((38512 as i32)) as u32);
__init[7] = (((38523 as i32)) as u32);
__init[8] = (((40448 as i32)) as u32);
__init[9] = (((40452 as i32)) as u32);
__init[10] = (((40454 as i32)) as u32);
__init[11] = (((40469 as i32)) as u32);
__init[12] = (((40471 as i32)) as u32);
__init[13] = (((40483 as i32)) as u32);
__init[14] = (((40496 as i32)) as u32);
__init[15] = (((40511 as i32)) as u32);
__init[16] = (((40528 as i32)) as u32);
__init[17] = (((40537 as i32)) as u32);
__init[18] = (((40544 as i32)) as u32);
__init[19] = (((40549 as i32)) as u32);
__init[20] = (((53760 as i32)) as u32);
__init[21] = (((54783 as i32)) as u32);
__init[22] = (!((0 as u32)));
__init[23] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_non_context_slice_pipe_bv_registers: [u32; 44] = unsafe { { let mut __init: [u32; 44] = core::mem::zeroed();
__init[0] = (((34304 as i32)) as u32);
__init[1] = (((34306 as i32)) as u32);
__init[2] = (((34320 as i32)) as u32);
__init[3] = (((34323 as i32)) as u32);
__init[4] = (((34560 as i32)) as u32);
__init[5] = (((34563 as i32)) as u32);
__init[6] = (((34576 as i32)) as u32);
__init[7] = (((34579 as i32)) as u32);
__init[8] = (((34592 as i32)) as u32);
__init[9] = (((34595 as i32)) as u32);
__init[10] = (((34608 as i32)) as u32);
__init[11] = (((34611 as i32)) as u32);
__init[12] = (((34624 as i32)) as u32);
__init[13] = (((34628 as i32)) as u32);
__init[14] = (((38528 as i32)) as u32);
__init[15] = (((38529 as i32)) as u32);
__init[16] = (((38544 as i32)) as u32);
__init[17] = (((38555 as i32)) as u32);
__init[18] = (((38720 as i32)) as u32);
__init[19] = (((38725 as i32)) as u32);
__init[20] = (((38736 as i32)) as u32);
__init[21] = (((38747 as i32)) as u32);
__init[22] = (((38768 as i32)) as u32);
__init[23] = (((38895 as i32)) as u32);
__init[24] = (((40704 as i32)) as u32);
__init[25] = (((40719 as i32)) as u32);
__init[26] = (((40736 as i32)) as u32);
__init[27] = (((40739 as i32)) as u32);
__init[28] = (((40752 as i32)) as u32);
__init[29] = (((40753 as i32)) as u32);
__init[30] = (((42496 as i32)) as u32);
__init[31] = (((42496 as i32)) as u32);
__init[32] = (((42499 as i32)) as u32);
__init[33] = (((42499 as i32)) as u32);
__init[34] = (((42512 as i32)) as u32);
__init[35] = (((42527 as i32)) as u32);
__init[36] = (((42544 as i32)) as u32);
__init[37] = (((42546 as i32)) as u32);
__init[38] = (((42552 as i32)) as u32);
__init[39] = (((42556 as i32)) as u32);
__init[40] = (((42560 as i32)) as u32);
__init[41] = (((42623 as i32)) as u32);
__init[42] = (!((0 as u32)));
__init[43] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_non_context_pipe_lpac_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((3604 as i32)) as u32);
__init[1] = (((3604 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_non_context_rb_pipe_br_rbp_registers: [u32; 10] = unsafe { { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (((36608 as i32)) as u32);
__init[1] = (((36615 as i32)) as u32);
__init[2] = (((36624 as i32)) as u32);
__init[3] = (((36629 as i32)) as u32);
__init[4] = (((36640 as i32)) as u32);
__init[5] = (((36649 as i32)) as u32);
__init[6] = (((36656 as i32)) as u32);
__init[7] = (((36657 as i32)) as u32);
__init[8] = (!((0 as u32)));
__init[9] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_rb_rbp_sel: sel_reg = unsafe { { let mut __init: sel_reg = core::mem::zeroed();
__init.host_reg = (((36411 as i32)) as u32);
__init.cd_reg = (((36413 as i32)) as u32);
__init.val = (((9 as i32)) as u32);
__init } };
    pub static gen8_0_0_non_context_rb_slice_pipe_br_rac_registers: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((36361 as i32)) as u32);
__init[1] = (((36363 as i32)) as u32);
__init[2] = (((36368 as i32)) as u32);
__init[3] = (((36375 as i32)) as u32);
__init[4] = (((36433 as i32)) as u32);
__init[5] = (((36442 as i32)) as u32);
__init[6] = (((36457 as i32)) as u32);
__init[7] = (((36463 as i32)) as u32);
__init[8] = (((36512 as i32)) as u32);
__init[9] = (((36515 as i32)) as u32);
__init[10] = (!((0 as u32)));
__init[11] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_rb_rac_sel: sel_reg = unsafe { { let mut __init: sel_reg = core::mem::zeroed();
__init.host_reg = (((36411 as i32)) as u32);
__init.cd_reg = (((36413 as i32)) as u32);
__init.val = (0 as u32);
__init } };
    pub static gen8_0_0_non_context_rb_slice_pipe_br_rbp_registers: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((36353 as i32)) as u32);
__init[1] = (((36353 as i32)) as u32);
__init[2] = (((36356 as i32)) as u32);
__init[3] = (((36356 as i32)) as u32);
__init[4] = (((36358 as i32)) as u32);
__init[5] = (((36360 as i32)) as u32);
__init[6] = (((36364 as i32)) as u32);
__init[7] = (((36364 as i32)) as u32);
__init[8] = (((36376 as i32)) as u32);
__init[9] = (((36380 as i32)) as u32);
__init[10] = (((36411 as i32)) as u32);
__init[11] = (((36416 as i32)) as u32);
__init[12] = (((36432 as i32)) as u32);
__init[13] = (((36432 as i32)) as u32);
__init[14] = (((36445 as i32)) as u32);
__init[15] = (((36445 as i32)) as u32);
__init[16] = (((36471 as i32)) as u32);
__init[17] = (((36479 as i32)) as u32);
__init[18] = (!((0 as u32)));
__init[19] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_rb_slice_pipe_br_cluster_ps_rac_registers: [u32; 74] = unsafe { { let mut __init: [u32; 74] = core::mem::zeroed();
__init[0] = (((34818 as i32)) as u32);
__init[1] = (((34818 as i32)) as u32);
__init[2] = (((34820 as i32)) as u32);
__init[3] = (((34826 as i32)) as u32);
__init[4] = (((34830 as i32)) as u32);
__init[5] = (((34833 as i32)) as u32);
__init[6] = (((34835 as i32)) as u32);
__init[7] = (((34836 as i32)) as u32);
__init[8] = (((34840 as i32)) as u32);
__init[9] = (((34846 as i32)) as u32);
__init[10] = (((34849 as i32)) as u32);
__init[11] = (((34849 as i32)) as u32);
__init[12] = (((34851 as i32)) as u32);
__init[13] = (((34854 as i32)) as u32);
__init[14] = (((34857 as i32)) as u32);
__init[15] = (((34857 as i32)) as u32);
__init[16] = (((34859 as i32)) as u32);
__init[17] = (((34862 as i32)) as u32);
__init[18] = (((34865 as i32)) as u32);
__init[19] = (((34865 as i32)) as u32);
__init[20] = (((34867 as i32)) as u32);
__init[21] = (((34870 as i32)) as u32);
__init[22] = (((34873 as i32)) as u32);
__init[23] = (((34873 as i32)) as u32);
__init[24] = (((34875 as i32)) as u32);
__init[25] = (((34878 as i32)) as u32);
__init[26] = (((34881 as i32)) as u32);
__init[27] = (((34881 as i32)) as u32);
__init[28] = (((34883 as i32)) as u32);
__init[29] = (((34886 as i32)) as u32);
__init[30] = (((34889 as i32)) as u32);
__init[31] = (((34889 as i32)) as u32);
__init[32] = (((34891 as i32)) as u32);
__init[33] = (((34894 as i32)) as u32);
__init[34] = (((34897 as i32)) as u32);
__init[35] = (((34897 as i32)) as u32);
__init[36] = (((34899 as i32)) as u32);
__init[37] = (((34902 as i32)) as u32);
__init[38] = (((34905 as i32)) as u32);
__init[39] = (((34905 as i32)) as u32);
__init[40] = (((34907 as i32)) as u32);
__init[41] = (((34910 as i32)) as u32);
__init[42] = (((34912 as i32)) as u32);
__init[43] = (((34916 as i32)) as u32);
__init[44] = (((34928 as i32)) as u32);
__init[45] = (((34928 as i32)) as u32);
__init[46] = (((34931 as i32)) as u32);
__init[47] = (((34934 as i32)) as u32);
__init[48] = (((34936 as i32)) as u32);
__init[49] = (((34937 as i32)) as u32);
__init[50] = (((34946 as i32)) as u32);
__init[51] = (((34949 as i32)) as u32);
__init[52] = (((34951 as i32)) as u32);
__init[53] = (((34953 as i32)) as u32);
__init[54] = (((34961 as i32)) as u32);
__init[55] = (((34961 as i32)) as u32);
__init[56] = (((34968 as i32)) as u32);
__init[57] = (((34969 as i32)) as u32);
__init[58] = (((34992 as i32)) as u32);
__init[59] = (((35023 as i32)) as u32);
__init[60] = (((35045 as i32)) as u32);
__init[61] = (((35045 as i32)) as u32);
__init[62] = (((35060 as i32)) as u32);
__init[63] = (((35061 as i32)) as u32);
__init[64] = (((35120 as i32)) as u32);
__init[65] = (((35127 as i32)) as u32);
__init[66] = (((35840 as i32)) as u32);
__init[67] = (((35841 as i32)) as u32);
__init[68] = (((35864 as i32)) as u32);
__init[69] = (((35871 as i32)) as u32);
__init[70] = (((35878 as i32)) as u32);
__init[71] = (((35892 as i32)) as u32);
__init[72] = (!((0 as u32)));
__init[73] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_rb_slice_pipe_br_cluster_ps_rbp_registers: [u32; 74] = unsafe { { let mut __init: [u32; 74] = core::mem::zeroed();
__init[0] = (((34816 as i32)) as u32);
__init[1] = (((34817 as i32)) as u32);
__init[2] = (((34819 as i32)) as u32);
__init[3] = (((34819 as i32)) as u32);
__init[4] = (((34827 as i32)) as u32);
__init[5] = (((34829 as i32)) as u32);
__init[6] = (((34834 as i32)) as u32);
__init[7] = (((34834 as i32)) as u32);
__init[8] = (((34837 as i32)) as u32);
__init[9] = (((34838 as i32)) as u32);
__init[10] = (((34848 as i32)) as u32);
__init[11] = (((34848 as i32)) as u32);
__init[12] = (((34850 as i32)) as u32);
__init[13] = (((34850 as i32)) as u32);
__init[14] = (((34855 as i32)) as u32);
__init[15] = (((34856 as i32)) as u32);
__init[16] = (((34858 as i32)) as u32);
__init[17] = (((34858 as i32)) as u32);
__init[18] = (((34863 as i32)) as u32);
__init[19] = (((34864 as i32)) as u32);
__init[20] = (((34866 as i32)) as u32);
__init[21] = (((34866 as i32)) as u32);
__init[22] = (((34871 as i32)) as u32);
__init[23] = (((34872 as i32)) as u32);
__init[24] = (((34874 as i32)) as u32);
__init[25] = (((34874 as i32)) as u32);
__init[26] = (((34879 as i32)) as u32);
__init[27] = (((34880 as i32)) as u32);
__init[28] = (((34882 as i32)) as u32);
__init[29] = (((34882 as i32)) as u32);
__init[30] = (((34887 as i32)) as u32);
__init[31] = (((34888 as i32)) as u32);
__init[32] = (((34890 as i32)) as u32);
__init[33] = (((34890 as i32)) as u32);
__init[34] = (((34895 as i32)) as u32);
__init[35] = (((34896 as i32)) as u32);
__init[36] = (((34898 as i32)) as u32);
__init[37] = (((34898 as i32)) as u32);
__init[38] = (((34903 as i32)) as u32);
__init[39] = (((34904 as i32)) as u32);
__init[40] = (((34906 as i32)) as u32);
__init[41] = (((34906 as i32)) as u32);
__init[42] = (((34911 as i32)) as u32);
__init[43] = (((34911 as i32)) as u32);
__init[44] = (((34917 as i32)) as u32);
__init[45] = (((34917 as i32)) as u32);
__init[46] = (((34929 as i32)) as u32);
__init[47] = (((34930 as i32)) as u32);
__init[48] = (((34935 as i32)) as u32);
__init[49] = (((34935 as i32)) as u32);
__init[50] = (((34944 as i32)) as u32);
__init[51] = (((34945 as i32)) as u32);
__init[52] = (((34950 as i32)) as u32);
__init[53] = (((34950 as i32)) as u32);
__init[54] = (((34960 as i32)) as u32);
__init[55] = (((34960 as i32)) as u32);
__init[56] = (((35024 as i32)) as u32);
__init[57] = (((35044 as i32)) as u32);
__init[58] = (((35046 as i32)) as u32);
__init[59] = (((35046 as i32)) as u32);
__init[60] = (((35048 as i32)) as u32);
__init[61] = (((35050 as i32)) as u32);
__init[62] = (((35056 as i32)) as u32);
__init[63] = (((35057 as i32)) as u32);
__init[64] = (((35072 as i32)) as u32);
__init[65] = (((35098 as i32)) as u32);
__init[66] = (((35111 as i32)) as u32);
__init[67] = (((35112 as i32)) as u32);
__init[68] = (((35863 as i32)) as u32);
__init[69] = (((35863 as i32)) as u32);
__init[70] = (((35872 as i32)) as u32);
__init[71] = (((35877 as i32)) as u32);
__init[72] = (!((0 as u32)));
__init[73] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gras_slice_pipe_br_cluster_vpc_vs_registers: [u32; 18] = unsafe { { let mut __init: [u32; 18] = core::mem::zeroed();
__init[0] = (((33280 as i32)) as u32);
__init[1] = (((33299 as i32)) as u32);
__init[2] = (((33312 as i32)) as u32);
__init[3] = (((33317 as i32)) as u32);
__init[4] = (((33328 as i32)) as u32);
__init[5] = (((33339 as i32)) as u32);
__init[6] = (((33344 as i32)) as u32);
__init[7] = (((33375 as i32)) as u32);
__init[8] = (((33392 as i32)) as u32);
__init[9] = (((33423 as i32)) as u32);
__init[10] = (((33439 as i32)) as u32);
__init[11] = (((33463 as i32)) as u32);
__init[12] = (((33488 as i32)) as u32);
__init[13] = (((33583 as i32)) as u32);
__init[14] = (((34048 as i32)) as u32);
__init[15] = (((34056 as i32)) as u32);
__init[16] = (!((0 as u32)));
__init[17] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gras_slice_pipe_br_cluster_gras_registers: [u32; 28] = unsafe { { let mut __init: [u32; 28] = core::mem::zeroed();
__init[0] = (((32896 as i32)) as u32);
__init[1] = (((32896 as i32)) as u32);
__init[2] = (((32902 as i32)) as u32);
__init[3] = (((32914 as i32)) as u32);
__init[4] = (((32960 as i32)) as u32);
__init[5] = (((32991 as i32)) as u32);
__init[6] = (((33025 as i32)) as u32);
__init[7] = (((33040 as i32)) as u32);
__init[8] = (((33072 as i32)) as u32);
__init[9] = (((33103 as i32)) as u32);
__init[10] = (((33280 as i32)) as u32);
__init[11] = (((33299 as i32)) as u32);
__init[12] = (((33312 as i32)) as u32);
__init[13] = (((33317 as i32)) as u32);
__init[14] = (((33328 as i32)) as u32);
__init[15] = (((33339 as i32)) as u32);
__init[16] = (((33344 as i32)) as u32);
__init[17] = (((33375 as i32)) as u32);
__init[18] = (((33392 as i32)) as u32);
__init[19] = (((33423 as i32)) as u32);
__init[20] = (((33439 as i32)) as u32);
__init[21] = (((33463 as i32)) as u32);
__init[22] = (((33488 as i32)) as u32);
__init[23] = (((33583 as i32)) as u32);
__init[24] = (((34048 as i32)) as u32);
__init[25] = (((34056 as i32)) as u32);
__init[26] = (!((0 as u32)));
__init[27] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gras_slice_pipe_bv_cluster_vpc_vs_registers: [u32; 18] = unsafe { { let mut __init: [u32; 18] = core::mem::zeroed();
__init[0] = (((33280 as i32)) as u32);
__init[1] = (((33299 as i32)) as u32);
__init[2] = (((33312 as i32)) as u32);
__init[3] = (((33317 as i32)) as u32);
__init[4] = (((33328 as i32)) as u32);
__init[5] = (((33339 as i32)) as u32);
__init[6] = (((33344 as i32)) as u32);
__init[7] = (((33375 as i32)) as u32);
__init[8] = (((33392 as i32)) as u32);
__init[9] = (((33423 as i32)) as u32);
__init[10] = (((33439 as i32)) as u32);
__init[11] = (((33463 as i32)) as u32);
__init[12] = (((33488 as i32)) as u32);
__init[13] = (((33583 as i32)) as u32);
__init[14] = (((34048 as i32)) as u32);
__init[15] = (((34056 as i32)) as u32);
__init[16] = (!((0 as u32)));
__init[17] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_gras_slice_pipe_bv_cluster_gras_registers: [u32; 28] = unsafe { { let mut __init: [u32; 28] = core::mem::zeroed();
__init[0] = (((32896 as i32)) as u32);
__init[1] = (((32896 as i32)) as u32);
__init[2] = (((32902 as i32)) as u32);
__init[3] = (((32914 as i32)) as u32);
__init[4] = (((32960 as i32)) as u32);
__init[5] = (((32991 as i32)) as u32);
__init[6] = (((33025 as i32)) as u32);
__init[7] = (((33040 as i32)) as u32);
__init[8] = (((33072 as i32)) as u32);
__init[9] = (((33103 as i32)) as u32);
__init[10] = (((33280 as i32)) as u32);
__init[11] = (((33299 as i32)) as u32);
__init[12] = (((33312 as i32)) as u32);
__init[13] = (((33317 as i32)) as u32);
__init[14] = (((33328 as i32)) as u32);
__init[15] = (((33339 as i32)) as u32);
__init[16] = (((33344 as i32)) as u32);
__init[17] = (((33375 as i32)) as u32);
__init[18] = (((33392 as i32)) as u32);
__init[19] = (((33423 as i32)) as u32);
__init[20] = (((33439 as i32)) as u32);
__init[21] = (((33463 as i32)) as u32);
__init[22] = (((33488 as i32)) as u32);
__init[23] = (((33583 as i32)) as u32);
__init[24] = (((34048 as i32)) as u32);
__init[25] = (((34056 as i32)) as u32);
__init[26] = (!((0 as u32)));
__init[27] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_pc_pipe_br_cluster_fe_us_registers: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((38917 as i32)) as u32);
__init[1] = (((38919 as i32)) as u32);
__init[2] = (((38923 as i32)) as u32);
__init[3] = (((38923 as i32)) as u32);
__init[4] = (((38930 as i32)) as u32);
__init[5] = (((38935 as i32)) as u32);
__init[6] = (((38938 as i32)) as u32);
__init[7] = (((38939 as i32)) as u32);
__init[8] = (((39680 as i32)) as u32);
__init[9] = (((39693 as i32)) as u32);
__init[10] = (((39696 as i32)) as u32);
__init[11] = (((39704 as i32)) as u32);
__init[12] = (!((0 as u32)));
__init[13] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_pc_slice_pipe_br_cluster_fe_s_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((39680 as i32)) as u32);
__init[1] = (((39693 as i32)) as u32);
__init[2] = (((39696 as i32)) as u32);
__init[3] = (((39704 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_pc_pipe_bv_cluster_fe_us_registers: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((38917 as i32)) as u32);
__init[1] = (((38919 as i32)) as u32);
__init[2] = (((38923 as i32)) as u32);
__init[3] = (((38923 as i32)) as u32);
__init[4] = (((38930 as i32)) as u32);
__init[5] = (((38935 as i32)) as u32);
__init[6] = (((38938 as i32)) as u32);
__init[7] = (((38939 as i32)) as u32);
__init[8] = (((39680 as i32)) as u32);
__init[9] = (((39693 as i32)) as u32);
__init[10] = (((39696 as i32)) as u32);
__init[11] = (((39704 as i32)) as u32);
__init[12] = (!((0 as u32)));
__init[13] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_pc_slice_pipe_bv_cluster_fe_s_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((39680 as i32)) as u32);
__init[1] = (((39693 as i32)) as u32);
__init[2] = (((39696 as i32)) as u32);
__init[3] = (((39704 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vfd_slice_pipe_br_cluster_fe_s_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((40960 as i32)) as u32);
__init[1] = (((40969 as i32)) as u32);
__init[2] = (((40974 as i32)) as u32);
__init[3] = (((41199 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vfd_slice_pipe_bv_cluster_fe_s_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((40960 as i32)) as u32);
__init[1] = (((40969 as i32)) as u32);
__init[2] = (((40974 as i32)) as u32);
__init[3] = (((41199 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vpc_slice_pipe_br_cluster_fe_s_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((37632 as i32)) as u32);
__init[1] = (((37658 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vpc_slice_pipe_br_cluster_vpc_vs_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((37056 as i32)) as u32);
__init[1] = (((37057 as i32)) as u32);
__init[2] = (((37632 as i32)) as u32);
__init[3] = (((37658 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vpc_pipe_br_cluster_vpc_us_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((37248 as i32)) as u32);
__init[1] = (((37248 as i32)) as u32);
__init[2] = (((37250 as i32)) as u32);
__init[3] = (((37279 as i32)) as u32);
__init[4] = (((37632 as i32)) as u32);
__init[5] = (((37658 as i32)) as u32);
__init[6] = (!((0 as u32)));
__init[7] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vpc_slice_pipe_br_cluster_vpc_ps_registers: [u32; 10] = unsafe { { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (((37440 as i32)) as u32);
__init[1] = (((37455 as i32)) as u32);
__init[2] = (((37458 as i32)) as u32);
__init[3] = (((37461 as i32)) as u32);
__init[4] = (((37496 as i32)) as u32);
__init[5] = (((37500 as i32)) as u32);
__init[6] = (((37632 as i32)) as u32);
__init[7] = (((37658 as i32)) as u32);
__init[8] = (!((0 as u32)));
__init[9] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vpc_slice_pipe_bv_cluster_fe_s_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((37632 as i32)) as u32);
__init[1] = (((37658 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_vs_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((37056 as i32)) as u32);
__init[1] = (((37057 as i32)) as u32);
__init[2] = (((37632 as i32)) as u32);
__init[3] = (((37658 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vpc_pipe_bv_cluster_vpc_us_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((37248 as i32)) as u32);
__init[1] = (((37248 as i32)) as u32);
__init[2] = (((37250 as i32)) as u32);
__init[3] = (((37279 as i32)) as u32);
__init[4] = (((37632 as i32)) as u32);
__init[5] = (((37658 as i32)) as u32);
__init[6] = (!((0 as u32)));
__init[7] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_ps_registers: [u32; 10] = unsafe { { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (((37440 as i32)) as u32);
__init[1] = (((37455 as i32)) as u32);
__init[2] = (((37458 as i32)) as u32);
__init[3] = (((37461 as i32)) as u32);
__init[4] = (((37496 as i32)) as u32);
__init[5] = (((37500 as i32)) as u32);
__init[6] = (((37632 as i32)) as u32);
__init[7] = (((37658 as i32)) as u32);
__init[8] = (!((0 as u32)));
__init[9] = (!((0 as u32)));
__init } };
    pub static mut gen8_0_0_sptp_clusters: [gen8_sptp_cluster_registers; 66] = unsafe { { let mut __init: [gen8_sptp_cluster_registers; 66] = core::mem::zeroed();
__init[0].cluster_id = (0 as u32);
__init[0].slice_region = (0 as u32);
__init[0].num_sps = (((2 as i32)) as u32);
__init[0].num_usptps = (((1 as i32)) as u32);
__init[0].statetype = (((32 as i32)) as u32);
__init[0].pipe_id = (((1 as i32)) as u32);
__init[0].context_id = (0 as u32);
__init[0].location_id = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_non_context_sp_pipe_br_hlsq_state_registers))) as *const u32);
__init[0].regbase = (((44544 as i32)) as u32);
__init[1].cluster_id = (0 as u32);
__init[1].slice_region = (0 as u32);
__init[1].num_sps = (((2 as i32)) as u32);
__init[1].num_usptps = (((1 as i32)) as u32);
__init[1].statetype = (((32 as i32)) as u32);
__init[1].pipe_id = (((1 as i32)) as u32);
__init[1].context_id = (0 as u32);
__init[1].location_id = (((2 as i32)) as u32);
__init[1].regs = (((&raw const (gen8_0_0_non_context_sp_pipe_br_sp_top_registers))) as *const u32);
__init[1].regbase = (((44544 as i32)) as u32);
__init[2].cluster_id = (0 as u32);
__init[2].slice_region = (0 as u32);
__init[2].num_sps = (((2 as i32)) as u32);
__init[2].num_usptps = (((1 as i32)) as u32);
__init[2].statetype = (((32 as i32)) as u32);
__init[2].pipe_id = (((1 as i32)) as u32);
__init[2].context_id = (0 as u32);
__init[2].location_id = (((3 as i32)) as u32);
__init[2].regs = (((&raw const (gen8_0_0_non_context_sp_pipe_br_usptp_registers))) as *const u32);
__init[2].regbase = (((44544 as i32)) as u32);
__init[3].cluster_id = (0 as u32);
__init[3].slice_region = (0 as u32);
__init[3].num_sps = (((2 as i32)) as u32);
__init[3].num_usptps = (((1 as i32)) as u32);
__init[3].statetype = (0 as u32);
__init[3].pipe_id = (((1 as i32)) as u32);
__init[3].context_id = (0 as u32);
__init[3].location_id = (((3 as i32)) as u32);
__init[3].regs = (((&raw const (gen8_0_0_non_context_tpl1_pipe_br_usptp_registers))) as *const u32);
__init[3].regbase = (((46592 as i32)) as u32);
__init[4].cluster_id = (((3 as i32)) as u32);
__init[4].slice_region = (((1 as i32)) as u32);
__init[4].num_sps = (((2 as i32)) as u32);
__init[4].num_usptps = (((1 as i32)) as u32);
__init[4].statetype = (((33 as i32)) as u32);
__init[4].pipe_id = (((1 as i32)) as u32);
__init[4].context_id = (0 as u32);
__init[4].location_id = (0 as u32);
__init[4].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_registers))) as *const u32);
__init[4].regbase = (((43008 as i32)) as u32);
__init[5].cluster_id = (((3 as i32)) as u32);
__init[5].slice_region = (((1 as i32)) as u32);
__init[5].num_sps = (((2 as i32)) as u32);
__init[5].num_usptps = (((1 as i32)) as u32);
__init[5].statetype = (((33 as i32)) as u32);
__init[5].pipe_id = (((1 as i32)) as u32);
__init[5].context_id = (0 as u32);
__init[5].location_id = (0 as u32);
__init[5].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_cctx_registers))) as *const u32);
__init[5].regbase = (((43008 as i32)) as u32);
__init[6].cluster_id = (((3 as i32)) as u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].num_sps = (((2 as i32)) as u32);
__init[6].num_usptps = (((1 as i32)) as u32);
__init[6].statetype = (((33 as i32)) as u32);
__init[6].pipe_id = (((1 as i32)) as u32);
__init[6].context_id = (0 as u32);
__init[6].location_id = (0 as u32);
__init[6].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_shared_const_registers))) as *const u32);
__init[6].regbase = (((43008 as i32)) as u32);
__init[7].cluster_id = (((3 as i32)) as u32);
__init[7].slice_region = (((1 as i32)) as u32);
__init[7].num_sps = (((2 as i32)) as u32);
__init[7].num_usptps = (((1 as i32)) as u32);
__init[7].statetype = (((33 as i32)) as u32);
__init[7].pipe_id = (((1 as i32)) as u32);
__init[7].context_id = (0 as u32);
__init[7].location_id = (((2 as i32)) as u32);
__init[7].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_registers))) as *const u32);
__init[7].regbase = (((43008 as i32)) as u32);
__init[8].cluster_id = (((3 as i32)) as u32);
__init[8].slice_region = (((1 as i32)) as u32);
__init[8].num_sps = (((2 as i32)) as u32);
__init[8].num_usptps = (((1 as i32)) as u32);
__init[8].statetype = (((33 as i32)) as u32);
__init[8].pipe_id = (((1 as i32)) as u32);
__init[8].context_id = (0 as u32);
__init[8].location_id = (((2 as i32)) as u32);
__init[8].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_cctx_registers))) as *const u32);
__init[8].regbase = (((43008 as i32)) as u32);
__init[9].cluster_id = (((3 as i32)) as u32);
__init[9].slice_region = (((1 as i32)) as u32);
__init[9].num_sps = (((2 as i32)) as u32);
__init[9].num_usptps = (((1 as i32)) as u32);
__init[9].statetype = (((33 as i32)) as u32);
__init[9].pipe_id = (((1 as i32)) as u32);
__init[9].context_id = (0 as u32);
__init[9].location_id = (((3 as i32)) as u32);
__init[9].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_registers))) as *const u32);
__init[9].regbase = (((43008 as i32)) as u32);
__init[10].cluster_id = (((3 as i32)) as u32);
__init[10].slice_region = (((1 as i32)) as u32);
__init[10].num_sps = (((2 as i32)) as u32);
__init[10].num_usptps = (((1 as i32)) as u32);
__init[10].statetype = (((33 as i32)) as u32);
__init[10].pipe_id = (((1 as i32)) as u32);
__init[10].context_id = (0 as u32);
__init[10].location_id = (((3 as i32)) as u32);
__init[10].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_shared_const_registers))) as *const u32);
__init[10].regbase = (((43008 as i32)) as u32);
__init[11].cluster_id = (((3 as i32)) as u32);
__init[11].slice_region = (((1 as i32)) as u32);
__init[11].num_sps = (((2 as i32)) as u32);
__init[11].num_usptps = (((1 as i32)) as u32);
__init[11].statetype = (((33 as i32)) as u32);
__init[11].pipe_id = (((2 as i32)) as u32);
__init[11].context_id = (0 as u32);
__init[11].location_id = (0 as u32);
__init[11].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_registers))) as *const u32);
__init[11].regbase = (((43008 as i32)) as u32);
__init[12].cluster_id = (((3 as i32)) as u32);
__init[12].slice_region = (((1 as i32)) as u32);
__init[12].num_sps = (((2 as i32)) as u32);
__init[12].num_usptps = (((1 as i32)) as u32);
__init[12].statetype = (((33 as i32)) as u32);
__init[12].pipe_id = (((2 as i32)) as u32);
__init[12].context_id = (0 as u32);
__init[12].location_id = (0 as u32);
__init[12].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_cctx_registers))) as *const u32);
__init[12].regbase = (((43008 as i32)) as u32);
__init[13].cluster_id = (((3 as i32)) as u32);
__init[13].slice_region = (((1 as i32)) as u32);
__init[13].num_sps = (((2 as i32)) as u32);
__init[13].num_usptps = (((1 as i32)) as u32);
__init[13].statetype = (((33 as i32)) as u32);
__init[13].pipe_id = (((2 as i32)) as u32);
__init[13].context_id = (0 as u32);
__init[13].location_id = (0 as u32);
__init[13].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_shared_const_registers))) as *const u32);
__init[13].regbase = (((43008 as i32)) as u32);
__init[14].cluster_id = (((3 as i32)) as u32);
__init[14].slice_region = (((1 as i32)) as u32);
__init[14].num_sps = (((2 as i32)) as u32);
__init[14].num_usptps = (((1 as i32)) as u32);
__init[14].statetype = (((33 as i32)) as u32);
__init[14].pipe_id = (((2 as i32)) as u32);
__init[14].context_id = (0 as u32);
__init[14].location_id = (((2 as i32)) as u32);
__init[14].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_registers))) as *const u32);
__init[14].regbase = (((43008 as i32)) as u32);
__init[15].cluster_id = (((3 as i32)) as u32);
__init[15].slice_region = (((1 as i32)) as u32);
__init[15].num_sps = (((2 as i32)) as u32);
__init[15].num_usptps = (((1 as i32)) as u32);
__init[15].statetype = (((33 as i32)) as u32);
__init[15].pipe_id = (((2 as i32)) as u32);
__init[15].context_id = (0 as u32);
__init[15].location_id = (((2 as i32)) as u32);
__init[15].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_cctx_registers))) as *const u32);
__init[15].regbase = (((43008 as i32)) as u32);
__init[16].cluster_id = (((3 as i32)) as u32);
__init[16].slice_region = (((1 as i32)) as u32);
__init[16].num_sps = (((2 as i32)) as u32);
__init[16].num_usptps = (((1 as i32)) as u32);
__init[16].statetype = (((33 as i32)) as u32);
__init[16].pipe_id = (((2 as i32)) as u32);
__init[16].context_id = (0 as u32);
__init[16].location_id = (((3 as i32)) as u32);
__init[16].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_registers))) as *const u32);
__init[16].regbase = (((43008 as i32)) as u32);
__init[17].cluster_id = (((3 as i32)) as u32);
__init[17].slice_region = (((1 as i32)) as u32);
__init[17].num_sps = (((2 as i32)) as u32);
__init[17].num_usptps = (((1 as i32)) as u32);
__init[17].statetype = (((33 as i32)) as u32);
__init[17].pipe_id = (((2 as i32)) as u32);
__init[17].context_id = (0 as u32);
__init[17].location_id = (((3 as i32)) as u32);
__init[17].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_shared_const_registers))) as *const u32);
__init[17].regbase = (((43008 as i32)) as u32);
__init[18].cluster_id = (((3 as i32)) as u32);
__init[18].slice_region = (((1 as i32)) as u32);
__init[18].num_sps = (((2 as i32)) as u32);
__init[18].num_usptps = (((1 as i32)) as u32);
__init[18].statetype = (((35 as i32)) as u32);
__init[18].pipe_id = (((1 as i32)) as u32);
__init[18].context_id = (((1 as i32)) as u32);
__init[18].location_id = (0 as u32);
__init[18].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_registers))) as *const u32);
__init[18].regbase = (((43008 as i32)) as u32);
__init[19].cluster_id = (((3 as i32)) as u32);
__init[19].slice_region = (((1 as i32)) as u32);
__init[19].num_sps = (((2 as i32)) as u32);
__init[19].num_usptps = (((1 as i32)) as u32);
__init[19].statetype = (((35 as i32)) as u32);
__init[19].pipe_id = (((1 as i32)) as u32);
__init[19].context_id = (((1 as i32)) as u32);
__init[19].location_id = (0 as u32);
__init[19].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_cctx_registers))) as *const u32);
__init[19].regbase = (((43008 as i32)) as u32);
__init[20].cluster_id = (((3 as i32)) as u32);
__init[20].slice_region = (((1 as i32)) as u32);
__init[20].num_sps = (((2 as i32)) as u32);
__init[20].num_usptps = (((1 as i32)) as u32);
__init[20].statetype = (((35 as i32)) as u32);
__init[20].pipe_id = (((1 as i32)) as u32);
__init[20].context_id = (((1 as i32)) as u32);
__init[20].location_id = (0 as u32);
__init[20].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_shared_const_registers))) as *const u32);
__init[20].regbase = (((43008 as i32)) as u32);
__init[21].cluster_id = (((3 as i32)) as u32);
__init[21].slice_region = (((1 as i32)) as u32);
__init[21].num_sps = (((2 as i32)) as u32);
__init[21].num_usptps = (((1 as i32)) as u32);
__init[21].statetype = (((35 as i32)) as u32);
__init[21].pipe_id = (((1 as i32)) as u32);
__init[21].context_id = (((1 as i32)) as u32);
__init[21].location_id = (((2 as i32)) as u32);
__init[21].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_registers))) as *const u32);
__init[21].regbase = (((43008 as i32)) as u32);
__init[22].cluster_id = (((3 as i32)) as u32);
__init[22].slice_region = (((1 as i32)) as u32);
__init[22].num_sps = (((2 as i32)) as u32);
__init[22].num_usptps = (((1 as i32)) as u32);
__init[22].statetype = (((35 as i32)) as u32);
__init[22].pipe_id = (((1 as i32)) as u32);
__init[22].context_id = (((1 as i32)) as u32);
__init[22].location_id = (((2 as i32)) as u32);
__init[22].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_cctx_registers))) as *const u32);
__init[22].regbase = (((43008 as i32)) as u32);
__init[23].cluster_id = (((3 as i32)) as u32);
__init[23].slice_region = (((1 as i32)) as u32);
__init[23].num_sps = (((2 as i32)) as u32);
__init[23].num_usptps = (((1 as i32)) as u32);
__init[23].statetype = (((35 as i32)) as u32);
__init[23].pipe_id = (((1 as i32)) as u32);
__init[23].context_id = (((1 as i32)) as u32);
__init[23].location_id = (((3 as i32)) as u32);
__init[23].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_registers))) as *const u32);
__init[23].regbase = (((43008 as i32)) as u32);
__init[24].cluster_id = (((3 as i32)) as u32);
__init[24].slice_region = (((1 as i32)) as u32);
__init[24].num_sps = (((2 as i32)) as u32);
__init[24].num_usptps = (((1 as i32)) as u32);
__init[24].statetype = (((35 as i32)) as u32);
__init[24].pipe_id = (((2 as i32)) as u32);
__init[24].context_id = (((1 as i32)) as u32);
__init[24].location_id = (0 as u32);
__init[24].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_registers))) as *const u32);
__init[24].regbase = (((43008 as i32)) as u32);
__init[25].cluster_id = (((3 as i32)) as u32);
__init[25].slice_region = (((1 as i32)) as u32);
__init[25].num_sps = (((2 as i32)) as u32);
__init[25].num_usptps = (((1 as i32)) as u32);
__init[25].statetype = (((35 as i32)) as u32);
__init[25].pipe_id = (((2 as i32)) as u32);
__init[25].context_id = (((1 as i32)) as u32);
__init[25].location_id = (0 as u32);
__init[25].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_cctx_registers))) as *const u32);
__init[25].regbase = (((43008 as i32)) as u32);
__init[26].cluster_id = (((3 as i32)) as u32);
__init[26].slice_region = (((1 as i32)) as u32);
__init[26].num_sps = (((2 as i32)) as u32);
__init[26].num_usptps = (((1 as i32)) as u32);
__init[26].statetype = (((35 as i32)) as u32);
__init[26].pipe_id = (((2 as i32)) as u32);
__init[26].context_id = (((1 as i32)) as u32);
__init[26].location_id = (0 as u32);
__init[26].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_shared_const_registers))) as *const u32);
__init[26].regbase = (((43008 as i32)) as u32);
__init[27].cluster_id = (((3 as i32)) as u32);
__init[27].slice_region = (((1 as i32)) as u32);
__init[27].num_sps = (((2 as i32)) as u32);
__init[27].num_usptps = (((1 as i32)) as u32);
__init[27].statetype = (((35 as i32)) as u32);
__init[27].pipe_id = (((2 as i32)) as u32);
__init[27].context_id = (((1 as i32)) as u32);
__init[27].location_id = (((2 as i32)) as u32);
__init[27].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_registers))) as *const u32);
__init[27].regbase = (((43008 as i32)) as u32);
__init[28].cluster_id = (((3 as i32)) as u32);
__init[28].slice_region = (((1 as i32)) as u32);
__init[28].num_sps = (((2 as i32)) as u32);
__init[28].num_usptps = (((1 as i32)) as u32);
__init[28].statetype = (((35 as i32)) as u32);
__init[28].pipe_id = (((2 as i32)) as u32);
__init[28].context_id = (((1 as i32)) as u32);
__init[28].location_id = (((2 as i32)) as u32);
__init[28].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_cctx_registers))) as *const u32);
__init[28].regbase = (((43008 as i32)) as u32);
__init[29].cluster_id = (((3 as i32)) as u32);
__init[29].slice_region = (((1 as i32)) as u32);
__init[29].num_sps = (((2 as i32)) as u32);
__init[29].num_usptps = (((1 as i32)) as u32);
__init[29].statetype = (((35 as i32)) as u32);
__init[29].pipe_id = (((2 as i32)) as u32);
__init[29].context_id = (((1 as i32)) as u32);
__init[29].location_id = (((3 as i32)) as u32);
__init[29].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_registers))) as *const u32);
__init[29].regbase = (((43008 as i32)) as u32);
__init[30].cluster_id = (((7 as i32)) as u32);
__init[30].slice_region = (((1 as i32)) as u32);
__init[30].num_sps = (((2 as i32)) as u32);
__init[30].num_usptps = (((1 as i32)) as u32);
__init[30].statetype = (((34 as i32)) as u32);
__init[30].pipe_id = (((1 as i32)) as u32);
__init[30].context_id = (0 as u32);
__init[30].location_id = (0 as u32);
__init[30].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_registers))) as *const u32);
__init[30].regbase = (((43008 as i32)) as u32);
__init[31].cluster_id = (((7 as i32)) as u32);
__init[31].slice_region = (((1 as i32)) as u32);
__init[31].num_sps = (((2 as i32)) as u32);
__init[31].num_usptps = (((1 as i32)) as u32);
__init[31].statetype = (((34 as i32)) as u32);
__init[31].pipe_id = (((1 as i32)) as u32);
__init[31].context_id = (0 as u32);
__init[31].location_id = (0 as u32);
__init[31].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_cctx_registers))) as *const u32);
__init[31].regbase = (((43008 as i32)) as u32);
__init[32].cluster_id = (((7 as i32)) as u32);
__init[32].slice_region = (((1 as i32)) as u32);
__init[32].num_sps = (((2 as i32)) as u32);
__init[32].num_usptps = (((1 as i32)) as u32);
__init[32].statetype = (((34 as i32)) as u32);
__init[32].pipe_id = (((1 as i32)) as u32);
__init[32].context_id = (0 as u32);
__init[32].location_id = (0 as u32);
__init[32].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_shared_const_registers))) as *const u32);
__init[32].regbase = (((43008 as i32)) as u32);
__init[33].cluster_id = (((7 as i32)) as u32);
__init[33].slice_region = (((1 as i32)) as u32);
__init[33].num_sps = (((2 as i32)) as u32);
__init[33].num_usptps = (((1 as i32)) as u32);
__init[33].statetype = (((34 as i32)) as u32);
__init[33].pipe_id = (((1 as i32)) as u32);
__init[33].context_id = (0 as u32);
__init[33].location_id = (((1 as i32)) as u32);
__init[33].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[33].regbase = (((43008 as i32)) as u32);
__init[34].cluster_id = (((7 as i32)) as u32);
__init[34].slice_region = (((1 as i32)) as u32);
__init[34].num_sps = (((2 as i32)) as u32);
__init[34].num_usptps = (((1 as i32)) as u32);
__init[34].statetype = (((34 as i32)) as u32);
__init[34].pipe_id = (((1 as i32)) as u32);
__init[34].context_id = (0 as u32);
__init[34].location_id = (((2 as i32)) as u32);
__init[34].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_registers))) as *const u32);
__init[34].regbase = (((43008 as i32)) as u32);
__init[35].cluster_id = (((7 as i32)) as u32);
__init[35].slice_region = (((1 as i32)) as u32);
__init[35].num_sps = (((2 as i32)) as u32);
__init[35].num_usptps = (((1 as i32)) as u32);
__init[35].statetype = (((34 as i32)) as u32);
__init[35].pipe_id = (((1 as i32)) as u32);
__init[35].context_id = (0 as u32);
__init[35].location_id = (((2 as i32)) as u32);
__init[35].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[35].regbase = (((43008 as i32)) as u32);
__init[36].cluster_id = (((7 as i32)) as u32);
__init[36].slice_region = (((1 as i32)) as u32);
__init[36].num_sps = (((2 as i32)) as u32);
__init[36].num_usptps = (((1 as i32)) as u32);
__init[36].statetype = (((34 as i32)) as u32);
__init[36].pipe_id = (((1 as i32)) as u32);
__init[36].context_id = (0 as u32);
__init[36].location_id = (((3 as i32)) as u32);
__init[36].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[36].regbase = (((43008 as i32)) as u32);
__init[37].cluster_id = (((7 as i32)) as u32);
__init[37].slice_region = (((1 as i32)) as u32);
__init[37].num_sps = (((2 as i32)) as u32);
__init[37].num_usptps = (((1 as i32)) as u32);
__init[37].statetype = (((34 as i32)) as u32);
__init[37].pipe_id = (((1 as i32)) as u32);
__init[37].context_id = (0 as u32);
__init[37].location_id = (((3 as i32)) as u32);
__init[37].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_shared_const_registers))) as *const u32);
__init[37].regbase = (((43008 as i32)) as u32);
__init[38].cluster_id = (((7 as i32)) as u32);
__init[38].slice_region = (((1 as i32)) as u32);
__init[38].num_sps = (((2 as i32)) as u32);
__init[38].num_usptps = (((1 as i32)) as u32);
__init[38].statetype = (((34 as i32)) as u32);
__init[38].pipe_id = (((3 as i32)) as u32);
__init[38].context_id = (0 as u32);
__init[38].location_id = (0 as u32);
__init[38].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_registers))) as *const u32);
__init[38].regbase = (((43008 as i32)) as u32);
__init[39].cluster_id = (((7 as i32)) as u32);
__init[39].slice_region = (((1 as i32)) as u32);
__init[39].num_sps = (((2 as i32)) as u32);
__init[39].num_usptps = (((1 as i32)) as u32);
__init[39].statetype = (((34 as i32)) as u32);
__init[39].pipe_id = (((3 as i32)) as u32);
__init[39].context_id = (0 as u32);
__init[39].location_id = (0 as u32);
__init[39].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_cctx_registers))) as *const u32);
__init[39].regbase = (((43008 as i32)) as u32);
__init[40].cluster_id = (((7 as i32)) as u32);
__init[40].slice_region = (((1 as i32)) as u32);
__init[40].num_sps = (((2 as i32)) as u32);
__init[40].num_usptps = (((1 as i32)) as u32);
__init[40].statetype = (((34 as i32)) as u32);
__init[40].pipe_id = (((3 as i32)) as u32);
__init[40].context_id = (0 as u32);
__init[40].location_id = (0 as u32);
__init[40].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_shared_const_registers))) as *const u32);
__init[40].regbase = (((43008 as i32)) as u32);
__init[41].cluster_id = (((7 as i32)) as u32);
__init[41].slice_region = (((1 as i32)) as u32);
__init[41].num_sps = (((2 as i32)) as u32);
__init[41].num_usptps = (((1 as i32)) as u32);
__init[41].statetype = (((34 as i32)) as u32);
__init[41].pipe_id = (((3 as i32)) as u32);
__init[41].context_id = (0 as u32);
__init[41].location_id = (((1 as i32)) as u32);
__init[41].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[41].regbase = (((43008 as i32)) as u32);
__init[42].cluster_id = (((7 as i32)) as u32);
__init[42].slice_region = (((1 as i32)) as u32);
__init[42].num_sps = (((2 as i32)) as u32);
__init[42].num_usptps = (((1 as i32)) as u32);
__init[42].statetype = (((34 as i32)) as u32);
__init[42].pipe_id = (((3 as i32)) as u32);
__init[42].context_id = (0 as u32);
__init[42].location_id = (((2 as i32)) as u32);
__init[42].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_sp_top_registers))) as *const u32);
__init[42].regbase = (((43008 as i32)) as u32);
__init[43].cluster_id = (((7 as i32)) as u32);
__init[43].slice_region = (((1 as i32)) as u32);
__init[43].num_sps = (((2 as i32)) as u32);
__init[43].num_usptps = (((1 as i32)) as u32);
__init[43].statetype = (((34 as i32)) as u32);
__init[43].pipe_id = (((3 as i32)) as u32);
__init[43].context_id = (0 as u32);
__init[43].location_id = (((2 as i32)) as u32);
__init[43].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[43].regbase = (((43008 as i32)) as u32);
__init[44].cluster_id = (((7 as i32)) as u32);
__init[44].slice_region = (((1 as i32)) as u32);
__init[44].num_sps = (((2 as i32)) as u32);
__init[44].num_usptps = (((1 as i32)) as u32);
__init[44].statetype = (((34 as i32)) as u32);
__init[44].pipe_id = (((3 as i32)) as u32);
__init[44].context_id = (0 as u32);
__init[44].location_id = (((3 as i32)) as u32);
__init[44].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_usptp_registers))) as *const u32);
__init[44].regbase = (((43008 as i32)) as u32);
__init[45].cluster_id = (((7 as i32)) as u32);
__init[45].slice_region = (((1 as i32)) as u32);
__init[45].num_sps = (((2 as i32)) as u32);
__init[45].num_usptps = (((1 as i32)) as u32);
__init[45].statetype = (((34 as i32)) as u32);
__init[45].pipe_id = (((3 as i32)) as u32);
__init[45].context_id = (0 as u32);
__init[45].location_id = (((3 as i32)) as u32);
__init[45].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_usptp_shared_const_registers))) as *const u32);
__init[45].regbase = (((43008 as i32)) as u32);
__init[46].cluster_id = (((7 as i32)) as u32);
__init[46].slice_region = (((1 as i32)) as u32);
__init[46].num_sps = (((2 as i32)) as u32);
__init[46].num_usptps = (((1 as i32)) as u32);
__init[46].statetype = (((36 as i32)) as u32);
__init[46].pipe_id = (((1 as i32)) as u32);
__init[46].context_id = (((1 as i32)) as u32);
__init[46].location_id = (0 as u32);
__init[46].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_registers))) as *const u32);
__init[46].regbase = (((43008 as i32)) as u32);
__init[47].cluster_id = (((7 as i32)) as u32);
__init[47].slice_region = (((1 as i32)) as u32);
__init[47].num_sps = (((2 as i32)) as u32);
__init[47].num_usptps = (((1 as i32)) as u32);
__init[47].statetype = (((36 as i32)) as u32);
__init[47].pipe_id = (((1 as i32)) as u32);
__init[47].context_id = (((1 as i32)) as u32);
__init[47].location_id = (0 as u32);
__init[47].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_cctx_registers))) as *const u32);
__init[47].regbase = (((43008 as i32)) as u32);
__init[48].cluster_id = (((7 as i32)) as u32);
__init[48].slice_region = (((1 as i32)) as u32);
__init[48].num_sps = (((2 as i32)) as u32);
__init[48].num_usptps = (((1 as i32)) as u32);
__init[48].statetype = (((36 as i32)) as u32);
__init[48].pipe_id = (((1 as i32)) as u32);
__init[48].context_id = (((1 as i32)) as u32);
__init[48].location_id = (0 as u32);
__init[48].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_shared_const_registers))) as *const u32);
__init[48].regbase = (((43008 as i32)) as u32);
__init[49].cluster_id = (((7 as i32)) as u32);
__init[49].slice_region = (((1 as i32)) as u32);
__init[49].num_sps = (((2 as i32)) as u32);
__init[49].num_usptps = (((1 as i32)) as u32);
__init[49].statetype = (((36 as i32)) as u32);
__init[49].pipe_id = (((1 as i32)) as u32);
__init[49].context_id = (((1 as i32)) as u32);
__init[49].location_id = (((1 as i32)) as u32);
__init[49].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[49].regbase = (((43008 as i32)) as u32);
__init[50].cluster_id = (((7 as i32)) as u32);
__init[50].slice_region = (((1 as i32)) as u32);
__init[50].num_sps = (((2 as i32)) as u32);
__init[50].num_usptps = (((1 as i32)) as u32);
__init[50].statetype = (((36 as i32)) as u32);
__init[50].pipe_id = (((1 as i32)) as u32);
__init[50].context_id = (((1 as i32)) as u32);
__init[50].location_id = (((2 as i32)) as u32);
__init[50].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_registers))) as *const u32);
__init[50].regbase = (((43008 as i32)) as u32);
__init[51].cluster_id = (((7 as i32)) as u32);
__init[51].slice_region = (((1 as i32)) as u32);
__init[51].num_sps = (((2 as i32)) as u32);
__init[51].num_usptps = (((1 as i32)) as u32);
__init[51].statetype = (((36 as i32)) as u32);
__init[51].pipe_id = (((1 as i32)) as u32);
__init[51].context_id = (((1 as i32)) as u32);
__init[51].location_id = (((2 as i32)) as u32);
__init[51].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[51].regbase = (((43008 as i32)) as u32);
__init[52].cluster_id = (((7 as i32)) as u32);
__init[52].slice_region = (((1 as i32)) as u32);
__init[52].num_sps = (((2 as i32)) as u32);
__init[52].num_usptps = (((1 as i32)) as u32);
__init[52].statetype = (((36 as i32)) as u32);
__init[52].pipe_id = (((1 as i32)) as u32);
__init[52].context_id = (((1 as i32)) as u32);
__init[52].location_id = (((3 as i32)) as u32);
__init[52].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[52].regbase = (((43008 as i32)) as u32);
__init[53].cluster_id = (((7 as i32)) as u32);
__init[53].slice_region = (((1 as i32)) as u32);
__init[53].num_sps = (((2 as i32)) as u32);
__init[53].num_usptps = (((1 as i32)) as u32);
__init[53].statetype = (((37 as i32)) as u32);
__init[53].pipe_id = (((1 as i32)) as u32);
__init[53].context_id = (((2 as i32)) as u32);
__init[53].location_id = (((1 as i32)) as u32);
__init[53].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[53].regbase = (((43008 as i32)) as u32);
__init[54].cluster_id = (((7 as i32)) as u32);
__init[54].slice_region = (((1 as i32)) as u32);
__init[54].num_sps = (((2 as i32)) as u32);
__init[54].num_usptps = (((1 as i32)) as u32);
__init[54].statetype = (((37 as i32)) as u32);
__init[54].pipe_id = (((1 as i32)) as u32);
__init[54].context_id = (((2 as i32)) as u32);
__init[54].location_id = (((2 as i32)) as u32);
__init[54].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[54].regbase = (((43008 as i32)) as u32);
__init[55].cluster_id = (((7 as i32)) as u32);
__init[55].slice_region = (((1 as i32)) as u32);
__init[55].num_sps = (((2 as i32)) as u32);
__init[55].num_usptps = (((1 as i32)) as u32);
__init[55].statetype = (((38 as i32)) as u32);
__init[55].pipe_id = (((1 as i32)) as u32);
__init[55].context_id = (((3 as i32)) as u32);
__init[55].location_id = (((1 as i32)) as u32);
__init[55].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[55].regbase = (((43008 as i32)) as u32);
__init[56].cluster_id = (((7 as i32)) as u32);
__init[56].slice_region = (((1 as i32)) as u32);
__init[56].num_sps = (((2 as i32)) as u32);
__init[56].num_usptps = (((1 as i32)) as u32);
__init[56].statetype = (((38 as i32)) as u32);
__init[56].pipe_id = (((1 as i32)) as u32);
__init[56].context_id = (((3 as i32)) as u32);
__init[56].location_id = (((2 as i32)) as u32);
__init[56].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[56].regbase = (((43008 as i32)) as u32);
__init[57].cluster_id = (((3 as i32)) as u32);
__init[57].slice_region = (((1 as i32)) as u32);
__init[57].num_sps = (((2 as i32)) as u32);
__init[57].num_usptps = (((1 as i32)) as u32);
__init[57].statetype = (((1 as i32)) as u32);
__init[57].pipe_id = (((1 as i32)) as u32);
__init[57].context_id = (0 as u32);
__init[57].location_id = (((3 as i32)) as u32);
__init[57].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_vs_usptp_registers))) as *const u32);
__init[57].regbase = (((45056 as i32)) as u32);
__init[58].cluster_id = (((3 as i32)) as u32);
__init[58].slice_region = (((1 as i32)) as u32);
__init[58].num_sps = (((2 as i32)) as u32);
__init[58].num_usptps = (((1 as i32)) as u32);
__init[58].statetype = (((1 as i32)) as u32);
__init[58].pipe_id = (((2 as i32)) as u32);
__init[58].context_id = (0 as u32);
__init[58].location_id = (((3 as i32)) as u32);
__init[58].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_bv_cluster_sp_vs_usptp_registers))) as *const u32);
__init[58].regbase = (((45056 as i32)) as u32);
__init[59].cluster_id = (((3 as i32)) as u32);
__init[59].slice_region = (((1 as i32)) as u32);
__init[59].num_sps = (((2 as i32)) as u32);
__init[59].num_usptps = (((1 as i32)) as u32);
__init[59].statetype = (((3 as i32)) as u32);
__init[59].pipe_id = (((1 as i32)) as u32);
__init[59].context_id = (((1 as i32)) as u32);
__init[59].location_id = (((3 as i32)) as u32);
__init[59].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_vs_usptp_registers))) as *const u32);
__init[59].regbase = (((45056 as i32)) as u32);
__init[60].cluster_id = (((3 as i32)) as u32);
__init[60].slice_region = (((1 as i32)) as u32);
__init[60].num_sps = (((2 as i32)) as u32);
__init[60].num_usptps = (((1 as i32)) as u32);
__init[60].statetype = (((3 as i32)) as u32);
__init[60].pipe_id = (((2 as i32)) as u32);
__init[60].context_id = (((1 as i32)) as u32);
__init[60].location_id = (((3 as i32)) as u32);
__init[60].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_bv_cluster_sp_vs_usptp_registers))) as *const u32);
__init[60].regbase = (((45056 as i32)) as u32);
__init[61].cluster_id = (((7 as i32)) as u32);
__init[61].slice_region = (((1 as i32)) as u32);
__init[61].num_sps = (((2 as i32)) as u32);
__init[61].num_usptps = (((1 as i32)) as u32);
__init[61].statetype = (((2 as i32)) as u32);
__init[61].pipe_id = (((1 as i32)) as u32);
__init[61].context_id = (0 as u32);
__init[61].location_id = (((3 as i32)) as u32);
__init[61].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[61].regbase = (((45056 as i32)) as u32);
__init[62].cluster_id = (((7 as i32)) as u32);
__init[62].slice_region = (((1 as i32)) as u32);
__init[62].num_sps = (((2 as i32)) as u32);
__init[62].num_usptps = (((1 as i32)) as u32);
__init[62].statetype = (((2 as i32)) as u32);
__init[62].pipe_id = (((3 as i32)) as u32);
__init[62].context_id = (0 as u32);
__init[62].location_id = (((3 as i32)) as u32);
__init[62].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_lpac_cluster_sp_ps_usptp_registers))) as *const u32);
__init[62].regbase = (((45056 as i32)) as u32);
__init[63].cluster_id = (((7 as i32)) as u32);
__init[63].slice_region = (((1 as i32)) as u32);
__init[63].num_sps = (((2 as i32)) as u32);
__init[63].num_usptps = (((1 as i32)) as u32);
__init[63].statetype = (((4 as i32)) as u32);
__init[63].pipe_id = (((1 as i32)) as u32);
__init[63].context_id = (((1 as i32)) as u32);
__init[63].location_id = (((3 as i32)) as u32);
__init[63].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[63].regbase = (((45056 as i32)) as u32);
__init[64].cluster_id = (((7 as i32)) as u32);
__init[64].slice_region = (((1 as i32)) as u32);
__init[64].num_sps = (((2 as i32)) as u32);
__init[64].num_usptps = (((1 as i32)) as u32);
__init[64].statetype = (((5 as i32)) as u32);
__init[64].pipe_id = (((1 as i32)) as u32);
__init[64].context_id = (((2 as i32)) as u32);
__init[64].location_id = (((3 as i32)) as u32);
__init[64].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[64].regbase = (((45056 as i32)) as u32);
__init[65].cluster_id = (((7 as i32)) as u32);
__init[65].slice_region = (((1 as i32)) as u32);
__init[65].num_sps = (((2 as i32)) as u32);
__init[65].num_usptps = (((1 as i32)) as u32);
__init[65].statetype = (((6 as i32)) as u32);
__init[65].pipe_id = (((1 as i32)) as u32);
__init[65].context_id = (((3 as i32)) as u32);
__init[65].location_id = (((3 as i32)) as u32);
__init[65].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[65].regbase = (((45056 as i32)) as u32);
__init } };
    pub static gen8_0_0_non_context_sp_pipe_br_hlsq_state_registers: [u32; 18] = unsafe { { let mut __init: [u32; 18] = core::mem::zeroed();
__init[0] = (((44549 as i32)) as u32);
__init[1] = (((44549 as i32)) as u32);
__init[2] = (((44560 as i32)) as u32);
__init[3] = (((44563 as i32)) as u32);
__init[4] = (((44565 as i32)) as u32);
__init[5] = (((44566 as i32)) as u32);
__init[6] = (((44626 as i32)) as u32);
__init[7] = (((44626 as i32)) as u32);
__init[8] = (((44640 as i32)) as u32);
__init[9] = (((44647 as i32)) as u32);
__init[10] = (((44649 as i32)) as u32);
__init[11] = (((44654 as i32)) as u32);
__init[12] = (((44656 as i32)) as u32);
__init[13] = (((44661 as i32)) as u32);
__init[14] = (((44736 as i32)) as u32);
__init[15] = (((44741 as i32)) as u32);
__init[16] = (!((0 as u32)));
__init[17] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_non_context_sp_pipe_br_sp_top_registers: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((44544 as i32)) as u32);
__init[1] = (((44556 as i32)) as u32);
__init[2] = (((44559 as i32)) as u32);
__init[3] = (((44559 as i32)) as u32);
__init[4] = (((44597 as i32)) as u32);
__init[5] = (((44597 as i32)) as u32);
__init[6] = (((44602 as i32)) as u32);
__init[7] = (((44607 as i32)) as u32);
__init[8] = (((44624 as i32)) as u32);
__init[9] = (((44626 as i32)) as u32);
__init[10] = (((44672 as i32)) as u32);
__init[11] = (((44707 as i32)) as u32);
__init[12] = (!((0 as u32)));
__init[13] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_non_context_sp_pipe_br_usptp_registers: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((44544 as i32)) as u32);
__init[1] = (((44556 as i32)) as u32);
__init[2] = (((44559 as i32)) as u32);
__init[3] = (((44559 as i32)) as u32);
__init[4] = (((44567 as i32)) as u32);
__init[5] = (((44569 as i32)) as u32);
__init[6] = (((44592 as i32)) as u32);
__init[7] = (((44594 as i32)) as u32);
__init[8] = (((44597 as i32)) as u32);
__init[9] = (((44597 as i32)) as u32);
__init[10] = (((44602 as i32)) as u32);
__init[11] = (((44603 as i32)) as u32);
__init[12] = (((44606 as i32)) as u32);
__init[13] = (((44607 as i32)) as u32);
__init[14] = (((44624 as i32)) as u32);
__init[15] = (((44626 as i32)) as u32);
__init[16] = (((44672 as i32)) as u32);
__init[17] = (((44707 as i32)) as u32);
__init[18] = (!((0 as u32)));
__init[19] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_non_context_tpl1_pipe_br_usptp_registers: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((46592 as i32)) as u32);
__init[1] = (((46592 as i32)) as u32);
__init[2] = (((46594 as i32)) as u32);
__init[3] = (((46594 as i32)) as u32);
__init[4] = (((46596 as i32)) as u32);
__init[5] = (((46596 as i32)) as u32);
__init[6] = (((46598 as i32)) as u32);
__init[7] = (((46622 as i32)) as u32);
__init[8] = (((46624 as i32)) as u32);
__init[9] = (((46643 as i32)) as u32);
__init[10] = (!((0 as u32)));
__init[11] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_registers: [u32; 60] = unsafe { { let mut __init: [u32; 60] = core::mem::zeroed();
__init[0] = (((43008 as i32)) as u32);
__init[1] = (((43009 as i32)) as u32);
__init[2] = (((43035 as i32)) as u32);
__init[3] = (((43037 as i32)) as u32);
__init[4] = (((43042 as i32)) as u32);
__init[5] = (((43042 as i32)) as u32);
__init[6] = (((43044 as i32)) as u32);
__init[7] = (((43044 as i32)) as u32);
__init[8] = (((43047 as i32)) as u32);
__init[9] = (((43050 as i32)) as u32);
__init[10] = (((43056 as i32)) as u32);
__init[11] = (((43056 as i32)) as u32);
__init[12] = (((43058 as i32)) as u32);
__init[13] = (((43061 as i32)) as u32);
__init[14] = (((43066 as i32)) as u32);
__init[15] = (((43066 as i32)) as u32);
__init[16] = (((43068 as i32)) as u32);
__init[17] = (((43068 as i32)) as u32);
__init[18] = (((43071 as i32)) as u32);
__init[19] = (((43073 as i32)) as u32);
__init[20] = (((43099 as i32)) as u32);
__init[21] = (((43101 as i32)) as u32);
__init[22] = (((43106 as i32)) as u32);
__init[23] = (((43106 as i32)) as u32);
__init[24] = (((43108 as i32)) as u32);
__init[25] = (((43108 as i32)) as u32);
__init[26] = (((43111 as i32)) as u32);
__init[27] = (((43111 as i32)) as u32);
__init[28] = (((43120 as i32)) as u32);
__init[29] = (((43120 as i32)) as u32);
__init[30] = (((43122 as i32)) as u32);
__init[31] = (((43122 as i32)) as u32);
__init[32] = (((43148 as i32)) as u32);
__init[33] = (((43150 as i32)) as u32);
__init[34] = (((43155 as i32)) as u32);
__init[35] = (((43155 as i32)) as u32);
__init[36] = (((43157 as i32)) as u32);
__init[37] = (((43157 as i32)) as u32);
__init[38] = (((43160 as i32)) as u32);
__init[39] = (((43160 as i32)) as u32);
__init[40] = (((43162 as i32)) as u32);
__init[41] = (((43165 as i32)) as u32);
__init[42] = (((43184 as i32)) as u32);
__init[43] = (((43195 as i32)) as u32);
__init[44] = (((43200 as i32)) as u32);
__init[45] = (((43203 as i32)) as u32);
__init[46] = (((43380 as i32)) as u32);
__init[47] = (((43383 as i32)) as u32);
__init[48] = (((43776 as i32)) as u32);
__init[49] = (((43779 as i32)) as u32);
__init[50] = (((43781 as i32)) as u32);
__init[51] = (((43781 as i32)) as u32);
__init[52] = (((43785 as i32)) as u32);
__init[53] = (((43785 as i32)) as u32);
__init[54] = (((43811 as i32)) as u32);
__init[55] = (((43811 as i32)) as u32);
__init[56] = (((43984 as i32)) as u32);
__init[57] = (((44031 as i32)) as u32);
__init[58] = (!((0 as u32)));
__init[59] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_cctx_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43168 as i32)) as u32);
__init[1] = (((43183 as i32)) as u32);
__init[2] = (((43786 as i32)) as u32);
__init[3] = (((43803 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_shared_const_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((43824 as i32)) as u32);
__init[1] = (((43983 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_registers: [u32; 48] = unsafe { { let mut __init: [u32; 48] = core::mem::zeroed();
__init[0] = (((43008 as i32)) as u32);
__init[1] = (((43008 as i32)) as u32);
__init[2] = (((43036 as i32)) as u32);
__init[3] = (((43037 as i32)) as u32);
__init[4] = (((43042 as i32)) as u32);
__init[5] = (((43044 as i32)) as u32);
__init[6] = (((43046 as i32)) as u32);
__init[7] = (((43046 as i32)) as u32);
__init[8] = (((43053 as i32)) as u32);
__init[9] = (((43053 as i32)) as u32);
__init[10] = (((43055 as i32)) as u32);
__init[11] = (((43057 as i32)) as u32);
__init[12] = (((43060 as i32)) as u32);
__init[13] = (((43061 as i32)) as u32);
__init[14] = (((43066 as i32)) as u32);
__init[15] = (((43068 as i32)) as u32);
__init[16] = (((43070 as i32)) as u32);
__init[17] = (((43070 as i32)) as u32);
__init[18] = (((43072 as i32)) as u32);
__init[19] = (((43072 as i32)) as u32);
__init[20] = (((43100 as i32)) as u32);
__init[21] = (((43101 as i32)) as u32);
__init[22] = (((43106 as i32)) as u32);
__init[23] = (((43108 as i32)) as u32);
__init[24] = (((43110 as i32)) as u32);
__init[25] = (((43110 as i32)) as u32);
__init[26] = (((43112 as i32)) as u32);
__init[27] = (((43112 as i32)) as u32);
__init[28] = (((43120 as i32)) as u32);
__init[29] = (((43121 as i32)) as u32);
__init[30] = (((43149 as i32)) as u32);
__init[31] = (((43150 as i32)) as u32);
__init[32] = (((43155 as i32)) as u32);
__init[33] = (((43157 as i32)) as u32);
__init[34] = (((43159 as i32)) as u32);
__init[35] = (((43159 as i32)) as u32);
__init[36] = (((43161 as i32)) as u32);
__init[37] = (((43161 as i32)) as u32);
__init[38] = (((43776 as i32)) as u32);
__init[39] = (((43776 as i32)) as u32);
__init[40] = (((43778 as i32)) as u32);
__init[41] = (((43778 as i32)) as u32);
__init[42] = (((43780 as i32)) as u32);
__init[43] = (((43781 as i32)) as u32);
__init[44] = (((43785 as i32)) as u32);
__init[45] = (((43785 as i32)) as u32);
__init[46] = (!((0 as u32)));
__init[47] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_cctx_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43168 as i32)) as u32);
__init[1] = (((43183 as i32)) as u32);
__init[2] = (((43786 as i32)) as u32);
__init[3] = (((43803 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_registers: [u32; 32] = unsafe { { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (((43008 as i32)) as u32);
__init[1] = (((43035 as i32)) as u32);
__init[2] = (((43038 as i32)) as u32);
__init[3] = (((43041 as i32)) as u32);
__init[4] = (((43043 as i32)) as u32);
__init[5] = (((43047 as i32)) as u32);
__init[6] = (((43053 as i32)) as u32);
__init[7] = (((43053 as i32)) as u32);
__init[8] = (((43055 as i32)) as u32);
__init[9] = (((43059 as i32)) as u32);
__init[10] = (((43062 as i32)) as u32);
__init[11] = (((43065 as i32)) as u32);
__init[12] = (((43067 as i32)) as u32);
__init[13] = (((43099 as i32)) as u32);
__init[14] = (((43102 as i32)) as u32);
__init[15] = (((43105 as i32)) as u32);
__init[16] = (((43107 as i32)) as u32);
__init[17] = (((43112 as i32)) as u32);
__init[18] = (((43120 as i32)) as u32);
__init[19] = (((43148 as i32)) as u32);
__init[20] = (((43151 as i32)) as u32);
__init[21] = (((43154 as i32)) as u32);
__init[22] = (((43156 as i32)) as u32);
__init[23] = (((43161 as i32)) as u32);
__init[24] = (((43200 as i32)) as u32);
__init[25] = (((43203 as i32)) as u32);
__init[26] = (((43380 as i32)) as u32);
__init[27] = (((43383 as i32)) as u32);
__init[28] = (((43776 as i32)) as u32);
__init[29] = (((43783 as i32)) as u32);
__init[30] = (!((0 as u32)));
__init[31] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_shared_const_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((43824 as i32)) as u32);
__init[1] = (((43983 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_registers: [u32; 58] = unsafe { { let mut __init: [u32; 58] = core::mem::zeroed();
__init[0] = (((43008 as i32)) as u32);
__init[1] = (((43009 as i32)) as u32);
__init[2] = (((43035 as i32)) as u32);
__init[3] = (((43037 as i32)) as u32);
__init[4] = (((43042 as i32)) as u32);
__init[5] = (((43042 as i32)) as u32);
__init[6] = (((43044 as i32)) as u32);
__init[7] = (((43044 as i32)) as u32);
__init[8] = (((43047 as i32)) as u32);
__init[9] = (((43050 as i32)) as u32);
__init[10] = (((43056 as i32)) as u32);
__init[11] = (((43056 as i32)) as u32);
__init[12] = (((43058 as i32)) as u32);
__init[13] = (((43061 as i32)) as u32);
__init[14] = (((43066 as i32)) as u32);
__init[15] = (((43066 as i32)) as u32);
__init[16] = (((43068 as i32)) as u32);
__init[17] = (((43068 as i32)) as u32);
__init[18] = (((43071 as i32)) as u32);
__init[19] = (((43073 as i32)) as u32);
__init[20] = (((43099 as i32)) as u32);
__init[21] = (((43101 as i32)) as u32);
__init[22] = (((43106 as i32)) as u32);
__init[23] = (((43106 as i32)) as u32);
__init[24] = (((43108 as i32)) as u32);
__init[25] = (((43108 as i32)) as u32);
__init[26] = (((43111 as i32)) as u32);
__init[27] = (((43111 as i32)) as u32);
__init[28] = (((43120 as i32)) as u32);
__init[29] = (((43120 as i32)) as u32);
__init[30] = (((43122 as i32)) as u32);
__init[31] = (((43122 as i32)) as u32);
__init[32] = (((43148 as i32)) as u32);
__init[33] = (((43150 as i32)) as u32);
__init[34] = (((43155 as i32)) as u32);
__init[35] = (((43155 as i32)) as u32);
__init[36] = (((43157 as i32)) as u32);
__init[37] = (((43157 as i32)) as u32);
__init[38] = (((43160 as i32)) as u32);
__init[39] = (((43160 as i32)) as u32);
__init[40] = (((43162 as i32)) as u32);
__init[41] = (((43165 as i32)) as u32);
__init[42] = (((43184 as i32)) as u32);
__init[43] = (((43195 as i32)) as u32);
__init[44] = (((43200 as i32)) as u32);
__init[45] = (((43203 as i32)) as u32);
__init[46] = (((43380 as i32)) as u32);
__init[47] = (((43383 as i32)) as u32);
__init[48] = (((43776 as i32)) as u32);
__init[49] = (((43778 as i32)) as u32);
__init[50] = (((43785 as i32)) as u32);
__init[51] = (((43785 as i32)) as u32);
__init[52] = (((43811 as i32)) as u32);
__init[53] = (((43811 as i32)) as u32);
__init[54] = (((43984 as i32)) as u32);
__init[55] = (((44031 as i32)) as u32);
__init[56] = (!((0 as u32)));
__init[57] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_cctx_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43168 as i32)) as u32);
__init[1] = (((43183 as i32)) as u32);
__init[2] = (((43786 as i32)) as u32);
__init[3] = (((43803 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_shared_const_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((43824 as i32)) as u32);
__init[1] = (((43983 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_registers: [u32; 46] = unsafe { { let mut __init: [u32; 46] = core::mem::zeroed();
__init[0] = (((43008 as i32)) as u32);
__init[1] = (((43008 as i32)) as u32);
__init[2] = (((43036 as i32)) as u32);
__init[3] = (((43037 as i32)) as u32);
__init[4] = (((43042 as i32)) as u32);
__init[5] = (((43044 as i32)) as u32);
__init[6] = (((43046 as i32)) as u32);
__init[7] = (((43046 as i32)) as u32);
__init[8] = (((43053 as i32)) as u32);
__init[9] = (((43053 as i32)) as u32);
__init[10] = (((43055 as i32)) as u32);
__init[11] = (((43057 as i32)) as u32);
__init[12] = (((43060 as i32)) as u32);
__init[13] = (((43061 as i32)) as u32);
__init[14] = (((43066 as i32)) as u32);
__init[15] = (((43068 as i32)) as u32);
__init[16] = (((43070 as i32)) as u32);
__init[17] = (((43070 as i32)) as u32);
__init[18] = (((43072 as i32)) as u32);
__init[19] = (((43072 as i32)) as u32);
__init[20] = (((43100 as i32)) as u32);
__init[21] = (((43101 as i32)) as u32);
__init[22] = (((43106 as i32)) as u32);
__init[23] = (((43108 as i32)) as u32);
__init[24] = (((43110 as i32)) as u32);
__init[25] = (((43110 as i32)) as u32);
__init[26] = (((43112 as i32)) as u32);
__init[27] = (((43112 as i32)) as u32);
__init[28] = (((43120 as i32)) as u32);
__init[29] = (((43121 as i32)) as u32);
__init[30] = (((43149 as i32)) as u32);
__init[31] = (((43150 as i32)) as u32);
__init[32] = (((43155 as i32)) as u32);
__init[33] = (((43157 as i32)) as u32);
__init[34] = (((43159 as i32)) as u32);
__init[35] = (((43159 as i32)) as u32);
__init[36] = (((43161 as i32)) as u32);
__init[37] = (((43161 as i32)) as u32);
__init[38] = (((43776 as i32)) as u32);
__init[39] = (((43776 as i32)) as u32);
__init[40] = (((43778 as i32)) as u32);
__init[41] = (((43778 as i32)) as u32);
__init[42] = (((43785 as i32)) as u32);
__init[43] = (((43785 as i32)) as u32);
__init[44] = (!((0 as u32)));
__init[45] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_cctx_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43168 as i32)) as u32);
__init[1] = (((43183 as i32)) as u32);
__init[2] = (((43786 as i32)) as u32);
__init[3] = (((43803 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_registers: [u32; 34] = unsafe { { let mut __init: [u32; 34] = core::mem::zeroed();
__init[0] = (((43008 as i32)) as u32);
__init[1] = (((43035 as i32)) as u32);
__init[2] = (((43038 as i32)) as u32);
__init[3] = (((43041 as i32)) as u32);
__init[4] = (((43043 as i32)) as u32);
__init[5] = (((43047 as i32)) as u32);
__init[6] = (((43053 as i32)) as u32);
__init[7] = (((43053 as i32)) as u32);
__init[8] = (((43055 as i32)) as u32);
__init[9] = (((43059 as i32)) as u32);
__init[10] = (((43062 as i32)) as u32);
__init[11] = (((43065 as i32)) as u32);
__init[12] = (((43067 as i32)) as u32);
__init[13] = (((43099 as i32)) as u32);
__init[14] = (((43102 as i32)) as u32);
__init[15] = (((43105 as i32)) as u32);
__init[16] = (((43107 as i32)) as u32);
__init[17] = (((43112 as i32)) as u32);
__init[18] = (((43120 as i32)) as u32);
__init[19] = (((43148 as i32)) as u32);
__init[20] = (((43151 as i32)) as u32);
__init[21] = (((43154 as i32)) as u32);
__init[22] = (((43156 as i32)) as u32);
__init[23] = (((43161 as i32)) as u32);
__init[24] = (((43200 as i32)) as u32);
__init[25] = (((43203 as i32)) as u32);
__init[26] = (((43380 as i32)) as u32);
__init[27] = (((43383 as i32)) as u32);
__init[28] = (((43776 as i32)) as u32);
__init[29] = (((43778 as i32)) as u32);
__init[30] = (((43782 as i32)) as u32);
__init[31] = (((43783 as i32)) as u32);
__init[32] = (!((0 as u32)));
__init[33] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_shared_const_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((43824 as i32)) as u32);
__init[1] = (((43983 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_registers: [u32; 44] = unsafe { { let mut __init: [u32; 44] = core::mem::zeroed();
__init[0] = (((43392 as i32)) as u32);
__init[1] = (((43396 as i32)) as u32);
__init[2] = (((43422 as i32)) as u32);
__init[3] = (((43422 as i32)) as u32);
__init[4] = (((43431 as i32)) as u32);
__init[5] = (((43431 as i32)) as u32);
__init[6] = (((43434 as i32)) as u32);
__init[7] = (((43434 as i32)) as u32);
__init[8] = (((43439 as i32)) as u32);
__init[9] = (((43440 as i32)) as u32);
__init[10] = (((43442 as i32)) as u32);
__init[11] = (((43445 as i32)) as u32);
__init[12] = (((43450 as i32)) as u32);
__init[13] = (((43450 as i32)) as u32);
__init[14] = (((43452 as i32)) as u32);
__init[15] = (((43452 as i32)) as u32);
__init[16] = (((43460 as i32)) as u32);
__init[17] = (((43460 as i32)) as u32);
__init[18] = (((43462 as i32)) as u32);
__init[19] = (((43462 as i32)) as u32);
__init[20] = (((43469 as i32)) as u32);
__init[21] = (((43469 as i32)) as u32);
__init[22] = (((43514 as i32)) as u32);
__init[23] = (((43516 as i32)) as u32);
__init[24] = (((43520 as i32)) as u32);
__init[25] = (((43520 as i32)) as u32);
__init[26] = (((43533 as i32)) as u32);
__init[27] = (((43538 as i32)) as u32);
__init[28] = (((43568 as i32)) as u32);
__init[29] = (((43569 as i32)) as u32);
__init[30] = (((43762 as i32)) as u32);
__init[31] = (((43763 as i32)) as u32);
__init[32] = (((43776 as i32)) as u32);
__init[33] = (((43779 as i32)) as u32);
__init[34] = (((43781 as i32)) as u32);
__init[35] = (((43781 as i32)) as u32);
__init[36] = (((43785 as i32)) as u32);
__init[37] = (((43785 as i32)) as u32);
__init[38] = (((43811 as i32)) as u32);
__init[39] = (((43811 as i32)) as u32);
__init[40] = (((43984 as i32)) as u32);
__init[41] = (((44031 as i32)) as u32);
__init[42] = (!((0 as u32)));
__init[43] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_cctx_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43488 as i32)) as u32);
__init[1] = (((43513 as i32)) as u32);
__init[2] = (((43786 as i32)) as u32);
__init[3] = (((43803 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_shared_const_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43584 as i32)) as u32);
__init[1] = (((43743 as i32)) as u32);
__init[2] = (((43824 as i32)) as u32);
__init[3] = (((43983 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43441 as i32)) as u32);
__init[1] = (((43441 as i32)) as u32);
__init[2] = (((43476 as i32)) as u32);
__init[3] = (((43487 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_registers: [u32; 36] = unsafe { { let mut __init: [u32; 36] = core::mem::zeroed();
__init[0] = (((43392 as i32)) as u32);
__init[1] = (((43392 as i32)) as u32);
__init[2] = (((43394 as i32)) as u32);
__init[3] = (((43396 as i32)) as u32);
__init[4] = (((43422 as i32)) as u32);
__init[5] = (((43426 as i32)) as u32);
__init[6] = (((43431 as i32)) as u32);
__init[7] = (((43432 as i32)) as u32);
__init[8] = (((43434 as i32)) as u32);
__init[9] = (((43435 as i32)) as u32);
__init[10] = (((43438 as i32)) as u32);
__init[11] = (((43438 as i32)) as u32);
__init[12] = (((43440 as i32)) as u32);
__init[13] = (((43441 as i32)) as u32);
__init[14] = (((43443 as i32)) as u32);
__init[15] = (((43445 as i32)) as u32);
__init[16] = (((43450 as i32)) as u32);
__init[17] = (((43452 as i32)) as u32);
__init[18] = (((43454 as i32)) as u32);
__init[19] = (((43454 as i32)) as u32);
__init[20] = (((43461 as i32)) as u32);
__init[21] = (((43461 as i32)) as u32);
__init[22] = (((43470 as i32)) as u32);
__init[23] = (((43470 as i32)) as u32);
__init[24] = (((43520 as i32)) as u32);
__init[25] = (((43523 as i32)) as u32);
__init[26] = (((43776 as i32)) as u32);
__init[27] = (((43776 as i32)) as u32);
__init[28] = (((43778 as i32)) as u32);
__init[29] = (((43778 as i32)) as u32);
__init[30] = (((43780 as i32)) as u32);
__init[31] = (((43781 as i32)) as u32);
__init[32] = (((43785 as i32)) as u32);
__init[33] = (((43785 as i32)) as u32);
__init[34] = (!((0 as u32)));
__init[35] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43488 as i32)) as u32);
__init[1] = (((43513 as i32)) as u32);
__init[2] = (((43786 as i32)) as u32);
__init[3] = (((43803 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_registers: [u32; 32] = unsafe { { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (((43392 as i32)) as u32);
__init[1] = (((43394 as i32)) as u32);
__init[2] = (((43397 as i32)) as u32);
__init[3] = (((43430 as i32)) as u32);
__init[4] = (((43432 as i32)) as u32);
__init[5] = (((43433 as i32)) as u32);
__init[6] = (((43435 as i32)) as u32);
__init[7] = (((43438 as i32)) as u32);
__init[8] = (((43440 as i32)) as u32);
__init[9] = (((43443 as i32)) as u32);
__init[10] = (((43446 as i32)) as u32);
__init[11] = (((43449 as i32)) as u32);
__init[12] = (((43451 as i32)) as u32);
__init[13] = (((43455 as i32)) as u32);
__init[14] = (((43458 as i32)) as u32);
__init[15] = (((43459 as i32)) as u32);
__init[16] = (((43461 as i32)) as u32);
__init[17] = (((43461 as i32)) as u32);
__init[18] = (((43469 as i32)) as u32);
__init[19] = (((43470 as i32)) as u32);
__init[20] = (((43472 as i32)) as u32);
__init[21] = (((43475 as i32)) as u32);
__init[22] = (((43521 as i32)) as u32);
__init[23] = (((43532 as i32)) as u32);
__init[24] = (((43568 as i32)) as u32);
__init[25] = (((43569 as i32)) as u32);
__init[26] = (((43762 as i32)) as u32);
__init[27] = (((43763 as i32)) as u32);
__init[28] = (((43776 as i32)) as u32);
__init[29] = (((43783 as i32)) as u32);
__init[30] = (!((0 as u32)));
__init[31] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_shared_const_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43584 as i32)) as u32);
__init[1] = (((43743 as i32)) as u32);
__init[2] = (((43824 as i32)) as u32);
__init[3] = (((43983 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_registers: [u32; 30] = unsafe { { let mut __init: [u32; 30] = core::mem::zeroed();
__init[0] = (((43440 as i32)) as u32);
__init[1] = (((43440 as i32)) as u32);
__init[2] = (((43442 as i32)) as u32);
__init[3] = (((43445 as i32)) as u32);
__init[4] = (((43450 as i32)) as u32);
__init[5] = (((43450 as i32)) as u32);
__init[6] = (((43452 as i32)) as u32);
__init[7] = (((43452 as i32)) as u32);
__init[8] = (((43460 as i32)) as u32);
__init[9] = (((43460 as i32)) as u32);
__init[10] = (((43469 as i32)) as u32);
__init[11] = (((43469 as i32)) as u32);
__init[12] = (((43514 as i32)) as u32);
__init[13] = (((43516 as i32)) as u32);
__init[14] = (((43520 as i32)) as u32);
__init[15] = (((43520 as i32)) as u32);
__init[16] = (((43536 as i32)) as u32);
__init[17] = (((43538 as i32)) as u32);
__init[18] = (((43569 as i32)) as u32);
__init[19] = (((43573 as i32)) as u32);
__init[20] = (((43763 as i32)) as u32);
__init[21] = (((43763 as i32)) as u32);
__init[22] = (((43776 as i32)) as u32);
__init[23] = (((43777 as i32)) as u32);
__init[24] = (((43811 as i32)) as u32);
__init[25] = (((43811 as i32)) as u32);
__init[26] = (((43984 as i32)) as u32);
__init[27] = (((44031 as i32)) as u32);
__init[28] = (!((0 as u32)));
__init[29] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_cctx_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43490 as i32)) as u32);
__init[1] = (((43491 as i32)) as u32);
__init[2] = (((43494 as i32)) as u32);
__init[3] = (((43513 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_shared_const_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43584 as i32)) as u32);
__init[1] = (((43743 as i32)) as u32);
__init[2] = (((43824 as i32)) as u32);
__init[3] = (((43983 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_dp_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43441 as i32)) as u32);
__init[1] = (((43441 as i32)) as u32);
__init[2] = (((43476 as i32)) as u32);
__init[3] = (((43487 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_sp_top_registers: [u32; 18] = unsafe { { let mut __init: [u32; 18] = core::mem::zeroed();
__init[0] = (((43440 as i32)) as u32);
__init[1] = (((43441 as i32)) as u32);
__init[2] = (((43443 as i32)) as u32);
__init[3] = (((43445 as i32)) as u32);
__init[4] = (((43450 as i32)) as u32);
__init[5] = (((43452 as i32)) as u32);
__init[6] = (((43454 as i32)) as u32);
__init[7] = (((43454 as i32)) as u32);
__init[8] = (((43461 as i32)) as u32);
__init[9] = (((43461 as i32)) as u32);
__init[10] = (((43470 as i32)) as u32);
__init[11] = (((43470 as i32)) as u32);
__init[12] = (((43520 as i32)) as u32);
__init[13] = (((43520 as i32)) as u32);
__init[14] = (((43776 as i32)) as u32);
__init[15] = (((43776 as i32)) as u32);
__init[16] = (!((0 as u32)));
__init[17] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_sp_top_cctx_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43490 as i32)) as u32);
__init[1] = (((43491 as i32)) as u32);
__init[2] = (((43494 as i32)) as u32);
__init[3] = (((43513 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_usptp_registers: [u32; 24] = unsafe { { let mut __init: [u32; 24] = core::mem::zeroed();
__init[0] = (((43440 as i32)) as u32);
__init[1] = (((43443 as i32)) as u32);
__init[2] = (((43446 as i32)) as u32);
__init[3] = (((43449 as i32)) as u32);
__init[4] = (((43451 as i32)) as u32);
__init[5] = (((43454 as i32)) as u32);
__init[6] = (((43458 as i32)) as u32);
__init[7] = (((43459 as i32)) as u32);
__init[8] = (((43461 as i32)) as u32);
__init[9] = (((43461 as i32)) as u32);
__init[10] = (((43469 as i32)) as u32);
__init[11] = (((43470 as i32)) as u32);
__init[12] = (((43472 as i32)) as u32);
__init[13] = (((43475 as i32)) as u32);
__init[14] = (((43569 as i32)) as u32);
__init[15] = (((43569 as i32)) as u32);
__init[16] = (((43763 as i32)) as u32);
__init[17] = (((43763 as i32)) as u32);
__init[18] = (((43776 as i32)) as u32);
__init[19] = (((43777 as i32)) as u32);
__init[20] = (((43782 as i32)) as u32);
__init[21] = (((43782 as i32)) as u32);
__init[22] = (!((0 as u32)));
__init[23] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_usptp_shared_const_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((43584 as i32)) as u32);
__init[1] = (((43743 as i32)) as u32);
__init[2] = (((43824 as i32)) as u32);
__init[3] = (((43983 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_tpl1_slice_pipe_br_cluster_sp_vs_usptp_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((45824 as i32)) as u32);
__init[1] = (((45828 as i32)) as u32);
__init[2] = (((45831 as i32)) as u32);
__init[3] = (((45831 as i32)) as u32);
__init[4] = (((45833 as i32)) as u32);
__init[5] = (((45833 as i32)) as u32);
__init[6] = (!((0 as u32)));
__init[7] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_tpl1_slice_pipe_bv_cluster_sp_vs_usptp_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((45824 as i32)) as u32);
__init[1] = (((45828 as i32)) as u32);
__init[2] = (((45831 as i32)) as u32);
__init[3] = (((45831 as i32)) as u32);
__init[4] = (((45833 as i32)) as u32);
__init[5] = (((45833 as i32)) as u32);
__init[6] = (!((0 as u32)));
__init[7] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((45440 as i32)) as u32);
__init[1] = (((45443 as i32)) as u32);
__init[2] = (((45456 as i32)) as u32);
__init[3] = (((45461 as i32)) as u32);
__init[4] = (((45760 as i32)) as u32);
__init[5] = (((45783 as i32)) as u32);
__init[6] = (((45824 as i32)) as u32);
__init[7] = (((45828 as i32)) as u32);
__init[8] = (((45831 as i32)) as u32);
__init[9] = (((45831 as i32)) as u32);
__init[10] = (((45833 as i32)) as u32);
__init[11] = (((45833 as i32)) as u32);
__init[12] = (!((0 as u32)));
__init[13] = (!((0 as u32)));
__init } };
    pub static gen8_0_0_tpl1_slice_pipe_lpac_cluster_sp_ps_usptp_registers: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((45440 as i32)) as u32);
__init[1] = (((45441 as i32)) as u32);
__init[2] = (((45824 as i32)) as u32);
__init[3] = (((45825 as i32)) as u32);
__init[4] = (((45828 as i32)) as u32);
__init[5] = (((45828 as i32)) as u32);
__init[6] = (((45831 as i32)) as u32);
__init[7] = (((45831 as i32)) as u32);
__init[8] = (((45833 as i32)) as u32);
__init[9] = (((45833 as i32)) as u32);
__init[10] = (!((0 as u32)));
__init[11] = (!((0 as u32)));
__init } };
    pub static mut gen8_0_0_cp_indexed_reg_list: [gen8_cp_indexed_reg; 28] = unsafe { { let mut __init: [gen8_cp_indexed_reg; 28] = core::mem::zeroed();
__init[0].addr = (((2288 as i32)) as u32);
__init[0].data = (((2289 as i32)) as u32);
__init[0].slice_region = (0 as u32);
__init[0].pipe_id = (((1 as i32)) as u32);
__init[0].size = (((64 as i32)) as u32);
__init[1].addr = (((2288 as i32)) as u32);
__init[1].data = (((2289 as i32)) as u32);
__init[1].slice_region = (0 as u32);
__init[1].pipe_id = (((2 as i32)) as u32);
__init[1].size = (((64 as i32)) as u32);
__init[2].addr = (((2288 as i32)) as u32);
__init[2].data = (((2289 as i32)) as u32);
__init[2].slice_region = (0 as u32);
__init[2].pipe_id = (((3 as i32)) as u32);
__init[2].size = (((64 as i32)) as u32);
__init[3].addr = (((2288 as i32)) as u32);
__init[3].data = (((2289 as i32)) as u32);
__init[3].slice_region = (0 as u32);
__init[3].pipe_id = (((4 as i32)) as u32);
__init[3].size = (((64 as i32)) as u32);
__init[4].addr = (((2288 as i32)) as u32);
__init[4].data = (((2289 as i32)) as u32);
__init[4].slice_region = (0 as u32);
__init[4].pipe_id = (((5 as i32)) as u32);
__init[4].size = (((64 as i32)) as u32);
__init[5].addr = (((2288 as i32)) as u32);
__init[5].data = (((2289 as i32)) as u32);
__init[5].slice_region = (0 as u32);
__init[5].pipe_id = (((6 as i32)) as u32);
__init[5].size = (((64 as i32)) as u32);
__init[6].addr = (((2288 as i32)) as u32);
__init[6].data = (((2289 as i32)) as u32);
__init[6].slice_region = (0 as u32);
__init[6].pipe_id = (((7 as i32)) as u32);
__init[6].size = (((64 as i32)) as u32);
__init[7].addr = (((2290 as i32)) as u32);
__init[7].data = (((2291 as i32)) as u32);
__init[7].slice_region = (0 as u32);
__init[7].pipe_id = (((1 as i32)) as u32);
__init[7].size = (((512 as i32)) as u32);
__init[8].addr = (((2290 as i32)) as u32);
__init[8].data = (((2291 as i32)) as u32);
__init[8].slice_region = (0 as u32);
__init[8].pipe_id = (((2 as i32)) as u32);
__init[8].size = (((512 as i32)) as u32);
__init[9].addr = (((2290 as i32)) as u32);
__init[9].data = (((2291 as i32)) as u32);
__init[9].slice_region = (0 as u32);
__init[9].pipe_id = (((3 as i32)) as u32);
__init[9].size = (((512 as i32)) as u32);
__init[10].addr = (((2292 as i32)) as u32);
__init[10].data = (((2293 as i32)) as u32);
__init[10].slice_region = (0 as u32);
__init[10].pipe_id = (((1 as i32)) as u32);
__init[10].size = (((2048 as i32)) as u32);
__init[11].addr = (((2292 as i32)) as u32);
__init[11].data = (((2293 as i32)) as u32);
__init[11].slice_region = (0 as u32);
__init[11].pipe_id = (((2 as i32)) as u32);
__init[11].size = (((2048 as i32)) as u32);
__init[12].addr = (((2292 as i32)) as u32);
__init[12].data = (((2293 as i32)) as u32);
__init[12].slice_region = (0 as u32);
__init[12].pipe_id = (((3 as i32)) as u32);
__init[12].size = (((512 as i32)) as u32);
__init[13].addr = (((2292 as i32)) as u32);
__init[13].data = (((2293 as i32)) as u32);
__init[13].slice_region = (0 as u32);
__init[13].pipe_id = (((4 as i32)) as u32);
__init[13].size = (((256 as i32)) as u32);
__init[14].addr = (((2292 as i32)) as u32);
__init[14].data = (((2293 as i32)) as u32);
__init[14].slice_region = (0 as u32);
__init[14].pipe_id = (((5 as i32)) as u32);
__init[14].size = (((256 as i32)) as u32);
__init[15].addr = (((2292 as i32)) as u32);
__init[15].data = (((2293 as i32)) as u32);
__init[15].slice_region = (0 as u32);
__init[15].pipe_id = (((6 as i32)) as u32);
__init[15].size = (((256 as i32)) as u32);
__init[16].addr = (((2292 as i32)) as u32);
__init[16].data = (((2293 as i32)) as u32);
__init[16].slice_region = (0 as u32);
__init[16].pipe_id = (((7 as i32)) as u32);
__init[16].size = (((256 as i32)) as u32);
__init[17].addr = (((2296 as i32)) as u32);
__init[17].data = (((2297 as i32)) as u32);
__init[17].slice_region = (0 as u32);
__init[17].pipe_id = (((1 as i32)) as u32);
__init[17].size = (((32768 as i32)) as u32);
__init[18].addr = (((2296 as i32)) as u32);
__init[18].data = (((2297 as i32)) as u32);
__init[18].slice_region = (0 as u32);
__init[18].pipe_id = (((2 as i32)) as u32);
__init[18].size = (((32768 as i32)) as u32);
__init[19].addr = (((2296 as i32)) as u32);
__init[19].data = (((2297 as i32)) as u32);
__init[19].slice_region = (0 as u32);
__init[19].pipe_id = (((3 as i32)) as u32);
__init[19].size = (((32768 as i32)) as u32);
__init[20].addr = (((2296 as i32)) as u32);
__init[20].data = (((2297 as i32)) as u32);
__init[20].slice_region = (0 as u32);
__init[20].pipe_id = (((4 as i32)) as u32);
__init[20].size = (((32768 as i32)) as u32);
__init[21].addr = (((2296 as i32)) as u32);
__init[21].data = (((2297 as i32)) as u32);
__init[21].slice_region = (0 as u32);
__init[21].pipe_id = (((5 as i32)) as u32);
__init[21].size = (((32768 as i32)) as u32);
__init[22].addr = (((2296 as i32)) as u32);
__init[22].data = (((2297 as i32)) as u32);
__init[22].slice_region = (0 as u32);
__init[22].pipe_id = (((6 as i32)) as u32);
__init[22].size = (((32768 as i32)) as u32);
__init[23].addr = (((2296 as i32)) as u32);
__init[23].data = (((2297 as i32)) as u32);
__init[23].slice_region = (0 as u32);
__init[23].pipe_id = (((7 as i32)) as u32);
__init[23].size = (((32768 as i32)) as u32);
__init[24].addr = (((2298 as i32)) as u32);
__init[24].data = (((2299 as i32)) as u32);
__init[24].slice_region = (0 as u32);
__init[24].pipe_id = (0 as u32);
__init[24].size = (((16640 as i32)) as u32);
__init[25].addr = (((2300 as i32)) as u32);
__init[25].data = (((2301 as i32)) as u32);
__init[25].slice_region = (0 as u32);
__init[25].pipe_id = (0 as u32);
__init[25].size = (((64 as i32)) as u32);
__init[26].addr = (((2302 as i32)) as u32);
__init[26].data = (((2303 as i32)) as u32);
__init[26].slice_region = (0 as u32);
__init[26].pipe_id = (((6 as i32)) as u32);
__init[26].size = (((4352 as i32)) as u32);
__init[27].addr = (((2302 as i32)) as u32);
__init[27].data = (((2303 as i32)) as u32);
__init[27].slice_region = (0 as u32);
__init[27].pipe_id = (((7 as i32)) as u32);
__init[27].size = (((4352 as i32)) as u32);
__init } };
    pub static mut gen8_0_0_cp_mempool_reg_list: [gen8_cp_indexed_reg; 4] = unsafe { { let mut __init: [gen8_cp_indexed_reg; 4] = core::mem::zeroed();
__init[0].addr = (((2294 as i32)) as u32);
__init[0].data = (((2295 as i32)) as u32);
__init[0].slice_region = (0 as u32);
__init[0].pipe_id = (((1 as i32)) as u32);
__init[0].size = (((9216 as i32)) as u32);
__init[1].addr = (((2294 as i32)) as u32);
__init[1].data = (((2295 as i32)) as u32);
__init[1].slice_region = (0 as u32);
__init[1].pipe_id = (((2 as i32)) as u32);
__init[1].size = (((9216 as i32)) as u32);
__init[2].addr = (((2816 as i32)) as u32);
__init[2].data = (((2817 as i32)) as u32);
__init[2].slice_region = (((1 as i32)) as u32);
__init[2].pipe_id = (((1 as i32)) as u32);
__init[2].size = (((9216 as i32)) as u32);
__init[3].addr = (((2816 as i32)) as u32);
__init[3].data = (((2817 as i32)) as u32);
__init[3].slice_region = (((1 as i32)) as u32);
__init[3].pipe_id = (((2 as i32)) as u32);
__init[3].size = (((9216 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static gen8_0_0_snapshot_block_list: gen8_snapshot_block_list = unsafe { { let mut __init: gen8_snapshot_block_list = core::mem::zeroed();
__init.pre_crashdumper_regs = (((&raw mut (gen8_0_0_ahb_registers))) as *mut gen8_reg_list);
__init.num_pre_crashdumper_regs = (4 as u64);
__init.debugbus_blocks = (((&raw const (gen8_debugbus_blocks))) as *const u32);
__init.debugbus_blocks_len = (152 as u64);
__init.gbif_debugbus_blocks = (((&raw const (gen8_gbif_debugbus_blocks))) as *const u32);
__init.gbif_debugbus_blocks_len = (1 as u64);
__init.cx_debugbus_blocks = (((&raw const (gen8_cx_debugbus_blocks))) as *const u32);
__init.cx_debugbus_blocks_len = (3 as u64);
__init.external_core_regs = (((&raw mut (gen8_0_0_external_core_regs))) as *mut *const u32);
__init.num_external_core_regs = (6 as u64);
__init.gmu_cx_unsliced_regs = (((&raw const (gen8_0_0_gmu_registers))) as *const u32);
__init.gmu_gx_regs = (((&raw mut (gen8_gmu_gx_registers))) as *mut gen8_reg_list);
__init.num_gmu_gx_regs = (7 as u64);
__init.rscc_regs = (((&raw const (gen8_0_0_rscc_rsc_registers))) as *const u32);
__init.reg_list = (((&raw mut (gen8_0_0_reg_list))) as *mut gen8_reg_list);
__init.cx_misc_regs = (((&raw const (gen8_0_0_cx_misc_registers))) as *const u32);
__init.shader_blocks = (((&raw mut (gen8_0_0_shader_blocks))) as *mut gen8_shader_block);
__init.num_shader_blocks = (99 as u64);
__init.cp_clusters = (((&raw mut (gen8_0_0_cp_clusters))) as *mut gen8_cluster_registers);
__init.num_cp_clusters = (10 as u64);
__init.clusters = (((&raw mut (gen8_0_0_mvc_clusters))) as *mut gen8_cluster_registers);
__init.num_clusters = (48 as u64);
__init.sptp_clusters = (((&raw mut (gen8_0_0_sptp_clusters))) as *mut gen8_sptp_cluster_registers);
__init.num_sptp_clusters = (66 as u64);
__init.index_registers = (((&raw mut (gen8_0_0_cp_indexed_reg_list))) as *mut gen8_cp_indexed_reg);
__init.index_registers_len = (28 as u64);
__init.mempool_index_registers = (((&raw mut (gen8_0_0_cp_mempool_reg_list))) as *mut gen8_cp_indexed_reg);
__init.mempool_index_registers_len = (4 as u64);
__init } };
    pub static gen8_3_0_debugbus_blocks: [u32; 54] = unsafe { { let mut __init: [u32; 54] = core::mem::zeroed();
__init[0] = (((9 as i32)) as u32);
__init[1] = (((10 as i32)) as u32);
__init[2] = (((11 as i32)) as u32);
__init[3] = (((12 as i32)) as u32);
__init[4] = (((13 as i32)) as u32);
__init[5] = (((14 as i32)) as u32);
__init[6] = (((15 as i32)) as u32);
__init[7] = (((20 as i32)) as u32);
__init[8] = (((21 as i32)) as u32);
__init[9] = (((24 as i32)) as u32);
__init[10] = (((25 as i32)) as u32);
__init[11] = (((40 as i32)) as u32);
__init[12] = (((41 as i32)) as u32);
__init[13] = (((42 as i32)) as u32);
__init[14] = (((56 as i32)) as u32);
__init[15] = (((57 as i32)) as u32);
__init[16] = (((58 as i32)) as u32);
__init[17] = (((59 as i32)) as u32);
__init[18] = (((60 as i32)) as u32);
__init[19] = (((61 as i32)) as u32);
__init[20] = (((80 as i32)) as u32);
__init[21] = (((81 as i32)) as u32);
__init[22] = (((128 as i32)) as u32);
__init[23] = (((129 as i32)) as u32);
__init[24] = (((130 as i32)) as u32);
__init[25] = (((131 as i32)) as u32);
__init[26] = (((133 as i32)) as u32);
__init[27] = (((134 as i32)) as u32);
__init[28] = (((135 as i32)) as u32);
__init[29] = (((136 as i32)) as u32);
__init[30] = (((137 as i32)) as u32);
__init[31] = (((138 as i32)) as u32);
__init[32] = (((139 as i32)) as u32);
__init[33] = (((140 as i32)) as u32);
__init[34] = (((141 as i32)) as u32);
__init[35] = (((142 as i32)) as u32);
__init[36] = (((143 as i32)) as u32);
__init[37] = (((145 as i32)) as u32);
__init[38] = (((146 as i32)) as u32);
__init[39] = (((147 as i32)) as u32);
__init[40] = (((148 as i32)) as u32);
__init[41] = (((149 as i32)) as u32);
__init[42] = (((150 as i32)) as u32);
__init[43] = (((151 as i32)) as u32);
__init[44] = (((152 as i32)) as u32);
__init[45] = (((160 as i32)) as u32);
__init[46] = (((166 as i32)) as u32);
__init[47] = (((167 as i32)) as u32);
__init[48] = (((178 as i32)) as u32);
__init[49] = (((179 as i32)) as u32);
__init[50] = (((190 as i32)) as u32);
__init[51] = (((196 as i32)) as u32);
__init[52] = (((202 as i32)) as u32);
__init[53] = (((208 as i32)) as u32);
__init } };
    pub static mut gen8_3_0_external_core_regs: [*const u32; 10] = unsafe { { let mut __init: [*const u32; 10] = core::mem::zeroed();
__init[0] = (((&raw const (gen8_3_0_gdpm_lkg_registers))) as *const u32);
__init[1] = (((&raw const (gen8_0_0_gpu_cc_ahb2phy_broadcast_swman_registers))) as *const u32);
__init[2] = (((&raw const (gen8_0_0_gpu_cc_ahb2phy_swman_registers))) as *const u32);
__init[3] = (((&raw const (gen8_3_0_gpu_cc_gpu_cc_reg_registers))) as *const u32);
__init[4] = (((&raw const (gen8_3_0_gpu_cc_pll0_cm_pll_lucid_ole_registers))) as *const u32);
__init[5] = (((&raw const (gen8_3_0_acd_acd_mnd_registers))) as *const u32);
__init[6] = (((&raw const (gen8_0_0_gx_clkctl_ahb2phy_broadcast_swman_registers))) as *const u32);
__init[7] = (((&raw const (gen8_0_0_gx_clkctl_ahb2phy_swman_registers))) as *const u32);
__init[8] = (((&raw const (gen8_3_0_gx_clkctl_pll0_cm_pll_lucid_ole_registers))) as *const u32);
__init[9] = (((&raw const (gen8_3_0_gx_clkctl_gx_clkctl_reg_registers))) as *const u32);
__init } };
    pub static gen8_3_0_gdpm_lkg_registers: [u32; 18] = unsafe { { let mut __init: [u32; 18] = core::mem::zeroed();
__init[0] = (((138240 as i32)) as u32);
__init[1] = (((138240 as i32)) as u32);
__init[2] = (((138248 as i32)) as u32);
__init[3] = (((138249 as i32)) as u32);
__init[4] = (((138254 as i32)) as u32);
__init[5] = (((138255 as i32)) as u32);
__init[6] = (((138319 as i32)) as u32);
__init[7] = (((138320 as i32)) as u32);
__init[8] = (((138322 as i32)) as u32);
__init[9] = (((138322 as i32)) as u32);
__init[10] = (((138324 as i32)) as u32);
__init[11] = (((138326 as i32)) as u32);
__init[12] = (((138328 as i32)) as u32);
__init[13] = (((138330 as i32)) as u32);
__init[14] = (((138332 as i32)) as u32);
__init[15] = (((138336 as i32)) as u32);
__init[16] = (!((0 as u32)));
__init[17] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_gpu_cc_gpu_cc_reg_registers: [u32; 56] = unsafe { { let mut __init: [u32; 56] = core::mem::zeroed();
__init[0] = (((152576 as i32)) as u32);
__init[1] = (((152580 as i32)) as u32);
__init[2] = (((153600 as i32)) as u32);
__init[3] = (((153604 as i32)) as u32);
__init[4] = (((154624 as i32)) as u32);
__init[5] = (((154628 as i32)) as u32);
__init[6] = (((155648 as i32)) as u32);
__init[7] = (((155652 as i32)) as u32);
__init[8] = (((156672 as i32)) as u32);
__init[9] = (((156678 as i32)) as u32);
__init[10] = (((156693 as i32)) as u32);
__init[11] = (((156701 as i32)) as u32);
__init[12] = (((156703 as i32)) as u32);
__init[13] = (((156727 as i32)) as u32);
__init[14] = (((156729 as i32)) as u32);
__init[15] = (((156731 as i32)) as u32);
__init[16] = (((156733 as i32)) as u32);
__init[17] = (((156735 as i32)) as u32);
__init[18] = (((156739 as i32)) as u32);
__init[19] = (((156740 as i32)) as u32);
__init[20] = (((156792 as i32)) as u32);
__init[21] = (((156794 as i32)) as u32);
__init[22] = (((156809 as i32)) as u32);
__init[23] = (((156810 as i32)) as u32);
__init[24] = (((156828 as i32)) as u32);
__init[25] = (((156830 as i32)) as u32);
__init[26] = (((156832 as i32)) as u32);
__init[27] = (((156833 as i32)) as u32);
__init[28] = (((156869 as i32)) as u32);
__init[29] = (((156871 as i32)) as u32);
__init[30] = (((156904 as i32)) as u32);
__init[31] = (((156906 as i32)) as u32);
__init[32] = (((156921 as i32)) as u32);
__init[33] = (((156924 as i32)) as u32);
__init[34] = (((156939 as i32)) as u32);
__init[35] = (((156939 as i32)) as u32);
__init[36] = (((156956 as i32)) as u32);
__init[37] = (((156958 as i32)) as u32);
__init[38] = (((156992 as i32)) as u32);
__init[39] = (((157003 as i32)) as u32);
__init[40] = (((157012 as i32)) as u32);
__init[41] = (((157014 as i32)) as u32);
__init[42] = (((157016 as i32)) as u32);
__init[43] = (((157020 as i32)) as u32);
__init[44] = (((157022 as i32)) as u32);
__init[45] = (((157023 as i32)) as u32);
__init[46] = (((157027 as i32)) as u32);
__init[47] = (((157027 as i32)) as u32);
__init[48] = (((157037 as i32)) as u32);
__init[49] = (((157043 as i32)) as u32);
__init[50] = (((157046 as i32)) as u32);
__init[51] = (((157046 as i32)) as u32);
__init[52] = (((157048 as i32)) as u32);
__init[53] = (((157050 as i32)) as u32);
__init[54] = (!((0 as u32)));
__init[55] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_gpu_cc_pll0_cm_pll_lucid_ole_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((147456 as i32)) as u32);
__init[1] = (((147471 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_acd_acd_mnd_registers: [u32; 22] = unsafe { { let mut __init: [u32; 22] = core::mem::zeroed();
__init[0] = (((107520 as i32)) as u32);
__init[1] = (((107542 as i32)) as u32);
__init[2] = (((107552 as i32)) as u32);
__init[3] = (((107565 as i32)) as u32);
__init[4] = (((107568 as i32)) as u32);
__init[5] = (((107569 as i32)) as u32);
__init[6] = (((107573 as i32)) as u32);
__init[7] = (((107573 as i32)) as u32);
__init[8] = (((107575 as i32)) as u32);
__init[9] = (((107575 as i32)) as u32);
__init[10] = (((107578 as i32)) as u32);
__init[11] = (((107578 as i32)) as u32);
__init[12] = (((107586 as i32)) as u32);
__init[13] = (((107586 as i32)) as u32);
__init[14] = (((107606 as i32)) as u32);
__init[15] = (((107608 as i32)) as u32);
__init[16] = (((107611 as i32)) as u32);
__init[17] = (((107613 as i32)) as u32);
__init[18] = (((107615 as i32)) as u32);
__init[19] = (((107618 as i32)) as u32);
__init[20] = (!((0 as u32)));
__init[21] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_gx_clkctl_pll0_cm_pll_lucid_ole_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((102400 as i32)) as u32);
__init[1] = (((102415 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_gx_clkctl_gx_clkctl_reg_registers: [u32; 26] = unsafe { { let mut __init: [u32; 26] = core::mem::zeroed();
__init[0] = (((106496 as i32)) as u32);
__init[1] = (((106500 as i32)) as u32);
__init[2] = (((106504 as i32)) as u32);
__init[3] = (((106514 as i32)) as u32);
__init[4] = (((106516 as i32)) as u32);
__init[5] = (((106516 as i32)) as u32);
__init[6] = (((106519 as i32)) as u32);
__init[7] = (((106519 as i32)) as u32);
__init[8] = (((106521 as i32)) as u32);
__init[9] = (((106521 as i32)) as u32);
__init[10] = (((106530 as i32)) as u32);
__init[11] = (((106530 as i32)) as u32);
__init[12] = (((106532 as i32)) as u32);
__init[13] = (((106537 as i32)) as u32);
__init[14] = (((106559 as i32)) as u32);
__init[15] = (((106589 as i32)) as u32);
__init[16] = (((106592 as i32)) as u32);
__init[17] = (((106595 as i32)) as u32);
__init[18] = (((106597 as i32)) as u32);
__init[19] = (((106598 as i32)) as u32);
__init[20] = (((106600 as i32)) as u32);
__init[21] = (((106614 as i32)) as u32);
__init[22] = (((106616 as i32)) as u32);
__init[23] = (((106619 as i32)) as u32);
__init[24] = (!((0 as u32)));
__init[25] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_gmu_registers: [u32; 312] = unsafe { { let mut __init: [u32; 312] = core::mem::zeroed();
__init[0] = (((65537 as i32)) as u32);
__init[1] = (((65537 as i32)) as u32);
__init[2] = (((65539 as i32)) as u32);
__init[3] = (((65539 as i32)) as u32);
__init[4] = (((66561 as i32)) as u32);
__init[5] = (((66561 as i32)) as u32);
__init[6] = (((66563 as i32)) as u32);
__init[7] = (((66563 as i32)) as u32);
__init[8] = (((67585 as i32)) as u32);
__init[9] = (((67585 as i32)) as u32);
__init[10] = (((67587 as i32)) as u32);
__init[11] = (((67587 as i32)) as u32);
__init[12] = (((68609 as i32)) as u32);
__init[13] = (((68609 as i32)) as u32);
__init[14] = (((68611 as i32)) as u32);
__init[15] = (((68611 as i32)) as u32);
__init[16] = (((69633 as i32)) as u32);
__init[17] = (((69633 as i32)) as u32);
__init[18] = (((69635 as i32)) as u32);
__init[19] = (((69635 as i32)) as u32);
__init[20] = (((70657 as i32)) as u32);
__init[21] = (((70657 as i32)) as u32);
__init[22] = (((70659 as i32)) as u32);
__init[23] = (((70659 as i32)) as u32);
__init[24] = (((71681 as i32)) as u32);
__init[25] = (((71681 as i32)) as u32);
__init[26] = (((71683 as i32)) as u32);
__init[27] = (((71683 as i32)) as u32);
__init[28] = (((72705 as i32)) as u32);
__init[29] = (((72705 as i32)) as u32);
__init[30] = (((72707 as i32)) as u32);
__init[31] = (((72707 as i32)) as u32);
__init[32] = (((128000 as i32)) as u32);
__init[33] = (((128011 as i32)) as u32);
__init[34] = (((128015 as i32)) as u32);
__init[35] = (((128017 as i32)) as u32);
__init[36] = (((128256 as i32)) as u32);
__init[37] = (((128256 as i32)) as u32);
__init[38] = (((128263 as i32)) as u32);
__init[39] = (((128263 as i32)) as u32);
__init[40] = (((128265 as i32)) as u32);
__init[41] = (((128267 as i32)) as u32);
__init[42] = (((128768 as i32)) as u32);
__init[43] = (((128769 as i32)) as u32);
__init[44] = (((128772 as i32)) as u32);
__init[45] = (((128774 as i32)) as u32);
__init[46] = (((128776 as i32)) as u32);
__init[47] = (((128777 as i32)) as u32);
__init[48] = (((128780 as i32)) as u32);
__init[49] = (((128781 as i32)) as u32);
__init[50] = (((128784 as i32)) as u32);
__init[51] = (((128785 as i32)) as u32);
__init[52] = (((128787 as i32)) as u32);
__init[53] = (((128790 as i32)) as u32);
__init[54] = (((128792 as i32)) as u32);
__init[55] = (((128797 as i32)) as u32);
__init[56] = (((128800 as i32)) as u32);
__init[57] = (((128805 as i32)) as u32);
__init[58] = (((128809 as i32)) as u32);
__init[59] = (((128809 as i32)) as u32);
__init[60] = (((128816 as i32)) as u32);
__init[61] = (((128839 as i32)) as u32);
__init[62] = (((128848 as i32)) as u32);
__init[63] = (((128858 as i32)) as u32);
__init[64] = (((128860 as i32)) as u32);
__init[65] = (((128860 as i32)) as u32);
__init[66] = (((128896 as i32)) as u32);
__init[67] = (((128897 as i32)) as u32);
__init[68] = (((128900 as i32)) as u32);
__init[69] = (((128907 as i32)) as u32);
__init[70] = (((128912 as i32)) as u32);
__init[71] = (((128919 as i32)) as u32);
__init[72] = (((128928 as i32)) as u32);
__init[73] = (((128935 as i32)) as u32);
__init[74] = (((128944 as i32)) as u32);
__init[75] = (((128951 as i32)) as u32);
__init[76] = (((128992 as i32)) as u32);
__init[77] = (((128993 as i32)) as u32);
__init[78] = (((128996 as i32)) as u32);
__init[79] = (((128997 as i32)) as u32);
__init[80] = (((129000 as i32)) as u32);
__init[81] = (((129001 as i32)) as u32);
__init[82] = (((129004 as i32)) as u32);
__init[83] = (((129005 as i32)) as u32);
__init[84] = (((129024 as i32)) as u32);
__init[85] = (((129028 as i32)) as u32);
__init[86] = (((129031 as i32)) as u32);
__init[87] = (((129032 as i32)) as u32);
__init[88] = (((129035 as i32)) as u32);
__init[89] = (((129036 as i32)) as u32);
__init[90] = (((129039 as i32)) as u32);
__init[91] = (((129039 as i32)) as u32);
__init[92] = (((129041 as i32)) as u32);
__init[93] = (((129041 as i32)) as u32);
__init[94] = (((129043 as i32)) as u32);
__init[95] = (((129047 as i32)) as u32);
__init[96] = (((129049 as i32)) as u32);
__init[97] = (((129052 as i32)) as u32);
__init[98] = (((129060 as i32)) as u32);
__init[99] = (((129072 as i32)) as u32);
__init[100] = (((129088 as i32)) as u32);
__init[101] = (((129090 as i32)) as u32);
__init[102] = (((129096 as i32)) as u32);
__init[103] = (((129096 as i32)) as u32);
__init[104] = (((129100 as i32)) as u32);
__init[105] = (((129100 as i32)) as u32);
__init[106] = (((129104 as i32)) as u32);
__init[107] = (((129104 as i32)) as u32);
__init[108] = (((129112 as i32)) as u32);
__init[109] = (((129113 as i32)) as u32);
__init[110] = (((129128 as i32)) as u32);
__init[111] = (((129129 as i32)) as u32);
__init[112] = (((129144 as i32)) as u32);
__init[113] = (((129155 as i32)) as u32);
__init[114] = (((129328 as i32)) as u32);
__init[115] = (((129329 as i32)) as u32);
__init[116] = (((129332 as i32)) as u32);
__init[117] = (((129333 as i32)) as u32);
__init[118] = (((129336 as i32)) as u32);
__init[119] = (((129337 as i32)) as u32);
__init[120] = (((129340 as i32)) as u32);
__init[121] = (((129341 as i32)) as u32);
__init[122] = (((129344 as i32)) as u32);
__init[123] = (((129345 as i32)) as u32);
__init[124] = (((129347 as i32)) as u32);
__init[125] = (((129347 as i32)) as u32);
__init[126] = (((129352 as i32)) as u32);
__init[127] = (((129354 as i32)) as u32);
__init[128] = (((129359 as i32)) as u32);
__init[129] = (((129361 as i32)) as u32);
__init[130] = (((129364 as i32)) as u32);
__init[131] = (((129365 as i32)) as u32);
__init[132] = (((129373 as i32)) as u32);
__init[133] = (((129373 as i32)) as u32);
__init[134] = (((129378 as i32)) as u32);
__init[135] = (((129387 as i32)) as u32);
__init[136] = (((129392 as i32)) as u32);
__init[137] = (((129392 as i32)) as u32);
__init[138] = (((129404 as i32)) as u32);
__init[139] = (((129406 as i32)) as u32);
__init[140] = (((129408 as i32)) as u32);
__init[141] = (((129409 as i32)) as u32);
__init[142] = (((129412 as i32)) as u32);
__init[143] = (((129414 as i32)) as u32);
__init[144] = (((129426 as i32)) as u32);
__init[145] = (((129427 as i32)) as u32);
__init[146] = (((129430 as i32)) as u32);
__init[147] = (((129438 as i32)) as u32);
__init[148] = (((129472 as i32)) as u32);
__init[149] = (((129487 as i32)) as u32);
__init[150] = (((129520 as i32)) as u32);
__init[151] = (((129521 as i32)) as u32);
__init[152] = (((129528 as i32)) as u32);
__init[153] = (((129530 as i32)) as u32);
__init[154] = (((129532 as i32)) as u32);
__init[155] = (((129532 as i32)) as u32);
__init[156] = (((129536 as i32)) as u32);
__init[157] = (((129539 as i32)) as u32);
__init[158] = (((130048 as i32)) as u32);
__init[159] = (((130049 as i32)) as u32);
__init[160] = (((130052 as i32)) as u32);
__init[161] = (((130055 as i32)) as u32);
__init[162] = (((130064 as i32)) as u32);
__init[163] = (((130064 as i32)) as u32);
__init[164] = (((130068 as i32)) as u32);
__init[165] = (((130068 as i32)) as u32);
__init[166] = (((130072 as i32)) as u32);
__init[167] = (((130073 as i32)) as u32);
__init[168] = (((130080 as i32)) as u32);
__init[169] = (((130080 as i32)) as u32);
__init[170] = (((130084 as i32)) as u32);
__init[171] = (((130086 as i32)) as u32);
__init[172] = (((130096 as i32)) as u32);
__init[173] = (((130099 as i32)) as u32);
__init[174] = (((130104 as i32)) as u32);
__init[175] = (((130107 as i32)) as u32);
__init[176] = (((130112 as i32)) as u32);
__init[177] = (((130121 as i32)) as u32);
__init[178] = (((130128 as i32)) as u32);
__init[179] = (((130137 as i32)) as u32);
__init[180] = (((130144 as i32)) as u32);
__init[181] = (((130175 as i32)) as u32);
__init[182] = (((130208 as i32)) as u32);
__init[183] = (((130287 as i32)) as u32);
__init[184] = (((131072 as i32)) as u32);
__init[185] = (((131079 as i32)) as u32);
__init[186] = (((131088 as i32)) as u32);
__init[187] = (((131093 as i32)) as u32);
__init[188] = (((131096 as i32)) as u32);
__init[189] = (((131098 as i32)) as u32);
__init[190] = (((131100 as i32)) as u32);
__init[191] = (((131101 as i32)) as u32);
__init[192] = (((131104 as i32)) as u32);
__init[193] = (((131105 as i32)) as u32);
__init[194] = (((131108 as i32)) as u32);
__init[195] = (((131109 as i32)) as u32);
__init[196] = (((131114 as i32)) as u32);
__init[197] = (((131116 as i32)) as u32);
__init[198] = (((131120 as i32)) as u32);
__init[199] = (((131121 as i32)) as u32);
__init[200] = (((131124 as i32)) as u32);
__init[201] = (((131126 as i32)) as u32);
__init[202] = (((131200 as i32)) as u32);
__init[203] = (((131207 as i32)) as u32);
__init[204] = (((131840 as i32)) as u32);
__init[205] = (((131841 as i32)) as u32);
__init[206] = (((131844 as i32)) as u32);
__init[207] = (((131845 as i32)) as u32);
__init[208] = (((131848 as i32)) as u32);
__init[209] = (((131852 as i32)) as u32);
__init[210] = (((131856 as i32)) as u32);
__init[211] = (((131860 as i32)) as u32);
__init[212] = (((131864 as i32)) as u32);
__init[213] = (((131866 as i32)) as u32);
__init[214] = (((131872 as i32)) as u32);
__init[215] = (((131874 as i32)) as u32);
__init[216] = (((131876 as i32)) as u32);
__init[217] = (((131878 as i32)) as u32);
__init[218] = (((131880 as i32)) as u32);
__init[219] = (((131882 as i32)) as u32);
__init[220] = (((131888 as i32)) as u32);
__init[221] = (((131891 as i32)) as u32);
__init[222] = (((131896 as i32)) as u32);
__init[223] = (((131896 as i32)) as u32);
__init[224] = (((131904 as i32)) as u32);
__init[225] = (((131920 as i32)) as u32);
__init[226] = (((131924 as i32)) as u32);
__init[227] = (((131931 as i32)) as u32);
__init[228] = (((131936 as i32)) as u32);
__init[229] = (((131943 as i32)) as u32);
__init[230] = (((131952 as i32)) as u32);
__init[231] = (((131959 as i32)) as u32);
__init[232] = (((145409 as i32)) as u32);
__init[233] = (((145409 as i32)) as u32);
__init[234] = (((145411 as i32)) as u32);
__init[235] = (((145411 as i32)) as u32);
__init[236] = (((145413 as i32)) as u32);
__init[237] = (((145413 as i32)) as u32);
__init[238] = (((145415 as i32)) as u32);
__init[239] = (((145415 as i32)) as u32);
__init[240] = (((145417 as i32)) as u32);
__init[241] = (((145417 as i32)) as u32);
__init[242] = (((145419 as i32)) as u32);
__init[243] = (((145419 as i32)) as u32);
__init[244] = (((145421 as i32)) as u32);
__init[245] = (((145421 as i32)) as u32);
__init[246] = (((145423 as i32)) as u32);
__init[247] = (((145423 as i32)) as u32);
__init[248] = (((145425 as i32)) as u32);
__init[249] = (((145425 as i32)) as u32);
__init[250] = (((145427 as i32)) as u32);
__init[251] = (((145427 as i32)) as u32);
__init[252] = (((145429 as i32)) as u32);
__init[253] = (((145429 as i32)) as u32);
__init[254] = (((145431 as i32)) as u32);
__init[255] = (((145431 as i32)) as u32);
__init[256] = (((145433 as i32)) as u32);
__init[257] = (((145433 as i32)) as u32);
__init[258] = (((145435 as i32)) as u32);
__init[259] = (((145435 as i32)) as u32);
__init[260] = (((145437 as i32)) as u32);
__init[261] = (((145437 as i32)) as u32);
__init[262] = (((145439 as i32)) as u32);
__init[263] = (((145440 as i32)) as u32);
__init[264] = (((145442 as i32)) as u32);
__init[265] = (((145442 as i32)) as u32);
__init[266] = (((145444 as i32)) as u32);
__init[267] = (((145444 as i32)) as u32);
__init[268] = (((145446 as i32)) as u32);
__init[269] = (((145446 as i32)) as u32);
__init[270] = (((145448 as i32)) as u32);
__init[271] = (((145448 as i32)) as u32);
__init[272] = (((145450 as i32)) as u32);
__init[273] = (((145450 as i32)) as u32);
__init[274] = (((145452 as i32)) as u32);
__init[275] = (((145452 as i32)) as u32);
__init[276] = (((145454 as i32)) as u32);
__init[277] = (((145454 as i32)) as u32);
__init[278] = (((145456 as i32)) as u32);
__init[279] = (((145456 as i32)) as u32);
__init[280] = (((145458 as i32)) as u32);
__init[281] = (((145458 as i32)) as u32);
__init[282] = (((145460 as i32)) as u32);
__init[283] = (((145460 as i32)) as u32);
__init[284] = (((145462 as i32)) as u32);
__init[285] = (((145462 as i32)) as u32);
__init[286] = (((145464 as i32)) as u32);
__init[287] = (((145464 as i32)) as u32);
__init[288] = (((145466 as i32)) as u32);
__init[289] = (((145466 as i32)) as u32);
__init[290] = (((145468 as i32)) as u32);
__init[291] = (((145468 as i32)) as u32);
__init[292] = (((145470 as i32)) as u32);
__init[293] = (((145470 as i32)) as u32);
__init[294] = (((145472 as i32)) as u32);
__init[295] = (((145479 as i32)) as u32);
__init[296] = (((146176 as i32)) as u32);
__init[297] = (((146177 as i32)) as u32);
__init[298] = (((146179 as i32)) as u32);
__init[299] = (((146179 as i32)) as u32);
__init[300] = (((146181 as i32)) as u32);
__init[301] = (((146190 as i32)) as u32);
__init[302] = (((146192 as i32)) as u32);
__init[303] = (((146195 as i32)) as u32);
__init[304] = (((146197 as i32)) as u32);
__init[305] = (((146198 as i32)) as u32);
__init[306] = (((146216 as i32)) as u32);
__init[307] = (((146216 as i32)) as u32);
__init[308] = (((146224 as i32)) as u32);
__init[309] = (((146224 as i32)) as u32);
__init[310] = (!((0 as u32)));
__init[311] = (!((0 as u32)));
__init } };
    pub static mut gen8_3_0_gmu_gx_regs: [gen8_reg_list; 2] = unsafe { { let mut __init: [gen8_reg_list; 2] = core::mem::zeroed();
__init[0].slice_region = (0 as u32);
__init[0].regs = (((&raw const (gen8_3_0_gmugx_registers))) as *const u32);
__init[1].slice_region = (((1 as i32)) as u32);
__init[1].regs = (((&raw const (gen8_3_0_gmugx_slice_registers))) as *const u32);
__init } };
    pub static gen8_3_0_gmugx_registers: [u32; 36] = unsafe { { let mut __init: [u32; 36] = core::mem::zeroed();
__init[0] = (((56320 as i32)) as u32);
__init[1] = (((56333 as i32)) as u32);
__init[2] = (((56336 as i32)) as u32);
__init[3] = (((56337 as i32)) as u32);
__init[4] = (((56339 as i32)) as u32);
__init[5] = (((56341 as i32)) as u32);
__init[6] = (((56344 as i32)) as u32);
__init[7] = (((56346 as i32)) as u32);
__init[8] = (((56348 as i32)) as u32);
__init[9] = (((56355 as i32)) as u32);
__init[10] = (((56358 as i32)) as u32);
__init[11] = (((56363 as i32)) as u32);
__init[12] = (((56366 as i32)) as u32);
__init[13] = (((56367 as i32)) as u32);
__init[14] = (((56384 as i32)) as u32);
__init[15] = (((56386 as i32)) as u32);
__init[16] = (((56416 as i32)) as u32);
__init[17] = (((56447 as i32)) as u32);
__init[18] = (((56456 as i32)) as u32);
__init[19] = (((56464 as i32)) as u32);
__init[20] = (((56472 as i32)) as u32);
__init[21] = (((56473 as i32)) as u32);
__init[22] = (((56480 as i32)) as u32);
__init[23] = (((56511 as i32)) as u32);
__init[24] = (((56520 as i32)) as u32);
__init[25] = (((56528 as i32)) as u32);
__init[26] = (((56536 as i32)) as u32);
__init[27] = (((56537 as i32)) as u32);
__init[28] = (((56544 as i32)) as u32);
__init[29] = (((56575 as i32)) as u32);
__init[30] = (((56584 as i32)) as u32);
__init[31] = (((56592 as i32)) as u32);
__init[32] = (((56600 as i32)) as u32);
__init[33] = (((56601 as i32)) as u32);
__init[34] = (!((0 as u32)));
__init[35] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_gmugx_slice_registers: [u32; 40] = unsafe { { let mut __init: [u32; 40] = core::mem::zeroed();
__init[0] = (((58368 as i32)) as u32);
__init[1] = (((58369 as i32)) as u32);
__init[2] = (((58372 as i32)) as u32);
__init[3] = (((58372 as i32)) as u32);
__init[4] = (((58374 as i32)) as u32);
__init[5] = (((58376 as i32)) as u32);
__init[6] = (((58378 as i32)) as u32);
__init[7] = (((58378 as i32)) as u32);
__init[8] = (((58382 as i32)) as u32);
__init[9] = (((58415 as i32)) as u32);
__init[10] = (((58424 as i32)) as u32);
__init[11] = (((58432 as i32)) as u32);
__init[12] = (((58440 as i32)) as u32);
__init[13] = (((58441 as i32)) as u32);
__init[14] = (((58512 as i32)) as u32);
__init[15] = (((58543 as i32)) as u32);
__init[16] = (((58552 as i32)) as u32);
__init[17] = (((58560 as i32)) as u32);
__init[18] = (((58568 as i32)) as u32);
__init[19] = (((58569 as i32)) as u32);
__init[20] = (((58576 as i32)) as u32);
__init[21] = (((58607 as i32)) as u32);
__init[22] = (((58616 as i32)) as u32);
__init[23] = (((58624 as i32)) as u32);
__init[24] = (((58632 as i32)) as u32);
__init[25] = (((58633 as i32)) as u32);
__init[26] = (((58640 as i32)) as u32);
__init[27] = (((58671 as i32)) as u32);
__init[28] = (((58680 as i32)) as u32);
__init[29] = (((58688 as i32)) as u32);
__init[30] = (((58696 as i32)) as u32);
__init[31] = (((58697 as i32)) as u32);
__init[32] = (((58768 as i32)) as u32);
__init[33] = (((58799 as i32)) as u32);
__init[34] = (((58808 as i32)) as u32);
__init[35] = (((58816 as i32)) as u32);
__init[36] = (((58824 as i32)) as u32);
__init[37] = (((58825 as i32)) as u32);
__init[38] = (!((0 as u32)));
__init[39] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_rscc_rsc_registers: [u32; 200] = unsafe { { let mut __init: [u32; 200] = core::mem::zeroed();
__init[0] = (((81920 as i32)) as u32);
__init[1] = (((81972 as i32)) as u32);
__init[2] = (((81974 as i32)) as u32);
__init[3] = (((81974 as i32)) as u32);
__init[4] = (((81984 as i32)) as u32);
__init[5] = (((81986 as i32)) as u32);
__init[6] = (((81988 as i32)) as u32);
__init[7] = (((81989 as i32)) as u32);
__init[8] = (((81991 as i32)) as u32);
__init[9] = (((81991 as i32)) as u32);
__init[10] = (((82048 as i32)) as u32);
__init[11] = (((82052 as i32)) as u32);
__init[12] = (((82057 as i32)) as u32);
__init[13] = (((82060 as i32)) as u32);
__init[14] = (((82065 as i32)) as u32);
__init[15] = (((82068 as i32)) as u32);
__init[16] = (((82073 as i32)) as u32);
__init[17] = (((82076 as i32)) as u32);
__init[18] = (((82081 as i32)) as u32);
__init[19] = (((82084 as i32)) as u32);
__init[20] = (((82089 as i32)) as u32);
__init[21] = (((82092 as i32)) as u32);
__init[22] = (((82176 as i32)) as u32);
__init[23] = (((82180 as i32)) as u32);
__init[24] = (((82196 as i32)) as u32);
__init[25] = (((82201 as i32)) as u32);
__init[26] = (((82212 as i32)) as u32);
__init[27] = (((82226 as i32)) as u32);
__init[28] = (((82260 as i32)) as u32);
__init[29] = (((82283 as i32)) as u32);
__init[30] = (((82752 as i32)) as u32);
__init[31] = (((82753 as i32)) as u32);
__init[32] = (((82756 as i32)) as u32);
__init[33] = (((82756 as i32)) as u32);
__init[34] = (((82758 as i32)) as u32);
__init[35] = (((82812 as i32)) as u32);
__init[36] = (((82928 as i32)) as u32);
__init[37] = (((82936 as i32)) as u32);
__init[38] = (((82938 as i32)) as u32);
__init[39] = (((82942 as i32)) as u32);
__init[40] = (((82944 as i32)) as u32);
__init[41] = (((82948 as i32)) as u32);
__init[42] = (((82950 as i32)) as u32);
__init[43] = (((82954 as i32)) as u32);
__init[44] = (((82956 as i32)) as u32);
__init[45] = (((82960 as i32)) as u32);
__init[46] = (((82962 as i32)) as u32);
__init[47] = (((82966 as i32)) as u32);
__init[48] = (((82968 as i32)) as u32);
__init[49] = (((82972 as i32)) as u32);
__init[50] = (((82974 as i32)) as u32);
__init[51] = (((82978 as i32)) as u32);
__init[52] = (((82980 as i32)) as u32);
__init[53] = (((82980 as i32)) as u32);
__init[54] = (((83096 as i32)) as u32);
__init[55] = (((83104 as i32)) as u32);
__init[56] = (((83106 as i32)) as u32);
__init[57] = (((83110 as i32)) as u32);
__init[58] = (((83112 as i32)) as u32);
__init[59] = (((83116 as i32)) as u32);
__init[60] = (((83118 as i32)) as u32);
__init[61] = (((83122 as i32)) as u32);
__init[62] = (((83124 as i32)) as u32);
__init[63] = (((83128 as i32)) as u32);
__init[64] = (((83130 as i32)) as u32);
__init[65] = (((83134 as i32)) as u32);
__init[66] = (((83136 as i32)) as u32);
__init[67] = (((83140 as i32)) as u32);
__init[68] = (((83142 as i32)) as u32);
__init[69] = (((83146 as i32)) as u32);
__init[70] = (((83148 as i32)) as u32);
__init[71] = (((83148 as i32)) as u32);
__init[72] = (((83264 as i32)) as u32);
__init[73] = (((83272 as i32)) as u32);
__init[74] = (((83274 as i32)) as u32);
__init[75] = (((83278 as i32)) as u32);
__init[76] = (((83280 as i32)) as u32);
__init[77] = (((83284 as i32)) as u32);
__init[78] = (((83286 as i32)) as u32);
__init[79] = (((83290 as i32)) as u32);
__init[80] = (((83292 as i32)) as u32);
__init[81] = (((83296 as i32)) as u32);
__init[82] = (((83298 as i32)) as u32);
__init[83] = (((83302 as i32)) as u32);
__init[84] = (((83304 as i32)) as u32);
__init[85] = (((83308 as i32)) as u32);
__init[86] = (((83310 as i32)) as u32);
__init[87] = (((83314 as i32)) as u32);
__init[88] = (((83316 as i32)) as u32);
__init[89] = (((83316 as i32)) as u32);
__init[90] = (((83432 as i32)) as u32);
__init[91] = (((83440 as i32)) as u32);
__init[92] = (((83442 as i32)) as u32);
__init[93] = (((83446 as i32)) as u32);
__init[94] = (((83448 as i32)) as u32);
__init[95] = (((83452 as i32)) as u32);
__init[96] = (((83454 as i32)) as u32);
__init[97] = (((83458 as i32)) as u32);
__init[98] = (((83460 as i32)) as u32);
__init[99] = (((83464 as i32)) as u32);
__init[100] = (((83466 as i32)) as u32);
__init[101] = (((83470 as i32)) as u32);
__init[102] = (((83472 as i32)) as u32);
__init[103] = (((83476 as i32)) as u32);
__init[104] = (((83478 as i32)) as u32);
__init[105] = (((83482 as i32)) as u32);
__init[106] = (((83484 as i32)) as u32);
__init[107] = (((83484 as i32)) as u32);
__init[108] = (((83600 as i32)) as u32);
__init[109] = (((83608 as i32)) as u32);
__init[110] = (((83610 as i32)) as u32);
__init[111] = (((83614 as i32)) as u32);
__init[112] = (((83616 as i32)) as u32);
__init[113] = (((83620 as i32)) as u32);
__init[114] = (((83622 as i32)) as u32);
__init[115] = (((83626 as i32)) as u32);
__init[116] = (((83628 as i32)) as u32);
__init[117] = (((83632 as i32)) as u32);
__init[118] = (((83634 as i32)) as u32);
__init[119] = (((83638 as i32)) as u32);
__init[120] = (((83640 as i32)) as u32);
__init[121] = (((83644 as i32)) as u32);
__init[122] = (((83646 as i32)) as u32);
__init[123] = (((83650 as i32)) as u32);
__init[124] = (((83652 as i32)) as u32);
__init[125] = (((83652 as i32)) as u32);
__init[126] = (((83768 as i32)) as u32);
__init[127] = (((83776 as i32)) as u32);
__init[128] = (((83778 as i32)) as u32);
__init[129] = (((83782 as i32)) as u32);
__init[130] = (((83784 as i32)) as u32);
__init[131] = (((83788 as i32)) as u32);
__init[132] = (((83790 as i32)) as u32);
__init[133] = (((83794 as i32)) as u32);
__init[134] = (((83796 as i32)) as u32);
__init[135] = (((83800 as i32)) as u32);
__init[136] = (((83802 as i32)) as u32);
__init[137] = (((83806 as i32)) as u32);
__init[138] = (((83808 as i32)) as u32);
__init[139] = (((83812 as i32)) as u32);
__init[140] = (((83814 as i32)) as u32);
__init[141] = (((83818 as i32)) as u32);
__init[142] = (((83820 as i32)) as u32);
__init[143] = (((83820 as i32)) as u32);
__init[144] = (((83936 as i32)) as u32);
__init[145] = (((83944 as i32)) as u32);
__init[146] = (((83946 as i32)) as u32);
__init[147] = (((83950 as i32)) as u32);
__init[148] = (((83952 as i32)) as u32);
__init[149] = (((83956 as i32)) as u32);
__init[150] = (((83958 as i32)) as u32);
__init[151] = (((83962 as i32)) as u32);
__init[152] = (((83964 as i32)) as u32);
__init[153] = (((83968 as i32)) as u32);
__init[154] = (((83970 as i32)) as u32);
__init[155] = (((83974 as i32)) as u32);
__init[156] = (((83976 as i32)) as u32);
__init[157] = (((83980 as i32)) as u32);
__init[158] = (((83982 as i32)) as u32);
__init[159] = (((83986 as i32)) as u32);
__init[160] = (((83988 as i32)) as u32);
__init[161] = (((83988 as i32)) as u32);
__init[162] = (((84104 as i32)) as u32);
__init[163] = (((84112 as i32)) as u32);
__init[164] = (((84114 as i32)) as u32);
__init[165] = (((84118 as i32)) as u32);
__init[166] = (((84120 as i32)) as u32);
__init[167] = (((84124 as i32)) as u32);
__init[168] = (((84126 as i32)) as u32);
__init[169] = (((84130 as i32)) as u32);
__init[170] = (((84132 as i32)) as u32);
__init[171] = (((84136 as i32)) as u32);
__init[172] = (((84138 as i32)) as u32);
__init[173] = (((84142 as i32)) as u32);
__init[174] = (((84144 as i32)) as u32);
__init[175] = (((84148 as i32)) as u32);
__init[176] = (((84150 as i32)) as u32);
__init[177] = (((84154 as i32)) as u32);
__init[178] = (((84156 as i32)) as u32);
__init[179] = (((84156 as i32)) as u32);
__init[180] = (((84272 as i32)) as u32);
__init[181] = (((84280 as i32)) as u32);
__init[182] = (((84282 as i32)) as u32);
__init[183] = (((84286 as i32)) as u32);
__init[184] = (((84288 as i32)) as u32);
__init[185] = (((84292 as i32)) as u32);
__init[186] = (((84294 as i32)) as u32);
__init[187] = (((84298 as i32)) as u32);
__init[188] = (((84300 as i32)) as u32);
__init[189] = (((84304 as i32)) as u32);
__init[190] = (((84306 as i32)) as u32);
__init[191] = (((84310 as i32)) as u32);
__init[192] = (((84312 as i32)) as u32);
__init[193] = (((84316 as i32)) as u32);
__init[194] = (((84318 as i32)) as u32);
__init[195] = (((84322 as i32)) as u32);
__init[196] = (((84324 as i32)) as u32);
__init[197] = (((84324 as i32)) as u32);
__init[198] = (!((0 as u32)));
__init[199] = (!((0 as u32)));
__init } };
    pub static mut gen8_3_0_shader_blocks: [gen8_shader_block; 96] = unsafe { { let mut __init: [gen8_shader_block; 96] = core::mem::zeroed();
__init[0].statetype = (((9 as i32)) as u32);
__init[0].size = (((512 as i32)) as u32);
__init[0].num_sps = (((1 as i32)) as u32);
__init[0].num_usptps = (((1 as i32)) as u32);
__init[0].pipeid = (((1 as i32)) as u32);
__init[0].location = (((3 as i32)) as u32);
__init[0].slice_region = (((1 as i32)) as u32);
__init[0].num_ctx = (((1 as i32)) as u32);
__init[1].statetype = (((10 as i32)) as u32);
__init[1].size = (((128 as i32)) as u32);
__init[1].num_sps = (((1 as i32)) as u32);
__init[1].num_usptps = (((1 as i32)) as u32);
__init[1].pipeid = (((1 as i32)) as u32);
__init[1].location = (((3 as i32)) as u32);
__init[1].slice_region = (((1 as i32)) as u32);
__init[1].num_ctx = (((1 as i32)) as u32);
__init[2].statetype = (((11 as i32)) as u32);
__init[2].size = (((128 as i32)) as u32);
__init[2].num_sps = (((1 as i32)) as u32);
__init[2].num_usptps = (((1 as i32)) as u32);
__init[2].pipeid = (((1 as i32)) as u32);
__init[2].location = (((3 as i32)) as u32);
__init[2].slice_region = (((1 as i32)) as u32);
__init[2].num_ctx = (((1 as i32)) as u32);
__init[3].statetype = (((31 as i32)) as u32);
__init[3].size = (((2048 as i32)) as u32);
__init[3].num_sps = (((1 as i32)) as u32);
__init[3].num_usptps = (((1 as i32)) as u32);
__init[3].pipeid = (((1 as i32)) as u32);
__init[3].location = (((3 as i32)) as u32);
__init[3].slice_region = (((1 as i32)) as u32);
__init[3].num_ctx = (((1 as i32)) as u32);
__init[4].statetype = (((39 as i32)) as u32);
__init[4].size = (((2048 as i32)) as u32);
__init[4].num_sps = (((1 as i32)) as u32);
__init[4].num_usptps = (((1 as i32)) as u32);
__init[4].pipeid = (((1 as i32)) as u32);
__init[4].location = (((3 as i32)) as u32);
__init[4].slice_region = (((1 as i32)) as u32);
__init[4].num_ctx = (((1 as i32)) as u32);
__init[5].statetype = (((40 as i32)) as u32);
__init[5].size = (((2048 as i32)) as u32);
__init[5].num_sps = (((1 as i32)) as u32);
__init[5].num_usptps = (((1 as i32)) as u32);
__init[5].pipeid = (((1 as i32)) as u32);
__init[5].location = (((3 as i32)) as u32);
__init[5].slice_region = (((1 as i32)) as u32);
__init[5].num_ctx = (((1 as i32)) as u32);
__init[6].statetype = (((41 as i32)) as u32);
__init[6].size = (((2048 as i32)) as u32);
__init[6].num_sps = (((1 as i32)) as u32);
__init[6].num_usptps = (((1 as i32)) as u32);
__init[6].pipeid = (((1 as i32)) as u32);
__init[6].location = (((3 as i32)) as u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].num_ctx = (((1 as i32)) as u32);
__init[7].statetype = (((42 as i32)) as u32);
__init[7].size = (((2048 as i32)) as u32);
__init[7].num_sps = (((1 as i32)) as u32);
__init[7].num_usptps = (((1 as i32)) as u32);
__init[7].pipeid = (((1 as i32)) as u32);
__init[7].location = (((3 as i32)) as u32);
__init[7].slice_region = (((1 as i32)) as u32);
__init[7].num_ctx = (((1 as i32)) as u32);
__init[8].statetype = (((43 as i32)) as u32);
__init[8].size = (((2048 as i32)) as u32);
__init[8].num_sps = (((1 as i32)) as u32);
__init[8].num_usptps = (((1 as i32)) as u32);
__init[8].pipeid = (((1 as i32)) as u32);
__init[8].location = (((3 as i32)) as u32);
__init[8].slice_region = (((1 as i32)) as u32);
__init[8].num_ctx = (((1 as i32)) as u32);
__init[9].statetype = (((44 as i32)) as u32);
__init[9].size = (((2048 as i32)) as u32);
__init[9].num_sps = (((1 as i32)) as u32);
__init[9].num_usptps = (((1 as i32)) as u32);
__init[9].pipeid = (((1 as i32)) as u32);
__init[9].location = (((3 as i32)) as u32);
__init[9].slice_region = (((1 as i32)) as u32);
__init[9].num_ctx = (((1 as i32)) as u32);
__init[10].statetype = (((45 as i32)) as u32);
__init[10].size = (((2048 as i32)) as u32);
__init[10].num_sps = (((1 as i32)) as u32);
__init[10].num_usptps = (((1 as i32)) as u32);
__init[10].pipeid = (((1 as i32)) as u32);
__init[10].location = (((3 as i32)) as u32);
__init[10].slice_region = (((1 as i32)) as u32);
__init[10].num_ctx = (((1 as i32)) as u32);
__init[11].statetype = (((46 as i32)) as u32);
__init[11].size = (((2048 as i32)) as u32);
__init[11].num_sps = (((1 as i32)) as u32);
__init[11].num_usptps = (((1 as i32)) as u32);
__init[11].pipeid = (((1 as i32)) as u32);
__init[11].location = (((3 as i32)) as u32);
__init[11].slice_region = (((1 as i32)) as u32);
__init[11].num_ctx = (((1 as i32)) as u32);
__init[12].statetype = (((47 as i32)) as u32);
__init[12].size = (((2048 as i32)) as u32);
__init[12].num_sps = (((1 as i32)) as u32);
__init[12].num_usptps = (((1 as i32)) as u32);
__init[12].pipeid = (((1 as i32)) as u32);
__init[12].location = (((3 as i32)) as u32);
__init[12].slice_region = (((1 as i32)) as u32);
__init[12].num_ctx = (((1 as i32)) as u32);
__init[13].statetype = (((48 as i32)) as u32);
__init[13].size = (((2048 as i32)) as u32);
__init[13].num_sps = (((1 as i32)) as u32);
__init[13].num_usptps = (((1 as i32)) as u32);
__init[13].pipeid = (((1 as i32)) as u32);
__init[13].location = (((3 as i32)) as u32);
__init[13].slice_region = (((1 as i32)) as u32);
__init[13].num_ctx = (((1 as i32)) as u32);
__init[14].statetype = (((49 as i32)) as u32);
__init[14].size = (((912 as i32)) as u32);
__init[14].num_sps = (((1 as i32)) as u32);
__init[14].num_usptps = (((1 as i32)) as u32);
__init[14].pipeid = (((1 as i32)) as u32);
__init[14].location = (((3 as i32)) as u32);
__init[14].slice_region = (((1 as i32)) as u32);
__init[14].num_ctx = (((1 as i32)) as u32);
__init[15].statetype = (((50 as i32)) as u32);
__init[15].size = (((2048 as i32)) as u32);
__init[15].num_sps = (((1 as i32)) as u32);
__init[15].num_usptps = (((1 as i32)) as u32);
__init[15].pipeid = (((1 as i32)) as u32);
__init[15].location = (((3 as i32)) as u32);
__init[15].slice_region = (((1 as i32)) as u32);
__init[15].num_ctx = (((1 as i32)) as u32);
__init[16].statetype = (((51 as i32)) as u32);
__init[16].size = (((2048 as i32)) as u32);
__init[16].num_sps = (((1 as i32)) as u32);
__init[16].num_usptps = (((1 as i32)) as u32);
__init[16].pipeid = (((1 as i32)) as u32);
__init[16].location = (((3 as i32)) as u32);
__init[16].slice_region = (((1 as i32)) as u32);
__init[16].num_ctx = (((1 as i32)) as u32);
__init[17].statetype = (((52 as i32)) as u32);
__init[17].size = (((256 as i32)) as u32);
__init[17].num_sps = (((1 as i32)) as u32);
__init[17].num_usptps = (((1 as i32)) as u32);
__init[17].pipeid = (((1 as i32)) as u32);
__init[17].location = (((3 as i32)) as u32);
__init[17].slice_region = (((1 as i32)) as u32);
__init[17].num_ctx = (((1 as i32)) as u32);
__init[18].statetype = (((53 as i32)) as u32);
__init[18].size = (((2048 as i32)) as u32);
__init[18].num_sps = (((1 as i32)) as u32);
__init[18].num_usptps = (((1 as i32)) as u32);
__init[18].pipeid = (((1 as i32)) as u32);
__init[18].location = (((3 as i32)) as u32);
__init[18].slice_region = (((1 as i32)) as u32);
__init[18].num_ctx = (((1 as i32)) as u32);
__init[19].statetype = (((54 as i32)) as u32);
__init[19].size = (((128 as i32)) as u32);
__init[19].num_sps = (((1 as i32)) as u32);
__init[19].num_usptps = (((1 as i32)) as u32);
__init[19].pipeid = (((1 as i32)) as u32);
__init[19].location = (((3 as i32)) as u32);
__init[19].slice_region = (((1 as i32)) as u32);
__init[19].num_ctx = (((1 as i32)) as u32);
__init[20].statetype = (((55 as i32)) as u32);
__init[20].size = (((128 as i32)) as u32);
__init[20].num_sps = (((1 as i32)) as u32);
__init[20].num_usptps = (((1 as i32)) as u32);
__init[20].pipeid = (((1 as i32)) as u32);
__init[20].location = (((3 as i32)) as u32);
__init[20].slice_region = (((1 as i32)) as u32);
__init[20].num_ctx = (((1 as i32)) as u32);
__init[21].statetype = (((56 as i32)) as u32);
__init[21].size = (((64 as i32)) as u32);
__init[21].num_sps = (((1 as i32)) as u32);
__init[21].num_usptps = (((1 as i32)) as u32);
__init[21].pipeid = (((1 as i32)) as u32);
__init[21].location = (((3 as i32)) as u32);
__init[21].slice_region = (((1 as i32)) as u32);
__init[21].num_ctx = (((1 as i32)) as u32);
__init[22].statetype = (((57 as i32)) as u32);
__init[22].size = (((512 as i32)) as u32);
__init[22].num_sps = (((1 as i32)) as u32);
__init[22].num_usptps = (((1 as i32)) as u32);
__init[22].pipeid = (((1 as i32)) as u32);
__init[22].location = (((3 as i32)) as u32);
__init[22].slice_region = (((1 as i32)) as u32);
__init[22].num_ctx = (((1 as i32)) as u32);
__init[23].statetype = (((58 as i32)) as u32);
__init[23].size = (((128 as i32)) as u32);
__init[23].num_sps = (((1 as i32)) as u32);
__init[23].num_usptps = (((1 as i32)) as u32);
__init[23].pipeid = (((1 as i32)) as u32);
__init[23].location = (((3 as i32)) as u32);
__init[23].slice_region = (((1 as i32)) as u32);
__init[23].num_ctx = (((1 as i32)) as u32);
__init[24].statetype = (((59 as i32)) as u32);
__init[24].size = (((2048 as i32)) as u32);
__init[24].num_sps = (((1 as i32)) as u32);
__init[24].num_usptps = (((1 as i32)) as u32);
__init[24].pipeid = (((1 as i32)) as u32);
__init[24].location = (((3 as i32)) as u32);
__init[24].slice_region = (((1 as i32)) as u32);
__init[24].num_ctx = (((1 as i32)) as u32);
__init[25].statetype = (((60 as i32)) as u32);
__init[25].size = (((2048 as i32)) as u32);
__init[25].num_sps = (((1 as i32)) as u32);
__init[25].num_usptps = (((1 as i32)) as u32);
__init[25].pipeid = (((1 as i32)) as u32);
__init[25].location = (((3 as i32)) as u32);
__init[25].slice_region = (((1 as i32)) as u32);
__init[25].num_ctx = (((1 as i32)) as u32);
__init[26].statetype = (((61 as i32)) as u32);
__init[26].size = (((2048 as i32)) as u32);
__init[26].num_sps = (((1 as i32)) as u32);
__init[26].num_usptps = (((1 as i32)) as u32);
__init[26].pipeid = (((1 as i32)) as u32);
__init[26].location = (((3 as i32)) as u32);
__init[26].slice_region = (((1 as i32)) as u32);
__init[26].num_ctx = (((1 as i32)) as u32);
__init[27].statetype = (((62 as i32)) as u32);
__init[27].size = (((2048 as i32)) as u32);
__init[27].num_sps = (((1 as i32)) as u32);
__init[27].num_usptps = (((1 as i32)) as u32);
__init[27].pipeid = (((1 as i32)) as u32);
__init[27].location = (((3 as i32)) as u32);
__init[27].slice_region = (((1 as i32)) as u32);
__init[27].num_ctx = (((1 as i32)) as u32);
__init[28].statetype = (((63 as i32)) as u32);
__init[28].size = (((2048 as i32)) as u32);
__init[28].num_sps = (((1 as i32)) as u32);
__init[28].num_usptps = (((1 as i32)) as u32);
__init[28].pipeid = (((1 as i32)) as u32);
__init[28].location = (((3 as i32)) as u32);
__init[28].slice_region = (((1 as i32)) as u32);
__init[28].num_ctx = (((1 as i32)) as u32);
__init[29].statetype = (((64 as i32)) as u32);
__init[29].size = (((1536 as i32)) as u32);
__init[29].num_sps = (((1 as i32)) as u32);
__init[29].num_usptps = (((1 as i32)) as u32);
__init[29].pipeid = (((1 as i32)) as u32);
__init[29].location = (0 as u32);
__init[29].slice_region = (0 as u32);
__init[29].num_ctx = (((1 as i32)) as u32);
__init[30].statetype = (((64 as i32)) as u32);
__init[30].size = (((32 as i32)) as u32);
__init[30].num_sps = (((1 as i32)) as u32);
__init[30].num_usptps = (((1 as i32)) as u32);
__init[30].pipeid = (((2 as i32)) as u32);
__init[30].location = (0 as u32);
__init[30].slice_region = (0 as u32);
__init[30].num_ctx = (((1 as i32)) as u32);
__init[31].statetype = (((65 as i32)) as u32);
__init[31].size = (((160 as i32)) as u32);
__init[31].num_sps = (((1 as i32)) as u32);
__init[31].num_usptps = (((1 as i32)) as u32);
__init[31].pipeid = (((1 as i32)) as u32);
__init[31].location = (0 as u32);
__init[31].slice_region = (0 as u32);
__init[31].num_ctx = (((1 as i32)) as u32);
__init[32].statetype = (((65 as i32)) as u32);
__init[32].size = (((12 as i32)) as u32);
__init[32].num_sps = (((1 as i32)) as u32);
__init[32].num_usptps = (((1 as i32)) as u32);
__init[32].pipeid = (((2 as i32)) as u32);
__init[32].location = (0 as u32);
__init[32].slice_region = (0 as u32);
__init[32].num_ctx = (((1 as i32)) as u32);
__init[33].statetype = (((65 as i32)) as u32);
__init[33].size = (((8 as i32)) as u32);
__init[33].num_sps = (((1 as i32)) as u32);
__init[33].num_usptps = (((1 as i32)) as u32);
__init[33].pipeid = (((3 as i32)) as u32);
__init[33].location = (0 as u32);
__init[33].slice_region = (0 as u32);
__init[33].num_ctx = (((1 as i32)) as u32);
__init[34].statetype = (((66 as i32)) as u32);
__init[34].size = (((72 as i32)) as u32);
__init[34].num_sps = (((1 as i32)) as u32);
__init[34].num_usptps = (((1 as i32)) as u32);
__init[34].pipeid = (((1 as i32)) as u32);
__init[34].location = (0 as u32);
__init[34].slice_region = (0 as u32);
__init[34].num_ctx = (((1 as i32)) as u32);
__init[35].statetype = (((66 as i32)) as u32);
__init[35].size = (((72 as i32)) as u32);
__init[35].num_sps = (((1 as i32)) as u32);
__init[35].num_usptps = (((1 as i32)) as u32);
__init[35].pipeid = (((2 as i32)) as u32);
__init[35].location = (0 as u32);
__init[35].slice_region = (0 as u32);
__init[35].num_ctx = (((1 as i32)) as u32);
__init[36].statetype = (((66 as i32)) as u32);
__init[36].size = (((32 as i32)) as u32);
__init[36].num_sps = (((1 as i32)) as u32);
__init[36].num_usptps = (((1 as i32)) as u32);
__init[36].pipeid = (((3 as i32)) as u32);
__init[36].location = (0 as u32);
__init[36].slice_region = (0 as u32);
__init[36].num_ctx = (((1 as i32)) as u32);
__init[37].statetype = (((67 as i32)) as u32);
__init[37].size = (((512 as i32)) as u32);
__init[37].num_sps = (((1 as i32)) as u32);
__init[37].num_usptps = (((1 as i32)) as u32);
__init[37].pipeid = (((1 as i32)) as u32);
__init[37].location = (0 as u32);
__init[37].slice_region = (0 as u32);
__init[37].num_ctx = (((1 as i32)) as u32);
__init[38].statetype = (((68 as i32)) as u32);
__init[38].size = (((1140 as i32)) as u32);
__init[38].num_sps = (((1 as i32)) as u32);
__init[38].num_usptps = (((1 as i32)) as u32);
__init[38].pipeid = (((1 as i32)) as u32);
__init[38].location = (0 as u32);
__init[38].slice_region = (0 as u32);
__init[38].num_ctx = (((1 as i32)) as u32);
__init[39].statetype = (((69 as i32)) as u32);
__init[39].size = (((256 as i32)) as u32);
__init[39].num_sps = (((1 as i32)) as u32);
__init[39].num_usptps = (((1 as i32)) as u32);
__init[39].pipeid = (((1 as i32)) as u32);
__init[39].location = (0 as u32);
__init[39].slice_region = (0 as u32);
__init[39].num_ctx = (((1 as i32)) as u32);
__init[40].statetype = (((69 as i32)) as u32);
__init[40].size = (((256 as i32)) as u32);
__init[40].num_sps = (((1 as i32)) as u32);
__init[40].num_usptps = (((1 as i32)) as u32);
__init[40].pipeid = (((2 as i32)) as u32);
__init[40].location = (0 as u32);
__init[40].slice_region = (0 as u32);
__init[40].num_ctx = (((1 as i32)) as u32);
__init[41].statetype = (((70 as i32)) as u32);
__init[41].size = (((256 as i32)) as u32);
__init[41].num_sps = (((1 as i32)) as u32);
__init[41].num_usptps = (((1 as i32)) as u32);
__init[41].pipeid = (((1 as i32)) as u32);
__init[41].location = (0 as u32);
__init[41].slice_region = (0 as u32);
__init[41].num_ctx = (((1 as i32)) as u32);
__init[42].statetype = (((71 as i32)) as u32);
__init[42].size = (((1024 as i32)) as u32);
__init[42].num_sps = (((1 as i32)) as u32);
__init[42].num_usptps = (((1 as i32)) as u32);
__init[42].pipeid = (((1 as i32)) as u32);
__init[42].location = (0 as u32);
__init[42].slice_region = (0 as u32);
__init[42].num_ctx = (((1 as i32)) as u32);
__init[43].statetype = (((71 as i32)) as u32);
__init[43].size = (((1024 as i32)) as u32);
__init[43].num_sps = (((1 as i32)) as u32);
__init[43].num_usptps = (((1 as i32)) as u32);
__init[43].pipeid = (((2 as i32)) as u32);
__init[43].location = (0 as u32);
__init[43].slice_region = (0 as u32);
__init[43].num_ctx = (((1 as i32)) as u32);
__init[44].statetype = (((72 as i32)) as u32);
__init[44].size = (((2048 as i32)) as u32);
__init[44].num_sps = (((1 as i32)) as u32);
__init[44].num_usptps = (((1 as i32)) as u32);
__init[44].pipeid = (((1 as i32)) as u32);
__init[44].location = (0 as u32);
__init[44].slice_region = (0 as u32);
__init[44].num_ctx = (((1 as i32)) as u32);
__init[45].statetype = (((73 as i32)) as u32);
__init[45].size = (((448 as i32)) as u32);
__init[45].num_sps = (((1 as i32)) as u32);
__init[45].num_usptps = (((1 as i32)) as u32);
__init[45].pipeid = (((1 as i32)) as u32);
__init[45].location = (0 as u32);
__init[45].slice_region = (0 as u32);
__init[45].num_ctx = (((1 as i32)) as u32);
__init[46].statetype = (((73 as i32)) as u32);
__init[46].size = (((448 as i32)) as u32);
__init[46].num_sps = (((1 as i32)) as u32);
__init[46].num_usptps = (((1 as i32)) as u32);
__init[46].pipeid = (((2 as i32)) as u32);
__init[46].location = (0 as u32);
__init[46].slice_region = (0 as u32);
__init[46].num_ctx = (((1 as i32)) as u32);
__init[47].statetype = (((74 as i32)) as u32);
__init[47].size = (((768 as i32)) as u32);
__init[47].num_sps = (((1 as i32)) as u32);
__init[47].num_usptps = (((1 as i32)) as u32);
__init[47].pipeid = (((1 as i32)) as u32);
__init[47].location = (0 as u32);
__init[47].slice_region = (0 as u32);
__init[47].num_ctx = (((1 as i32)) as u32);
__init[48].statetype = (((75 as i32)) as u32);
__init[48].size = (((64 as i32)) as u32);
__init[48].num_sps = (((1 as i32)) as u32);
__init[48].num_usptps = (((1 as i32)) as u32);
__init[48].pipeid = (((1 as i32)) as u32);
__init[48].location = (0 as u32);
__init[48].slice_region = (0 as u32);
__init[48].num_ctx = (((1 as i32)) as u32);
__init[49].statetype = (((75 as i32)) as u32);
__init[49].size = (((64 as i32)) as u32);
__init[49].num_sps = (((1 as i32)) as u32);
__init[49].num_usptps = (((1 as i32)) as u32);
__init[49].pipeid = (((2 as i32)) as u32);
__init[49].location = (0 as u32);
__init[49].slice_region = (0 as u32);
__init[49].num_ctx = (((1 as i32)) as u32);
__init[50].statetype = (((76 as i32)) as u32);
__init[50].size = (((64 as i32)) as u32);
__init[50].num_sps = (((1 as i32)) as u32);
__init[50].num_usptps = (((1 as i32)) as u32);
__init[50].pipeid = (((1 as i32)) as u32);
__init[50].location = (0 as u32);
__init[50].slice_region = (0 as u32);
__init[50].num_ctx = (((1 as i32)) as u32);
__init[51].statetype = (((77 as i32)) as u32);
__init[51].size = (((16 as i32)) as u32);
__init[51].num_sps = (((1 as i32)) as u32);
__init[51].num_usptps = (((1 as i32)) as u32);
__init[51].pipeid = (((1 as i32)) as u32);
__init[51].location = (0 as u32);
__init[51].slice_region = (0 as u32);
__init[51].num_ctx = (((1 as i32)) as u32);
__init[52].statetype = (((77 as i32)) as u32);
__init[52].size = (((16 as i32)) as u32);
__init[52].num_sps = (((1 as i32)) as u32);
__init[52].num_usptps = (((1 as i32)) as u32);
__init[52].pipeid = (((2 as i32)) as u32);
__init[52].location = (0 as u32);
__init[52].slice_region = (0 as u32);
__init[52].num_ctx = (((1 as i32)) as u32);
__init[53].statetype = (((78 as i32)) as u32);
__init[53].size = (((16 as i32)) as u32);
__init[53].num_sps = (((1 as i32)) as u32);
__init[53].num_usptps = (((1 as i32)) as u32);
__init[53].pipeid = (((1 as i32)) as u32);
__init[53].location = (0 as u32);
__init[53].slice_region = (0 as u32);
__init[53].num_ctx = (((1 as i32)) as u32);
__init[54].statetype = (((79 as i32)) as u32);
__init[54].size = (((1344 as i32)) as u32);
__init[54].num_sps = (((1 as i32)) as u32);
__init[54].num_usptps = (((1 as i32)) as u32);
__init[54].pipeid = (((1 as i32)) as u32);
__init[54].location = (0 as u32);
__init[54].slice_region = (0 as u32);
__init[54].num_ctx = (((1 as i32)) as u32);
__init[55].statetype = (((79 as i32)) as u32);
__init[55].size = (((1344 as i32)) as u32);
__init[55].num_sps = (((1 as i32)) as u32);
__init[55].num_usptps = (((1 as i32)) as u32);
__init[55].pipeid = (((2 as i32)) as u32);
__init[55].location = (0 as u32);
__init[55].slice_region = (0 as u32);
__init[55].num_ctx = (((1 as i32)) as u32);
__init[56].statetype = (((80 as i32)) as u32);
__init[56].size = (((2048 as i32)) as u32);
__init[56].num_sps = (((1 as i32)) as u32);
__init[56].num_usptps = (((1 as i32)) as u32);
__init[56].pipeid = (((1 as i32)) as u32);
__init[56].location = (0 as u32);
__init[56].slice_region = (0 as u32);
__init[56].num_ctx = (((1 as i32)) as u32);
__init[57].statetype = (((80 as i32)) as u32);
__init[57].size = (((176 as i32)) as u32);
__init[57].num_sps = (((1 as i32)) as u32);
__init[57].num_usptps = (((1 as i32)) as u32);
__init[57].pipeid = (((3 as i32)) as u32);
__init[57].location = (0 as u32);
__init[57].slice_region = (0 as u32);
__init[57].num_ctx = (((1 as i32)) as u32);
__init[58].statetype = (((81 as i32)) as u32);
__init[58].size = (((2048 as i32)) as u32);
__init[58].num_sps = (((1 as i32)) as u32);
__init[58].num_usptps = (((1 as i32)) as u32);
__init[58].pipeid = (((1 as i32)) as u32);
__init[58].location = (0 as u32);
__init[58].slice_region = (0 as u32);
__init[58].num_ctx = (((1 as i32)) as u32);
__init[59].statetype = (((82 as i32)) as u32);
__init[59].size = (((2048 as i32)) as u32);
__init[59].num_sps = (((1 as i32)) as u32);
__init[59].num_usptps = (((1 as i32)) as u32);
__init[59].pipeid = (((1 as i32)) as u32);
__init[59].location = (0 as u32);
__init[59].slice_region = (0 as u32);
__init[59].num_ctx = (((1 as i32)) as u32);
__init[60].statetype = (((82 as i32)) as u32);
__init[60].size = (((2048 as i32)) as u32);
__init[60].num_sps = (((1 as i32)) as u32);
__init[60].num_usptps = (((1 as i32)) as u32);
__init[60].pipeid = (((2 as i32)) as u32);
__init[60].location = (0 as u32);
__init[60].slice_region = (0 as u32);
__init[60].num_ctx = (((1 as i32)) as u32);
__init[61].statetype = (((82 as i32)) as u32);
__init[61].size = (((512 as i32)) as u32);
__init[61].num_sps = (((1 as i32)) as u32);
__init[61].num_usptps = (((1 as i32)) as u32);
__init[61].pipeid = (((3 as i32)) as u32);
__init[61].location = (0 as u32);
__init[61].slice_region = (0 as u32);
__init[61].num_ctx = (((1 as i32)) as u32);
__init[62].statetype = (((83 as i32)) as u32);
__init[62].size = (((2048 as i32)) as u32);
__init[62].num_sps = (((1 as i32)) as u32);
__init[62].num_usptps = (((1 as i32)) as u32);
__init[62].pipeid = (((1 as i32)) as u32);
__init[62].location = (0 as u32);
__init[62].slice_region = (0 as u32);
__init[62].num_ctx = (((1 as i32)) as u32);
__init[63].statetype = (((83 as i32)) as u32);
__init[63].size = (((2048 as i32)) as u32);
__init[63].num_sps = (((1 as i32)) as u32);
__init[63].num_usptps = (((1 as i32)) as u32);
__init[63].pipeid = (((2 as i32)) as u32);
__init[63].location = (0 as u32);
__init[63].slice_region = (0 as u32);
__init[63].num_ctx = (((1 as i32)) as u32);
__init[64].statetype = (((84 as i32)) as u32);
__init[64].size = (((2048 as i32)) as u32);
__init[64].num_sps = (((1 as i32)) as u32);
__init[64].num_usptps = (((1 as i32)) as u32);
__init[64].pipeid = (((1 as i32)) as u32);
__init[64].location = (0 as u32);
__init[64].slice_region = (0 as u32);
__init[64].num_ctx = (((1 as i32)) as u32);
__init[65].statetype = (((84 as i32)) as u32);
__init[65].size = (((2048 as i32)) as u32);
__init[65].num_sps = (((1 as i32)) as u32);
__init[65].num_usptps = (((1 as i32)) as u32);
__init[65].pipeid = (((3 as i32)) as u32);
__init[65].location = (0 as u32);
__init[65].slice_region = (0 as u32);
__init[65].num_ctx = (((1 as i32)) as u32);
__init[66].statetype = (((85 as i32)) as u32);
__init[66].size = (((96 as i32)) as u32);
__init[66].num_sps = (((1 as i32)) as u32);
__init[66].num_usptps = (((1 as i32)) as u32);
__init[66].pipeid = (((1 as i32)) as u32);
__init[66].location = (0 as u32);
__init[66].slice_region = (0 as u32);
__init[66].num_ctx = (((1 as i32)) as u32);
__init[67].statetype = (((85 as i32)) as u32);
__init[67].size = (((96 as i32)) as u32);
__init[67].num_sps = (((1 as i32)) as u32);
__init[67].num_usptps = (((1 as i32)) as u32);
__init[67].pipeid = (((2 as i32)) as u32);
__init[67].location = (0 as u32);
__init[67].slice_region = (0 as u32);
__init[67].num_ctx = (((1 as i32)) as u32);
__init[68].statetype = (((86 as i32)) as u32);
__init[68].size = (((1536 as i32)) as u32);
__init[68].num_sps = (((1 as i32)) as u32);
__init[68].num_usptps = (((1 as i32)) as u32);
__init[68].pipeid = (((1 as i32)) as u32);
__init[68].location = (0 as u32);
__init[68].slice_region = (0 as u32);
__init[68].num_ctx = (((1 as i32)) as u32);
__init[69].statetype = (((86 as i32)) as u32);
__init[69].size = (((18 as i32)) as u32);
__init[69].num_sps = (((1 as i32)) as u32);
__init[69].num_usptps = (((1 as i32)) as u32);
__init[69].pipeid = (((3 as i32)) as u32);
__init[69].location = (0 as u32);
__init[69].slice_region = (0 as u32);
__init[69].num_ctx = (((1 as i32)) as u32);
__init[70].statetype = (((87 as i32)) as u32);
__init[70].size = (((64 as i32)) as u32);
__init[70].num_sps = (((1 as i32)) as u32);
__init[70].num_usptps = (((1 as i32)) as u32);
__init[70].pipeid = (((1 as i32)) as u32);
__init[70].location = (0 as u32);
__init[70].slice_region = (0 as u32);
__init[70].num_ctx = (((1 as i32)) as u32);
__init[71].statetype = (((87 as i32)) as u32);
__init[71].size = (((16 as i32)) as u32);
__init[71].num_sps = (((1 as i32)) as u32);
__init[71].num_usptps = (((1 as i32)) as u32);
__init[71].pipeid = (((2 as i32)) as u32);
__init[71].location = (0 as u32);
__init[71].slice_region = (0 as u32);
__init[71].num_ctx = (((1 as i32)) as u32);
__init[72].statetype = (((87 as i32)) as u32);
__init[72].size = (((4 as i32)) as u32);
__init[72].num_sps = (((1 as i32)) as u32);
__init[72].num_usptps = (((1 as i32)) as u32);
__init[72].pipeid = (((3 as i32)) as u32);
__init[72].location = (0 as u32);
__init[72].slice_region = (0 as u32);
__init[72].num_ctx = (((1 as i32)) as u32);
__init[73].statetype = (((88 as i32)) as u32);
__init[73].size = (((64 as i32)) as u32);
__init[73].num_sps = (((1 as i32)) as u32);
__init[73].num_usptps = (((1 as i32)) as u32);
__init[73].pipeid = (((1 as i32)) as u32);
__init[73].location = (0 as u32);
__init[73].slice_region = (0 as u32);
__init[73].num_ctx = (((1 as i32)) as u32);
__init[74].statetype = (((88 as i32)) as u32);
__init[74].size = (((64 as i32)) as u32);
__init[74].num_sps = (((1 as i32)) as u32);
__init[74].num_usptps = (((1 as i32)) as u32);
__init[74].pipeid = (((2 as i32)) as u32);
__init[74].location = (0 as u32);
__init[74].slice_region = (0 as u32);
__init[74].num_ctx = (((1 as i32)) as u32);
__init[75].statetype = (((89 as i32)) as u32);
__init[75].size = (((96 as i32)) as u32);
__init[75].num_sps = (((1 as i32)) as u32);
__init[75].num_usptps = (((1 as i32)) as u32);
__init[75].pipeid = (((1 as i32)) as u32);
__init[75].location = (0 as u32);
__init[75].slice_region = (0 as u32);
__init[75].num_ctx = (((1 as i32)) as u32);
__init[76].statetype = (((89 as i32)) as u32);
__init[76].size = (((32 as i32)) as u32);
__init[76].num_sps = (((1 as i32)) as u32);
__init[76].num_usptps = (((1 as i32)) as u32);
__init[76].pipeid = (((3 as i32)) as u32);
__init[76].location = (0 as u32);
__init[76].slice_region = (0 as u32);
__init[76].num_ctx = (((1 as i32)) as u32);
__init[77].statetype = (((90 as i32)) as u32);
__init[77].size = (((960 as i32)) as u32);
__init[77].num_sps = (((1 as i32)) as u32);
__init[77].num_usptps = (((1 as i32)) as u32);
__init[77].pipeid = (((1 as i32)) as u32);
__init[77].location = (0 as u32);
__init[77].slice_region = (0 as u32);
__init[77].num_ctx = (((1 as i32)) as u32);
__init[78].statetype = (((90 as i32)) as u32);
__init[78].size = (((640 as i32)) as u32);
__init[78].num_sps = (((1 as i32)) as u32);
__init[78].num_usptps = (((1 as i32)) as u32);
__init[78].pipeid = (((2 as i32)) as u32);
__init[78].location = (0 as u32);
__init[78].slice_region = (0 as u32);
__init[78].num_ctx = (((1 as i32)) as u32);
__init[79].statetype = (((90 as i32)) as u32);
__init[79].size = (((80 as i32)) as u32);
__init[79].num_sps = (((1 as i32)) as u32);
__init[79].num_usptps = (((1 as i32)) as u32);
__init[79].pipeid = (((3 as i32)) as u32);
__init[79].location = (0 as u32);
__init[79].slice_region = (0 as u32);
__init[79].num_ctx = (((1 as i32)) as u32);
__init[80].statetype = (((91 as i32)) as u32);
__init[80].size = (((20 as i32)) as u32);
__init[80].num_sps = (((1 as i32)) as u32);
__init[80].num_usptps = (((1 as i32)) as u32);
__init[80].pipeid = (((1 as i32)) as u32);
__init[80].location = (0 as u32);
__init[80].slice_region = (0 as u32);
__init[80].num_ctx = (((1 as i32)) as u32);
__init[81].statetype = (((91 as i32)) as u32);
__init[81].size = (((12 as i32)) as u32);
__init[81].num_sps = (((1 as i32)) as u32);
__init[81].num_usptps = (((1 as i32)) as u32);
__init[81].pipeid = (((2 as i32)) as u32);
__init[81].location = (0 as u32);
__init[81].slice_region = (0 as u32);
__init[81].num_ctx = (((1 as i32)) as u32);
__init[82].statetype = (((92 as i32)) as u32);
__init[82].size = (((2048 as i32)) as u32);
__init[82].num_sps = (((1 as i32)) as u32);
__init[82].num_usptps = (((1 as i32)) as u32);
__init[82].pipeid = (((1 as i32)) as u32);
__init[82].location = (0 as u32);
__init[82].slice_region = (0 as u32);
__init[82].num_ctx = (((1 as i32)) as u32);
__init[83].statetype = (((93 as i32)) as u32);
__init[83].size = (((1024 as i32)) as u32);
__init[83].num_sps = (((1 as i32)) as u32);
__init[83].num_usptps = (((1 as i32)) as u32);
__init[83].pipeid = (((1 as i32)) as u32);
__init[83].location = (0 as u32);
__init[83].slice_region = (0 as u32);
__init[83].num_ctx = (((1 as i32)) as u32);
__init[84].statetype = (((94 as i32)) as u32);
__init[84].size = (((392 as i32)) as u32);
__init[84].num_sps = (((1 as i32)) as u32);
__init[84].num_usptps = (((1 as i32)) as u32);
__init[84].pipeid = (((1 as i32)) as u32);
__init[84].location = (0 as u32);
__init[84].slice_region = (0 as u32);
__init[84].num_ctx = (((1 as i32)) as u32);
__init[85].statetype = (((94 as i32)) as u32);
__init[85].size = (((392 as i32)) as u32);
__init[85].num_sps = (((1 as i32)) as u32);
__init[85].num_usptps = (((1 as i32)) as u32);
__init[85].pipeid = (((2 as i32)) as u32);
__init[85].location = (0 as u32);
__init[85].slice_region = (0 as u32);
__init[85].num_ctx = (((1 as i32)) as u32);
__init[86].statetype = (((94 as i32)) as u32);
__init[86].size = (((192 as i32)) as u32);
__init[86].num_sps = (((1 as i32)) as u32);
__init[86].num_usptps = (((1 as i32)) as u32);
__init[86].pipeid = (((3 as i32)) as u32);
__init[86].location = (0 as u32);
__init[86].slice_region = (0 as u32);
__init[86].num_ctx = (((1 as i32)) as u32);
__init[87].statetype = (((95 as i32)) as u32);
__init[87].size = (((2048 as i32)) as u32);
__init[87].num_sps = (((1 as i32)) as u32);
__init[87].num_usptps = (((1 as i32)) as u32);
__init[87].pipeid = (((1 as i32)) as u32);
__init[87].location = (0 as u32);
__init[87].slice_region = (0 as u32);
__init[87].num_ctx = (((1 as i32)) as u32);
__init[88].statetype = (((96 as i32)) as u32);
__init[88].size = (((32 as i32)) as u32);
__init[88].num_sps = (((1 as i32)) as u32);
__init[88].num_usptps = (((1 as i32)) as u32);
__init[88].pipeid = (((1 as i32)) as u32);
__init[88].location = (0 as u32);
__init[88].slice_region = (0 as u32);
__init[88].num_ctx = (((1 as i32)) as u32);
__init[89].statetype = (((97 as i32)) as u32);
__init[89].size = (((128 as i32)) as u32);
__init[89].num_sps = (((1 as i32)) as u32);
__init[89].num_usptps = (((1 as i32)) as u32);
__init[89].pipeid = (((1 as i32)) as u32);
__init[89].location = (0 as u32);
__init[89].slice_region = (0 as u32);
__init[89].num_ctx = (((1 as i32)) as u32);
__init[90].statetype = (((97 as i32)) as u32);
__init[90].size = (((128 as i32)) as u32);
__init[90].num_sps = (((1 as i32)) as u32);
__init[90].num_usptps = (((1 as i32)) as u32);
__init[90].pipeid = (((2 as i32)) as u32);
__init[90].location = (0 as u32);
__init[90].slice_region = (0 as u32);
__init[90].num_ctx = (((1 as i32)) as u32);
__init[91].statetype = (((97 as i32)) as u32);
__init[91].size = (((128 as i32)) as u32);
__init[91].num_sps = (((1 as i32)) as u32);
__init[91].num_usptps = (((1 as i32)) as u32);
__init[91].pipeid = (((3 as i32)) as u32);
__init[91].location = (0 as u32);
__init[91].slice_region = (0 as u32);
__init[91].num_ctx = (((1 as i32)) as u32);
__init[92].statetype = (((98 as i32)) as u32);
__init[92].size = (((16 as i32)) as u32);
__init[92].num_sps = (((1 as i32)) as u32);
__init[92].num_usptps = (((1 as i32)) as u32);
__init[92].pipeid = (((1 as i32)) as u32);
__init[92].location = (0 as u32);
__init[92].slice_region = (0 as u32);
__init[92].num_ctx = (((1 as i32)) as u32);
__init[93].statetype = (((99 as i32)) as u32);
__init[93].size = (((52 as i32)) as u32);
__init[93].num_sps = (((1 as i32)) as u32);
__init[93].num_usptps = (((1 as i32)) as u32);
__init[93].pipeid = (((1 as i32)) as u32);
__init[93].location = (0 as u32);
__init[93].slice_region = (0 as u32);
__init[93].num_ctx = (((1 as i32)) as u32);
__init[94].statetype = (((99 as i32)) as u32);
__init[94].size = (((52 as i32)) as u32);
__init[94].num_sps = (((1 as i32)) as u32);
__init[94].num_usptps = (((1 as i32)) as u32);
__init[94].pipeid = (((2 as i32)) as u32);
__init[94].location = (0 as u32);
__init[94].slice_region = (0 as u32);
__init[94].num_ctx = (((1 as i32)) as u32);
__init[95].statetype = (((99 as i32)) as u32);
__init[95].size = (((32 as i32)) as u32);
__init[95].num_sps = (((1 as i32)) as u32);
__init[95].num_usptps = (((1 as i32)) as u32);
__init[95].pipeid = (((3 as i32)) as u32);
__init[95].location = (0 as u32);
__init[95].slice_region = (0 as u32);
__init[95].num_ctx = (((1 as i32)) as u32);
__init } };
    pub static mut gen8_3_0_cp_clusters: [gen8_cluster_registers; 10] = unsafe { { let mut __init: [gen8_cluster_registers; 10] = core::mem::zeroed();
__init[0].cluster_id = (0 as u32);
__init[0].slice_region = (0 as u32);
__init[0].pipe_id = (0 as u32);
__init[0].context_id = (0 as u32);
__init[0].regs = (((&raw const (gen8_3_0_cp_cp_pipe_none_registers))) as *const u32);
__init[1].cluster_id = (0 as u32);
__init[1].slice_region = (0 as u32);
__init[1].pipe_id = (((1 as i32)) as u32);
__init[1].context_id = (0 as u32);
__init[1].regs = (((&raw const (gen8_0_0_cp_cp_pipe_br_registers))) as *const u32);
__init[2].cluster_id = (0 as u32);
__init[2].slice_region = (((1 as i32)) as u32);
__init[2].pipe_id = (((1 as i32)) as u32);
__init[2].context_id = (0 as u32);
__init[2].regs = (((&raw const (gen8_0_0_cp_slice_cp_pipe_br_registers))) as *const u32);
__init[3].cluster_id = (0 as u32);
__init[3].slice_region = (0 as u32);
__init[3].pipe_id = (((2 as i32)) as u32);
__init[3].context_id = (0 as u32);
__init[3].regs = (((&raw const (gen8_0_0_cp_cp_pipe_bv_registers))) as *const u32);
__init[4].cluster_id = (0 as u32);
__init[4].slice_region = (((1 as i32)) as u32);
__init[4].pipe_id = (((2 as i32)) as u32);
__init[4].context_id = (0 as u32);
__init[4].regs = (((&raw const (gen8_0_0_cp_slice_cp_pipe_bv_registers))) as *const u32);
__init[5].cluster_id = (0 as u32);
__init[5].slice_region = (0 as u32);
__init[5].pipe_id = (((3 as i32)) as u32);
__init[5].context_id = (0 as u32);
__init[5].regs = (((&raw const (gen8_3_0_cp_cp_pipe_lpac_registers))) as *const u32);
__init[6].cluster_id = (0 as u32);
__init[6].slice_region = (0 as u32);
__init[6].pipe_id = (((4 as i32)) as u32);
__init[6].context_id = (0 as u32);
__init[6].regs = (((&raw const (gen8_3_0_cp_cp_pipe_aqe0_registers))) as *const u32);
__init[7].cluster_id = (0 as u32);
__init[7].slice_region = (0 as u32);
__init[7].pipe_id = (((5 as i32)) as u32);
__init[7].context_id = (0 as u32);
__init[7].regs = (((&raw const (gen8_3_0_cp_cp_pipe_aqe1_registers))) as *const u32);
__init[8].cluster_id = (0 as u32);
__init[8].slice_region = (0 as u32);
__init[8].pipe_id = (((6 as i32)) as u32);
__init[8].context_id = (0 as u32);
__init[8].regs = (((&raw const (gen8_3_0_cp_cp_pipe_dde_br_registers))) as *const u32);
__init[9].cluster_id = (0 as u32);
__init[9].slice_region = (0 as u32);
__init[9].pipe_id = (((7 as i32)) as u32);
__init[9].context_id = (0 as u32);
__init[9].regs = (((&raw const (gen8_3_0_cp_cp_pipe_dde_bv_registers))) as *const u32);
__init } };
    pub static gen8_3_0_cp_cp_pipe_none_registers: [u32; 32] = unsafe { { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (((2048 as i32)) as u32);
__init[1] = (((2058 as i32)) as u32);
__init[2] = (((2067 as i32)) as u32);
__init[3] = (((2078 as i32)) as u32);
__init[4] = (((2080 as i32)) as u32);
__init[5] = (((2093 as i32)) as u32);
__init[6] = (((2104 as i32)) as u32);
__init[7] = (((2110 as i32)) as u32);
__init[8] = (((2112 as i32)) as u32);
__init[9] = (((2119 as i32)) as u32);
__init[10] = (((2123 as i32)) as u32);
__init[11] = (((2124 as i32)) as u32);
__init[12] = (((2128 as i32)) as u32);
__init[13] = (((2191 as i32)) as u32);
__init[14] = (((2229 as i32)) as u32);
__init[15] = (((2230 as i32)) as u32);
__init[16] = (((2240 as i32)) as u32);
__init[17] = (((2251 as i32)) as u32);
__init[18] = (((2256 as i32)) as u32);
__init[19] = (((2276 as i32)) as u32);
__init[20] = (((2279 as i32)) as u32);
__init[21] = (((2286 as i32)) as u32);
__init[22] = (((2298 as i32)) as u32);
__init[23] = (((2299 as i32)) as u32);
__init[24] = (((2344 as i32)) as u32);
__init[25] = (((2345 as i32)) as u32);
__init[26] = (((2392 as i32)) as u32);
__init[27] = (((2395 as i32)) as u32);
__init[28] = (((2432 as i32)) as u32);
__init[29] = (((2559 as i32)) as u32);
__init[30] = (!((0 as u32)));
__init[31] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_cp_cp_pipe_lpac_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((2096 as i32)) as u32);
__init[1] = (((2103 as i32)) as u32);
__init[2] = (((2227 as i32)) as u32);
__init[3] = (((2228 as i32)) as u32);
__init[4] = (((2231 as i32)) as u32);
__init[5] = (((2233 as i32)) as u32);
__init[6] = (!((0 as u32)));
__init[7] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_cp_cp_pipe_aqe0_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((2227 as i32)) as u32);
__init[1] = (((2228 as i32)) as u32);
__init[2] = (((2231 as i32)) as u32);
__init[3] = (((2233 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_cp_cp_pipe_aqe1_registers: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((2227 as i32)) as u32);
__init[1] = (((2228 as i32)) as u32);
__init[2] = (((2231 as i32)) as u32);
__init[3] = (((2233 as i32)) as u32);
__init[4] = (!((0 as u32)));
__init[5] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_cp_cp_pipe_dde_br_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((2227 as i32)) as u32);
__init[1] = (((2228 as i32)) as u32);
__init[2] = (((2231 as i32)) as u32);
__init[3] = (((2233 as i32)) as u32);
__init[4] = (((2302 as i32)) as u32);
__init[5] = (((2303 as i32)) as u32);
__init[6] = (!((0 as u32)));
__init[7] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_cp_cp_pipe_dde_bv_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((2227 as i32)) as u32);
__init[1] = (((2228 as i32)) as u32);
__init[2] = (((2231 as i32)) as u32);
__init[3] = (((2233 as i32)) as u32);
__init[4] = (((2302 as i32)) as u32);
__init[5] = (((2303 as i32)) as u32);
__init[6] = (!((0 as u32)));
__init[7] = (!((0 as u32)));
__init } };
    pub static mut gen8_3_0_mvc_clusters: [gen8_cluster_registers; 48] = unsafe { { let mut __init: [gen8_cluster_registers; 48] = core::mem::zeroed();
__init[0].cluster_id = (0 as u32);
__init[0].slice_region = (0 as u32);
__init[0].pipe_id = (((1 as i32)) as u32);
__init[0].context_id = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_non_context_pipe_br_registers))) as *const u32);
__init[1].cluster_id = (0 as u32);
__init[1].slice_region = (((1 as i32)) as u32);
__init[1].pipe_id = (((1 as i32)) as u32);
__init[1].context_id = (0 as u32);
__init[1].regs = (((&raw const (gen8_0_0_non_context_slice_pipe_br_registers))) as *const u32);
__init[2].cluster_id = (0 as u32);
__init[2].slice_region = (0 as u32);
__init[2].pipe_id = (((2 as i32)) as u32);
__init[2].context_id = (0 as u32);
__init[2].regs = (((&raw const (gen8_0_0_non_context_pipe_bv_registers))) as *const u32);
__init[3].cluster_id = (0 as u32);
__init[3].slice_region = (((1 as i32)) as u32);
__init[3].pipe_id = (((2 as i32)) as u32);
__init[3].context_id = (0 as u32);
__init[3].regs = (((&raw const (gen8_0_0_non_context_slice_pipe_bv_registers))) as *const u32);
__init[4].cluster_id = (0 as u32);
__init[4].slice_region = (0 as u32);
__init[4].pipe_id = (((3 as i32)) as u32);
__init[4].context_id = (0 as u32);
__init[4].regs = (((&raw const (gen8_0_0_non_context_pipe_lpac_registers))) as *const u32);
__init[5].cluster_id = (0 as u32);
__init[5].slice_region = (0 as u32);
__init[5].pipe_id = (((1 as i32)) as u32);
__init[5].context_id = (0 as u32);
__init[5].regs = (((&raw const (gen8_0_0_non_context_rb_pipe_br_rbp_registers))) as *const u32);
__init[5].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[6].cluster_id = (0 as u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].pipe_id = (((1 as i32)) as u32);
__init[6].context_id = (0 as u32);
__init[6].regs = (((&raw const (gen8_0_0_non_context_rb_slice_pipe_br_rac_registers))) as *const u32);
__init[6].sel = (((&raw const (gen8_0_0_rb_rac_sel))) as *const sel_reg);
__init[7].cluster_id = (0 as u32);
__init[7].slice_region = (((1 as i32)) as u32);
__init[7].pipe_id = (((1 as i32)) as u32);
__init[7].context_id = (0 as u32);
__init[7].regs = (((&raw const (gen8_0_0_non_context_rb_slice_pipe_br_rbp_registers))) as *const u32);
__init[7].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[8].cluster_id = (((9 as i32)) as u32);
__init[8].slice_region = (((1 as i32)) as u32);
__init[8].pipe_id = (((1 as i32)) as u32);
__init[8].context_id = (((2 as i32)) as u32);
__init[8].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rac_registers))) as *const u32);
__init[8].sel = (((&raw const (gen8_0_0_rb_rac_sel))) as *const sel_reg);
__init[9].cluster_id = (((9 as i32)) as u32);
__init[9].slice_region = (((1 as i32)) as u32);
__init[9].pipe_id = (((1 as i32)) as u32);
__init[9].context_id = (((3 as i32)) as u32);
__init[9].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rac_registers))) as *const u32);
__init[9].sel = (((&raw const (gen8_0_0_rb_rac_sel))) as *const sel_reg);
__init[10].cluster_id = (((9 as i32)) as u32);
__init[10].slice_region = (((1 as i32)) as u32);
__init[10].pipe_id = (((1 as i32)) as u32);
__init[10].context_id = (((2 as i32)) as u32);
__init[10].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rbp_registers))) as *const u32);
__init[10].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[11].cluster_id = (((9 as i32)) as u32);
__init[11].slice_region = (((1 as i32)) as u32);
__init[11].pipe_id = (((1 as i32)) as u32);
__init[11].context_id = (((3 as i32)) as u32);
__init[11].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rbp_registers))) as *const u32);
__init[11].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[12].cluster_id = (((4 as i32)) as u32);
__init[12].slice_region = (((1 as i32)) as u32);
__init[12].pipe_id = (((1 as i32)) as u32);
__init[12].context_id = (((2 as i32)) as u32);
__init[12].regs = (((&raw const (gen8_3_0_gras_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[13].cluster_id = (((4 as i32)) as u32);
__init[13].slice_region = (((1 as i32)) as u32);
__init[13].pipe_id = (((1 as i32)) as u32);
__init[13].context_id = (((3 as i32)) as u32);
__init[13].regs = (((&raw const (gen8_3_0_gras_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[14].cluster_id = (((6 as i32)) as u32);
__init[14].slice_region = (((1 as i32)) as u32);
__init[14].pipe_id = (((1 as i32)) as u32);
__init[14].context_id = (((2 as i32)) as u32);
__init[14].regs = (((&raw const (gen8_3_0_gras_slice_pipe_br_cluster_gras_registers))) as *const u32);
__init[15].cluster_id = (((6 as i32)) as u32);
__init[15].slice_region = (((1 as i32)) as u32);
__init[15].pipe_id = (((1 as i32)) as u32);
__init[15].context_id = (((3 as i32)) as u32);
__init[15].regs = (((&raw const (gen8_3_0_gras_slice_pipe_br_cluster_gras_registers))) as *const u32);
__init[16].cluster_id = (((4 as i32)) as u32);
__init[16].slice_region = (((1 as i32)) as u32);
__init[16].pipe_id = (((2 as i32)) as u32);
__init[16].context_id = (((2 as i32)) as u32);
__init[16].regs = (((&raw const (gen8_3_0_gras_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[17].cluster_id = (((4 as i32)) as u32);
__init[17].slice_region = (((1 as i32)) as u32);
__init[17].pipe_id = (((2 as i32)) as u32);
__init[17].context_id = (((3 as i32)) as u32);
__init[17].regs = (((&raw const (gen8_3_0_gras_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[18].cluster_id = (((6 as i32)) as u32);
__init[18].slice_region = (((1 as i32)) as u32);
__init[18].pipe_id = (((2 as i32)) as u32);
__init[18].context_id = (((2 as i32)) as u32);
__init[18].regs = (((&raw const (gen8_3_0_gras_slice_pipe_bv_cluster_gras_registers))) as *const u32);
__init[19].cluster_id = (((6 as i32)) as u32);
__init[19].slice_region = (((1 as i32)) as u32);
__init[19].pipe_id = (((2 as i32)) as u32);
__init[19].context_id = (((3 as i32)) as u32);
__init[19].regs = (((&raw const (gen8_3_0_gras_slice_pipe_bv_cluster_gras_registers))) as *const u32);
__init[20].cluster_id = (((1 as i32)) as u32);
__init[20].slice_region = (0 as u32);
__init[20].pipe_id = (((1 as i32)) as u32);
__init[20].context_id = (((2 as i32)) as u32);
__init[20].regs = (((&raw const (gen8_0_0_pc_pipe_br_cluster_fe_us_registers))) as *const u32);
__init[21].cluster_id = (((1 as i32)) as u32);
__init[21].slice_region = (0 as u32);
__init[21].pipe_id = (((1 as i32)) as u32);
__init[21].context_id = (((3 as i32)) as u32);
__init[21].regs = (((&raw const (gen8_0_0_pc_pipe_br_cluster_fe_us_registers))) as *const u32);
__init[22].cluster_id = (((2 as i32)) as u32);
__init[22].slice_region = (((1 as i32)) as u32);
__init[22].pipe_id = (((1 as i32)) as u32);
__init[22].context_id = (((2 as i32)) as u32);
__init[22].regs = (((&raw const (gen8_0_0_pc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[23].cluster_id = (((2 as i32)) as u32);
__init[23].slice_region = (((1 as i32)) as u32);
__init[23].pipe_id = (((1 as i32)) as u32);
__init[23].context_id = (((3 as i32)) as u32);
__init[23].regs = (((&raw const (gen8_0_0_pc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[24].cluster_id = (((1 as i32)) as u32);
__init[24].slice_region = (0 as u32);
__init[24].pipe_id = (((2 as i32)) as u32);
__init[24].context_id = (((2 as i32)) as u32);
__init[24].regs = (((&raw const (gen8_0_0_pc_pipe_bv_cluster_fe_us_registers))) as *const u32);
__init[25].cluster_id = (((1 as i32)) as u32);
__init[25].slice_region = (0 as u32);
__init[25].pipe_id = (((2 as i32)) as u32);
__init[25].context_id = (((3 as i32)) as u32);
__init[25].regs = (((&raw const (gen8_0_0_pc_pipe_bv_cluster_fe_us_registers))) as *const u32);
__init[26].cluster_id = (((2 as i32)) as u32);
__init[26].slice_region = (((1 as i32)) as u32);
__init[26].pipe_id = (((2 as i32)) as u32);
__init[26].context_id = (((2 as i32)) as u32);
__init[26].regs = (((&raw const (gen8_0_0_pc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[27].cluster_id = (((2 as i32)) as u32);
__init[27].slice_region = (((1 as i32)) as u32);
__init[27].pipe_id = (((2 as i32)) as u32);
__init[27].context_id = (((3 as i32)) as u32);
__init[27].regs = (((&raw const (gen8_0_0_pc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[28].cluster_id = (((2 as i32)) as u32);
__init[28].slice_region = (((1 as i32)) as u32);
__init[28].pipe_id = (((1 as i32)) as u32);
__init[28].context_id = (((2 as i32)) as u32);
__init[28].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[29].cluster_id = (((2 as i32)) as u32);
__init[29].slice_region = (((1 as i32)) as u32);
__init[29].pipe_id = (((1 as i32)) as u32);
__init[29].context_id = (((3 as i32)) as u32);
__init[29].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[30].cluster_id = (((2 as i32)) as u32);
__init[30].slice_region = (((1 as i32)) as u32);
__init[30].pipe_id = (((2 as i32)) as u32);
__init[30].context_id = (((2 as i32)) as u32);
__init[30].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[31].cluster_id = (((2 as i32)) as u32);
__init[31].slice_region = (((1 as i32)) as u32);
__init[31].pipe_id = (((2 as i32)) as u32);
__init[31].context_id = (((3 as i32)) as u32);
__init[31].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[32].cluster_id = (((2 as i32)) as u32);
__init[32].slice_region = (((1 as i32)) as u32);
__init[32].pipe_id = (((1 as i32)) as u32);
__init[32].context_id = (((2 as i32)) as u32);
__init[32].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[33].cluster_id = (((2 as i32)) as u32);
__init[33].slice_region = (((1 as i32)) as u32);
__init[33].pipe_id = (((1 as i32)) as u32);
__init[33].context_id = (((3 as i32)) as u32);
__init[33].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[34].cluster_id = (((4 as i32)) as u32);
__init[34].slice_region = (((1 as i32)) as u32);
__init[34].pipe_id = (((1 as i32)) as u32);
__init[34].context_id = (((2 as i32)) as u32);
__init[34].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[35].cluster_id = (((4 as i32)) as u32);
__init[35].slice_region = (((1 as i32)) as u32);
__init[35].pipe_id = (((1 as i32)) as u32);
__init[35].context_id = (((3 as i32)) as u32);
__init[35].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[36].cluster_id = (((5 as i32)) as u32);
__init[36].slice_region = (0 as u32);
__init[36].pipe_id = (((1 as i32)) as u32);
__init[36].context_id = (((2 as i32)) as u32);
__init[36].regs = (((&raw const (gen8_0_0_vpc_pipe_br_cluster_vpc_us_registers))) as *const u32);
__init[37].cluster_id = (((5 as i32)) as u32);
__init[37].slice_region = (0 as u32);
__init[37].pipe_id = (((1 as i32)) as u32);
__init[37].context_id = (((3 as i32)) as u32);
__init[37].regs = (((&raw const (gen8_0_0_vpc_pipe_br_cluster_vpc_us_registers))) as *const u32);
__init[38].cluster_id = (((8 as i32)) as u32);
__init[38].slice_region = (((1 as i32)) as u32);
__init[38].pipe_id = (((1 as i32)) as u32);
__init[38].context_id = (((2 as i32)) as u32);
__init[38].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_ps_registers))) as *const u32);
__init[39].cluster_id = (((8 as i32)) as u32);
__init[39].slice_region = (((1 as i32)) as u32);
__init[39].pipe_id = (((1 as i32)) as u32);
__init[39].context_id = (((3 as i32)) as u32);
__init[39].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_ps_registers))) as *const u32);
__init[40].cluster_id = (((2 as i32)) as u32);
__init[40].slice_region = (((1 as i32)) as u32);
__init[40].pipe_id = (((2 as i32)) as u32);
__init[40].context_id = (((2 as i32)) as u32);
__init[40].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[41].cluster_id = (((2 as i32)) as u32);
__init[41].slice_region = (((1 as i32)) as u32);
__init[41].pipe_id = (((2 as i32)) as u32);
__init[41].context_id = (((3 as i32)) as u32);
__init[41].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[42].cluster_id = (((4 as i32)) as u32);
__init[42].slice_region = (((1 as i32)) as u32);
__init[42].pipe_id = (((2 as i32)) as u32);
__init[42].context_id = (((2 as i32)) as u32);
__init[42].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[43].cluster_id = (((4 as i32)) as u32);
__init[43].slice_region = (((1 as i32)) as u32);
__init[43].pipe_id = (((2 as i32)) as u32);
__init[43].context_id = (((3 as i32)) as u32);
__init[43].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[44].cluster_id = (((5 as i32)) as u32);
__init[44].slice_region = (0 as u32);
__init[44].pipe_id = (((2 as i32)) as u32);
__init[44].context_id = (((2 as i32)) as u32);
__init[44].regs = (((&raw const (gen8_0_0_vpc_pipe_bv_cluster_vpc_us_registers))) as *const u32);
__init[45].cluster_id = (((5 as i32)) as u32);
__init[45].slice_region = (0 as u32);
__init[45].pipe_id = (((2 as i32)) as u32);
__init[45].context_id = (((3 as i32)) as u32);
__init[45].regs = (((&raw const (gen8_0_0_vpc_pipe_bv_cluster_vpc_us_registers))) as *const u32);
__init[46].cluster_id = (((8 as i32)) as u32);
__init[46].slice_region = (((1 as i32)) as u32);
__init[46].pipe_id = (((2 as i32)) as u32);
__init[46].context_id = (((2 as i32)) as u32);
__init[46].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_ps_registers))) as *const u32);
__init[47].cluster_id = (((8 as i32)) as u32);
__init[47].slice_region = (((1 as i32)) as u32);
__init[47].pipe_id = (((2 as i32)) as u32);
__init[47].context_id = (((3 as i32)) as u32);
__init[47].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_ps_registers))) as *const u32);
__init } };
    pub static gen8_3_0_gras_slice_pipe_br_cluster_vpc_vs_registers: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((33280 as i32)) as u32);
__init[1] = (((33299 as i32)) as u32);
__init[2] = (((33312 as i32)) as u32);
__init[3] = (((33317 as i32)) as u32);
__init[4] = (((33320 as i32)) as u32);
__init[5] = (((33325 as i32)) as u32);
__init[6] = (((33328 as i32)) as u32);
__init[7] = (((33339 as i32)) as u32);
__init[8] = (((33344 as i32)) as u32);
__init[9] = (((33375 as i32)) as u32);
__init[10] = (((33392 as i32)) as u32);
__init[11] = (((33423 as i32)) as u32);
__init[12] = (((33439 as i32)) as u32);
__init[13] = (((33463 as i32)) as u32);
__init[14] = (((33488 as i32)) as u32);
__init[15] = (((33583 as i32)) as u32);
__init[16] = (((34048 as i32)) as u32);
__init[17] = (((34056 as i32)) as u32);
__init[18] = (!((0 as u32)));
__init[19] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_gras_slice_pipe_br_cluster_gras_registers: [u32; 30] = unsafe { { let mut __init: [u32; 30] = core::mem::zeroed();
__init[0] = (((32896 as i32)) as u32);
__init[1] = (((32896 as i32)) as u32);
__init[2] = (((32902 as i32)) as u32);
__init[3] = (((32914 as i32)) as u32);
__init[4] = (((32960 as i32)) as u32);
__init[5] = (((32991 as i32)) as u32);
__init[6] = (((33025 as i32)) as u32);
__init[7] = (((33040 as i32)) as u32);
__init[8] = (((33072 as i32)) as u32);
__init[9] = (((33103 as i32)) as u32);
__init[10] = (((33280 as i32)) as u32);
__init[11] = (((33299 as i32)) as u32);
__init[12] = (((33312 as i32)) as u32);
__init[13] = (((33317 as i32)) as u32);
__init[14] = (((33320 as i32)) as u32);
__init[15] = (((33325 as i32)) as u32);
__init[16] = (((33328 as i32)) as u32);
__init[17] = (((33339 as i32)) as u32);
__init[18] = (((33344 as i32)) as u32);
__init[19] = (((33375 as i32)) as u32);
__init[20] = (((33392 as i32)) as u32);
__init[21] = (((33423 as i32)) as u32);
__init[22] = (((33439 as i32)) as u32);
__init[23] = (((33463 as i32)) as u32);
__init[24] = (((33488 as i32)) as u32);
__init[25] = (((33583 as i32)) as u32);
__init[26] = (((34048 as i32)) as u32);
__init[27] = (((34056 as i32)) as u32);
__init[28] = (!((0 as u32)));
__init[29] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_gras_slice_pipe_bv_cluster_vpc_vs_registers: [u32; 20] = unsafe { { let mut __init: [u32; 20] = core::mem::zeroed();
__init[0] = (((33280 as i32)) as u32);
__init[1] = (((33299 as i32)) as u32);
__init[2] = (((33312 as i32)) as u32);
__init[3] = (((33317 as i32)) as u32);
__init[4] = (((33320 as i32)) as u32);
__init[5] = (((33325 as i32)) as u32);
__init[6] = (((33328 as i32)) as u32);
__init[7] = (((33339 as i32)) as u32);
__init[8] = (((33344 as i32)) as u32);
__init[9] = (((33375 as i32)) as u32);
__init[10] = (((33392 as i32)) as u32);
__init[11] = (((33423 as i32)) as u32);
__init[12] = (((33439 as i32)) as u32);
__init[13] = (((33463 as i32)) as u32);
__init[14] = (((33488 as i32)) as u32);
__init[15] = (((33583 as i32)) as u32);
__init[16] = (((34048 as i32)) as u32);
__init[17] = (((34056 as i32)) as u32);
__init[18] = (!((0 as u32)));
__init[19] = (!((0 as u32)));
__init } };
    pub static gen8_3_0_gras_slice_pipe_bv_cluster_gras_registers: [u32; 30] = unsafe { { let mut __init: [u32; 30] = core::mem::zeroed();
__init[0] = (((32896 as i32)) as u32);
__init[1] = (((32896 as i32)) as u32);
__init[2] = (((32902 as i32)) as u32);
__init[3] = (((32914 as i32)) as u32);
__init[4] = (((32960 as i32)) as u32);
__init[5] = (((32991 as i32)) as u32);
__init[6] = (((33025 as i32)) as u32);
__init[7] = (((33040 as i32)) as u32);
__init[8] = (((33072 as i32)) as u32);
__init[9] = (((33103 as i32)) as u32);
__init[10] = (((33280 as i32)) as u32);
__init[11] = (((33299 as i32)) as u32);
__init[12] = (((33312 as i32)) as u32);
__init[13] = (((33317 as i32)) as u32);
__init[14] = (((33320 as i32)) as u32);
__init[15] = (((33325 as i32)) as u32);
__init[16] = (((33328 as i32)) as u32);
__init[17] = (((33339 as i32)) as u32);
__init[18] = (((33344 as i32)) as u32);
__init[19] = (((33375 as i32)) as u32);
__init[20] = (((33392 as i32)) as u32);
__init[21] = (((33423 as i32)) as u32);
__init[22] = (((33439 as i32)) as u32);
__init[23] = (((33463 as i32)) as u32);
__init[24] = (((33488 as i32)) as u32);
__init[25] = (((33583 as i32)) as u32);
__init[26] = (((34048 as i32)) as u32);
__init[27] = (((34056 as i32)) as u32);
__init[28] = (!((0 as u32)));
__init[29] = (!((0 as u32)));
__init } };
    pub static mut gen8_3_0_sptp_clusters: [gen8_sptp_cluster_registers; 67] = unsafe { { let mut __init: [gen8_sptp_cluster_registers; 67] = core::mem::zeroed();
__init[0].cluster_id = (0 as u32);
__init[0].slice_region = (0 as u32);
__init[0].num_sps = (((1 as i32)) as u32);
__init[0].num_usptps = (((2 as i32)) as u32);
__init[0].statetype = (((32 as i32)) as u32);
__init[0].pipe_id = (((1 as i32)) as u32);
__init[0].context_id = (0 as u32);
__init[0].location_id = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_non_context_sp_pipe_br_hlsq_state_registers))) as *const u32);
__init[0].regbase = (((44544 as i32)) as u32);
__init[1].cluster_id = (0 as u32);
__init[1].slice_region = (0 as u32);
__init[1].num_sps = (((1 as i32)) as u32);
__init[1].num_usptps = (((2 as i32)) as u32);
__init[1].statetype = (((32 as i32)) as u32);
__init[1].pipe_id = (((1 as i32)) as u32);
__init[1].context_id = (0 as u32);
__init[1].location_id = (((2 as i32)) as u32);
__init[1].regs = (((&raw const (gen8_0_0_non_context_sp_pipe_br_sp_top_registers))) as *const u32);
__init[1].regbase = (((44544 as i32)) as u32);
__init[2].cluster_id = (0 as u32);
__init[2].slice_region = (0 as u32);
__init[2].num_sps = (((1 as i32)) as u32);
__init[2].num_usptps = (((2 as i32)) as u32);
__init[2].statetype = (((32 as i32)) as u32);
__init[2].pipe_id = (((1 as i32)) as u32);
__init[2].context_id = (0 as u32);
__init[2].location_id = (((3 as i32)) as u32);
__init[2].regs = (((&raw const (gen8_0_0_non_context_sp_pipe_br_sp_top_registers))) as *const u32);
__init[2].regbase = (((44544 as i32)) as u32);
__init[3].cluster_id = (0 as u32);
__init[3].slice_region = (0 as u32);
__init[3].num_sps = (((1 as i32)) as u32);
__init[3].num_usptps = (((2 as i32)) as u32);
__init[3].statetype = (((32 as i32)) as u32);
__init[3].pipe_id = (((1 as i32)) as u32);
__init[3].context_id = (0 as u32);
__init[3].location_id = (((4 as i32)) as u32);
__init[3].regs = (((&raw const (gen8_3_0_non_context_sp_pipe_none_hlsq_dp_str_registers))) as *const u32);
__init[3].regbase = (((44544 as i32)) as u32);
__init[4].cluster_id = (0 as u32);
__init[4].slice_region = (0 as u32);
__init[4].num_sps = (((1 as i32)) as u32);
__init[4].num_usptps = (((2 as i32)) as u32);
__init[4].statetype = (0 as u32);
__init[4].pipe_id = (((1 as i32)) as u32);
__init[4].context_id = (0 as u32);
__init[4].location_id = (((3 as i32)) as u32);
__init[4].regs = (((&raw const (gen8_0_0_non_context_tpl1_pipe_br_usptp_registers))) as *const u32);
__init[4].regbase = (((46592 as i32)) as u32);
__init[5].cluster_id = (((3 as i32)) as u32);
__init[5].slice_region = (((1 as i32)) as u32);
__init[5].num_sps = (((1 as i32)) as u32);
__init[5].num_usptps = (((2 as i32)) as u32);
__init[5].statetype = (((33 as i32)) as u32);
__init[5].pipe_id = (((1 as i32)) as u32);
__init[5].context_id = (0 as u32);
__init[5].location_id = (0 as u32);
__init[5].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_registers))) as *const u32);
__init[5].regbase = (((43008 as i32)) as u32);
__init[6].cluster_id = (((3 as i32)) as u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].num_sps = (((1 as i32)) as u32);
__init[6].num_usptps = (((2 as i32)) as u32);
__init[6].statetype = (((33 as i32)) as u32);
__init[6].pipe_id = (((1 as i32)) as u32);
__init[6].context_id = (0 as u32);
__init[6].location_id = (0 as u32);
__init[6].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_cctx_registers))) as *const u32);
__init[6].regbase = (((43008 as i32)) as u32);
__init[7].cluster_id = (((3 as i32)) as u32);
__init[7].slice_region = (((1 as i32)) as u32);
__init[7].num_sps = (((1 as i32)) as u32);
__init[7].num_usptps = (((2 as i32)) as u32);
__init[7].statetype = (((33 as i32)) as u32);
__init[7].pipe_id = (((1 as i32)) as u32);
__init[7].context_id = (0 as u32);
__init[7].location_id = (0 as u32);
__init[7].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_shared_const_registers))) as *const u32);
__init[7].regbase = (((43008 as i32)) as u32);
__init[8].cluster_id = (((3 as i32)) as u32);
__init[8].slice_region = (((1 as i32)) as u32);
__init[8].num_sps = (((1 as i32)) as u32);
__init[8].num_usptps = (((2 as i32)) as u32);
__init[8].statetype = (((33 as i32)) as u32);
__init[8].pipe_id = (((1 as i32)) as u32);
__init[8].context_id = (0 as u32);
__init[8].location_id = (((2 as i32)) as u32);
__init[8].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_registers))) as *const u32);
__init[8].regbase = (((43008 as i32)) as u32);
__init[9].cluster_id = (((3 as i32)) as u32);
__init[9].slice_region = (((1 as i32)) as u32);
__init[9].num_sps = (((1 as i32)) as u32);
__init[9].num_usptps = (((2 as i32)) as u32);
__init[9].statetype = (((33 as i32)) as u32);
__init[9].pipe_id = (((1 as i32)) as u32);
__init[9].context_id = (0 as u32);
__init[9].location_id = (((2 as i32)) as u32);
__init[9].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_cctx_registers))) as *const u32);
__init[9].regbase = (((43008 as i32)) as u32);
__init[10].cluster_id = (((3 as i32)) as u32);
__init[10].slice_region = (((1 as i32)) as u32);
__init[10].num_sps = (((1 as i32)) as u32);
__init[10].num_usptps = (((2 as i32)) as u32);
__init[10].statetype = (((33 as i32)) as u32);
__init[10].pipe_id = (((1 as i32)) as u32);
__init[10].context_id = (0 as u32);
__init[10].location_id = (((3 as i32)) as u32);
__init[10].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_registers))) as *const u32);
__init[10].regbase = (((43008 as i32)) as u32);
__init[11].cluster_id = (((3 as i32)) as u32);
__init[11].slice_region = (((1 as i32)) as u32);
__init[11].num_sps = (((1 as i32)) as u32);
__init[11].num_usptps = (((2 as i32)) as u32);
__init[11].statetype = (((33 as i32)) as u32);
__init[11].pipe_id = (((1 as i32)) as u32);
__init[11].context_id = (0 as u32);
__init[11].location_id = (((3 as i32)) as u32);
__init[11].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_shared_const_registers))) as *const u32);
__init[11].regbase = (((43008 as i32)) as u32);
__init[12].cluster_id = (((3 as i32)) as u32);
__init[12].slice_region = (((1 as i32)) as u32);
__init[12].num_sps = (((1 as i32)) as u32);
__init[12].num_usptps = (((2 as i32)) as u32);
__init[12].statetype = (((33 as i32)) as u32);
__init[12].pipe_id = (((2 as i32)) as u32);
__init[12].context_id = (0 as u32);
__init[12].location_id = (0 as u32);
__init[12].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_registers))) as *const u32);
__init[12].regbase = (((43008 as i32)) as u32);
__init[13].cluster_id = (((3 as i32)) as u32);
__init[13].slice_region = (((1 as i32)) as u32);
__init[13].num_sps = (((1 as i32)) as u32);
__init[13].num_usptps = (((2 as i32)) as u32);
__init[13].statetype = (((33 as i32)) as u32);
__init[13].pipe_id = (((2 as i32)) as u32);
__init[13].context_id = (0 as u32);
__init[13].location_id = (0 as u32);
__init[13].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_cctx_registers))) as *const u32);
__init[13].regbase = (((43008 as i32)) as u32);
__init[14].cluster_id = (((3 as i32)) as u32);
__init[14].slice_region = (((1 as i32)) as u32);
__init[14].num_sps = (((1 as i32)) as u32);
__init[14].num_usptps = (((2 as i32)) as u32);
__init[14].statetype = (((33 as i32)) as u32);
__init[14].pipe_id = (((2 as i32)) as u32);
__init[14].context_id = (0 as u32);
__init[14].location_id = (0 as u32);
__init[14].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_shared_const_registers))) as *const u32);
__init[14].regbase = (((43008 as i32)) as u32);
__init[15].cluster_id = (((3 as i32)) as u32);
__init[15].slice_region = (((1 as i32)) as u32);
__init[15].num_sps = (((1 as i32)) as u32);
__init[15].num_usptps = (((2 as i32)) as u32);
__init[15].statetype = (((33 as i32)) as u32);
__init[15].pipe_id = (((2 as i32)) as u32);
__init[15].context_id = (0 as u32);
__init[15].location_id = (((2 as i32)) as u32);
__init[15].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_registers))) as *const u32);
__init[15].regbase = (((43008 as i32)) as u32);
__init[16].cluster_id = (((3 as i32)) as u32);
__init[16].slice_region = (((1 as i32)) as u32);
__init[16].num_sps = (((1 as i32)) as u32);
__init[16].num_usptps = (((2 as i32)) as u32);
__init[16].statetype = (((33 as i32)) as u32);
__init[16].pipe_id = (((2 as i32)) as u32);
__init[16].context_id = (0 as u32);
__init[16].location_id = (((2 as i32)) as u32);
__init[16].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_cctx_registers))) as *const u32);
__init[16].regbase = (((43008 as i32)) as u32);
__init[17].cluster_id = (((3 as i32)) as u32);
__init[17].slice_region = (((1 as i32)) as u32);
__init[17].num_sps = (((1 as i32)) as u32);
__init[17].num_usptps = (((2 as i32)) as u32);
__init[17].statetype = (((33 as i32)) as u32);
__init[17].pipe_id = (((2 as i32)) as u32);
__init[17].context_id = (0 as u32);
__init[17].location_id = (((3 as i32)) as u32);
__init[17].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_registers))) as *const u32);
__init[17].regbase = (((43008 as i32)) as u32);
__init[18].cluster_id = (((3 as i32)) as u32);
__init[18].slice_region = (((1 as i32)) as u32);
__init[18].num_sps = (((1 as i32)) as u32);
__init[18].num_usptps = (((2 as i32)) as u32);
__init[18].statetype = (((33 as i32)) as u32);
__init[18].pipe_id = (((2 as i32)) as u32);
__init[18].context_id = (0 as u32);
__init[18].location_id = (((3 as i32)) as u32);
__init[18].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_shared_const_registers))) as *const u32);
__init[18].regbase = (((43008 as i32)) as u32);
__init[19].cluster_id = (((3 as i32)) as u32);
__init[19].slice_region = (((1 as i32)) as u32);
__init[19].num_sps = (((1 as i32)) as u32);
__init[19].num_usptps = (((2 as i32)) as u32);
__init[19].statetype = (((35 as i32)) as u32);
__init[19].pipe_id = (((1 as i32)) as u32);
__init[19].context_id = (((1 as i32)) as u32);
__init[19].location_id = (0 as u32);
__init[19].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_registers))) as *const u32);
__init[19].regbase = (((43008 as i32)) as u32);
__init[20].cluster_id = (((3 as i32)) as u32);
__init[20].slice_region = (((1 as i32)) as u32);
__init[20].num_sps = (((1 as i32)) as u32);
__init[20].num_usptps = (((2 as i32)) as u32);
__init[20].statetype = (((35 as i32)) as u32);
__init[20].pipe_id = (((1 as i32)) as u32);
__init[20].context_id = (((1 as i32)) as u32);
__init[20].location_id = (0 as u32);
__init[20].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_cctx_registers))) as *const u32);
__init[20].regbase = (((43008 as i32)) as u32);
__init[21].cluster_id = (((3 as i32)) as u32);
__init[21].slice_region = (((1 as i32)) as u32);
__init[21].num_sps = (((1 as i32)) as u32);
__init[21].num_usptps = (((2 as i32)) as u32);
__init[21].statetype = (((35 as i32)) as u32);
__init[21].pipe_id = (((1 as i32)) as u32);
__init[21].context_id = (((1 as i32)) as u32);
__init[21].location_id = (0 as u32);
__init[21].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_shared_const_registers))) as *const u32);
__init[21].regbase = (((43008 as i32)) as u32);
__init[22].cluster_id = (((3 as i32)) as u32);
__init[22].slice_region = (((1 as i32)) as u32);
__init[22].num_sps = (((1 as i32)) as u32);
__init[22].num_usptps = (((2 as i32)) as u32);
__init[22].statetype = (((35 as i32)) as u32);
__init[22].pipe_id = (((1 as i32)) as u32);
__init[22].context_id = (((1 as i32)) as u32);
__init[22].location_id = (((2 as i32)) as u32);
__init[22].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_registers))) as *const u32);
__init[22].regbase = (((43008 as i32)) as u32);
__init[23].cluster_id = (((3 as i32)) as u32);
__init[23].slice_region = (((1 as i32)) as u32);
__init[23].num_sps = (((1 as i32)) as u32);
__init[23].num_usptps = (((2 as i32)) as u32);
__init[23].statetype = (((35 as i32)) as u32);
__init[23].pipe_id = (((1 as i32)) as u32);
__init[23].context_id = (((1 as i32)) as u32);
__init[23].location_id = (((2 as i32)) as u32);
__init[23].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_cctx_registers))) as *const u32);
__init[23].regbase = (((43008 as i32)) as u32);
__init[24].cluster_id = (((3 as i32)) as u32);
__init[24].slice_region = (((1 as i32)) as u32);
__init[24].num_sps = (((1 as i32)) as u32);
__init[24].num_usptps = (((2 as i32)) as u32);
__init[24].statetype = (((35 as i32)) as u32);
__init[24].pipe_id = (((1 as i32)) as u32);
__init[24].context_id = (((1 as i32)) as u32);
__init[24].location_id = (((3 as i32)) as u32);
__init[24].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_registers))) as *const u32);
__init[24].regbase = (((43008 as i32)) as u32);
__init[25].cluster_id = (((3 as i32)) as u32);
__init[25].slice_region = (((1 as i32)) as u32);
__init[25].num_sps = (((1 as i32)) as u32);
__init[25].num_usptps = (((2 as i32)) as u32);
__init[25].statetype = (((35 as i32)) as u32);
__init[25].pipe_id = (((2 as i32)) as u32);
__init[25].context_id = (((1 as i32)) as u32);
__init[25].location_id = (0 as u32);
__init[25].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_registers))) as *const u32);
__init[25].regbase = (((43008 as i32)) as u32);
__init[26].cluster_id = (((3 as i32)) as u32);
__init[26].slice_region = (((1 as i32)) as u32);
__init[26].num_sps = (((1 as i32)) as u32);
__init[26].num_usptps = (((2 as i32)) as u32);
__init[26].statetype = (((35 as i32)) as u32);
__init[26].pipe_id = (((2 as i32)) as u32);
__init[26].context_id = (((1 as i32)) as u32);
__init[26].location_id = (0 as u32);
__init[26].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_cctx_registers))) as *const u32);
__init[26].regbase = (((43008 as i32)) as u32);
__init[27].cluster_id = (((3 as i32)) as u32);
__init[27].slice_region = (((1 as i32)) as u32);
__init[27].num_sps = (((1 as i32)) as u32);
__init[27].num_usptps = (((2 as i32)) as u32);
__init[27].statetype = (((35 as i32)) as u32);
__init[27].pipe_id = (((2 as i32)) as u32);
__init[27].context_id = (((1 as i32)) as u32);
__init[27].location_id = (0 as u32);
__init[27].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_shared_const_registers))) as *const u32);
__init[27].regbase = (((43008 as i32)) as u32);
__init[28].cluster_id = (((3 as i32)) as u32);
__init[28].slice_region = (((1 as i32)) as u32);
__init[28].num_sps = (((1 as i32)) as u32);
__init[28].num_usptps = (((2 as i32)) as u32);
__init[28].statetype = (((35 as i32)) as u32);
__init[28].pipe_id = (((2 as i32)) as u32);
__init[28].context_id = (((1 as i32)) as u32);
__init[28].location_id = (((2 as i32)) as u32);
__init[28].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_registers))) as *const u32);
__init[28].regbase = (((43008 as i32)) as u32);
__init[29].cluster_id = (((3 as i32)) as u32);
__init[29].slice_region = (((1 as i32)) as u32);
__init[29].num_sps = (((1 as i32)) as u32);
__init[29].num_usptps = (((2 as i32)) as u32);
__init[29].statetype = (((35 as i32)) as u32);
__init[29].pipe_id = (((2 as i32)) as u32);
__init[29].context_id = (((1 as i32)) as u32);
__init[29].location_id = (((2 as i32)) as u32);
__init[29].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_cctx_registers))) as *const u32);
__init[29].regbase = (((43008 as i32)) as u32);
__init[30].cluster_id = (((3 as i32)) as u32);
__init[30].slice_region = (((1 as i32)) as u32);
__init[30].num_sps = (((1 as i32)) as u32);
__init[30].num_usptps = (((2 as i32)) as u32);
__init[30].statetype = (((35 as i32)) as u32);
__init[30].pipe_id = (((2 as i32)) as u32);
__init[30].context_id = (((1 as i32)) as u32);
__init[30].location_id = (((3 as i32)) as u32);
__init[30].regs = (((&raw const (gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_registers))) as *const u32);
__init[30].regbase = (((43008 as i32)) as u32);
__init[31].cluster_id = (((7 as i32)) as u32);
__init[31].slice_region = (((1 as i32)) as u32);
__init[31].num_sps = (((1 as i32)) as u32);
__init[31].num_usptps = (((2 as i32)) as u32);
__init[31].statetype = (((34 as i32)) as u32);
__init[31].pipe_id = (((1 as i32)) as u32);
__init[31].context_id = (0 as u32);
__init[31].location_id = (0 as u32);
__init[31].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_registers))) as *const u32);
__init[31].regbase = (((43008 as i32)) as u32);
__init[32].cluster_id = (((7 as i32)) as u32);
__init[32].slice_region = (((1 as i32)) as u32);
__init[32].num_sps = (((1 as i32)) as u32);
__init[32].num_usptps = (((2 as i32)) as u32);
__init[32].statetype = (((34 as i32)) as u32);
__init[32].pipe_id = (((1 as i32)) as u32);
__init[32].context_id = (0 as u32);
__init[32].location_id = (0 as u32);
__init[32].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_cctx_registers))) as *const u32);
__init[32].regbase = (((43008 as i32)) as u32);
__init[33].cluster_id = (((7 as i32)) as u32);
__init[33].slice_region = (((1 as i32)) as u32);
__init[33].num_sps = (((1 as i32)) as u32);
__init[33].num_usptps = (((2 as i32)) as u32);
__init[33].statetype = (((34 as i32)) as u32);
__init[33].pipe_id = (((1 as i32)) as u32);
__init[33].context_id = (0 as u32);
__init[33].location_id = (0 as u32);
__init[33].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_shared_const_registers))) as *const u32);
__init[33].regbase = (((43008 as i32)) as u32);
__init[34].cluster_id = (((7 as i32)) as u32);
__init[34].slice_region = (((1 as i32)) as u32);
__init[34].num_sps = (((1 as i32)) as u32);
__init[34].num_usptps = (((2 as i32)) as u32);
__init[34].statetype = (((34 as i32)) as u32);
__init[34].pipe_id = (((1 as i32)) as u32);
__init[34].context_id = (0 as u32);
__init[34].location_id = (((1 as i32)) as u32);
__init[34].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[34].regbase = (((43008 as i32)) as u32);
__init[35].cluster_id = (((7 as i32)) as u32);
__init[35].slice_region = (((1 as i32)) as u32);
__init[35].num_sps = (((1 as i32)) as u32);
__init[35].num_usptps = (((2 as i32)) as u32);
__init[35].statetype = (((34 as i32)) as u32);
__init[35].pipe_id = (((1 as i32)) as u32);
__init[35].context_id = (0 as u32);
__init[35].location_id = (((2 as i32)) as u32);
__init[35].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_registers))) as *const u32);
__init[35].regbase = (((43008 as i32)) as u32);
__init[36].cluster_id = (((7 as i32)) as u32);
__init[36].slice_region = (((1 as i32)) as u32);
__init[36].num_sps = (((1 as i32)) as u32);
__init[36].num_usptps = (((2 as i32)) as u32);
__init[36].statetype = (((34 as i32)) as u32);
__init[36].pipe_id = (((1 as i32)) as u32);
__init[36].context_id = (0 as u32);
__init[36].location_id = (((2 as i32)) as u32);
__init[36].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[36].regbase = (((43008 as i32)) as u32);
__init[37].cluster_id = (((7 as i32)) as u32);
__init[37].slice_region = (((1 as i32)) as u32);
__init[37].num_sps = (((1 as i32)) as u32);
__init[37].num_usptps = (((2 as i32)) as u32);
__init[37].statetype = (((34 as i32)) as u32);
__init[37].pipe_id = (((1 as i32)) as u32);
__init[37].context_id = (0 as u32);
__init[37].location_id = (((3 as i32)) as u32);
__init[37].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[37].regbase = (((43008 as i32)) as u32);
__init[38].cluster_id = (((7 as i32)) as u32);
__init[38].slice_region = (((1 as i32)) as u32);
__init[38].num_sps = (((1 as i32)) as u32);
__init[38].num_usptps = (((2 as i32)) as u32);
__init[38].statetype = (((34 as i32)) as u32);
__init[38].pipe_id = (((1 as i32)) as u32);
__init[38].context_id = (0 as u32);
__init[38].location_id = (((3 as i32)) as u32);
__init[38].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_shared_const_registers))) as *const u32);
__init[38].regbase = (((43008 as i32)) as u32);
__init[39].cluster_id = (((7 as i32)) as u32);
__init[39].slice_region = (((1 as i32)) as u32);
__init[39].num_sps = (((1 as i32)) as u32);
__init[39].num_usptps = (((2 as i32)) as u32);
__init[39].statetype = (((34 as i32)) as u32);
__init[39].pipe_id = (((3 as i32)) as u32);
__init[39].context_id = (0 as u32);
__init[39].location_id = (0 as u32);
__init[39].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_registers))) as *const u32);
__init[39].regbase = (((43008 as i32)) as u32);
__init[40].cluster_id = (((7 as i32)) as u32);
__init[40].slice_region = (((1 as i32)) as u32);
__init[40].num_sps = (((1 as i32)) as u32);
__init[40].num_usptps = (((2 as i32)) as u32);
__init[40].statetype = (((34 as i32)) as u32);
__init[40].pipe_id = (((3 as i32)) as u32);
__init[40].context_id = (0 as u32);
__init[40].location_id = (0 as u32);
__init[40].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_cctx_registers))) as *const u32);
__init[40].regbase = (((43008 as i32)) as u32);
__init[41].cluster_id = (((7 as i32)) as u32);
__init[41].slice_region = (((1 as i32)) as u32);
__init[41].num_sps = (((1 as i32)) as u32);
__init[41].num_usptps = (((2 as i32)) as u32);
__init[41].statetype = (((34 as i32)) as u32);
__init[41].pipe_id = (((3 as i32)) as u32);
__init[41].context_id = (0 as u32);
__init[41].location_id = (0 as u32);
__init[41].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_shared_const_registers))) as *const u32);
__init[41].regbase = (((43008 as i32)) as u32);
__init[42].cluster_id = (((7 as i32)) as u32);
__init[42].slice_region = (((1 as i32)) as u32);
__init[42].num_sps = (((1 as i32)) as u32);
__init[42].num_usptps = (((2 as i32)) as u32);
__init[42].statetype = (((34 as i32)) as u32);
__init[42].pipe_id = (((3 as i32)) as u32);
__init[42].context_id = (0 as u32);
__init[42].location_id = (((1 as i32)) as u32);
__init[42].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[42].regbase = (((43008 as i32)) as u32);
__init[43].cluster_id = (((7 as i32)) as u32);
__init[43].slice_region = (((1 as i32)) as u32);
__init[43].num_sps = (((1 as i32)) as u32);
__init[43].num_usptps = (((2 as i32)) as u32);
__init[43].statetype = (((34 as i32)) as u32);
__init[43].pipe_id = (((3 as i32)) as u32);
__init[43].context_id = (0 as u32);
__init[43].location_id = (((2 as i32)) as u32);
__init[43].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_sp_top_registers))) as *const u32);
__init[43].regbase = (((43008 as i32)) as u32);
__init[44].cluster_id = (((7 as i32)) as u32);
__init[44].slice_region = (((1 as i32)) as u32);
__init[44].num_sps = (((1 as i32)) as u32);
__init[44].num_usptps = (((2 as i32)) as u32);
__init[44].statetype = (((34 as i32)) as u32);
__init[44].pipe_id = (((3 as i32)) as u32);
__init[44].context_id = (0 as u32);
__init[44].location_id = (((2 as i32)) as u32);
__init[44].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[44].regbase = (((43008 as i32)) as u32);
__init[45].cluster_id = (((7 as i32)) as u32);
__init[45].slice_region = (((1 as i32)) as u32);
__init[45].num_sps = (((1 as i32)) as u32);
__init[45].num_usptps = (((2 as i32)) as u32);
__init[45].statetype = (((34 as i32)) as u32);
__init[45].pipe_id = (((3 as i32)) as u32);
__init[45].context_id = (0 as u32);
__init[45].location_id = (((3 as i32)) as u32);
__init[45].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_usptp_registers))) as *const u32);
__init[45].regbase = (((43008 as i32)) as u32);
__init[46].cluster_id = (((7 as i32)) as u32);
__init[46].slice_region = (((1 as i32)) as u32);
__init[46].num_sps = (((1 as i32)) as u32);
__init[46].num_usptps = (((2 as i32)) as u32);
__init[46].statetype = (((34 as i32)) as u32);
__init[46].pipe_id = (((3 as i32)) as u32);
__init[46].context_id = (0 as u32);
__init[46].location_id = (((3 as i32)) as u32);
__init[46].regs = (((&raw const (gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_usptp_shared_const_registers))) as *const u32);
__init[46].regbase = (((43008 as i32)) as u32);
__init[47].cluster_id = (((7 as i32)) as u32);
__init[47].slice_region = (((1 as i32)) as u32);
__init[47].num_sps = (((1 as i32)) as u32);
__init[47].num_usptps = (((2 as i32)) as u32);
__init[47].statetype = (((36 as i32)) as u32);
__init[47].pipe_id = (((1 as i32)) as u32);
__init[47].context_id = (((1 as i32)) as u32);
__init[47].location_id = (0 as u32);
__init[47].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_registers))) as *const u32);
__init[47].regbase = (((43008 as i32)) as u32);
__init[48].cluster_id = (((7 as i32)) as u32);
__init[48].slice_region = (((1 as i32)) as u32);
__init[48].num_sps = (((1 as i32)) as u32);
__init[48].num_usptps = (((2 as i32)) as u32);
__init[48].statetype = (((36 as i32)) as u32);
__init[48].pipe_id = (((1 as i32)) as u32);
__init[48].context_id = (((1 as i32)) as u32);
__init[48].location_id = (0 as u32);
__init[48].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_cctx_registers))) as *const u32);
__init[48].regbase = (((43008 as i32)) as u32);
__init[49].cluster_id = (((7 as i32)) as u32);
__init[49].slice_region = (((1 as i32)) as u32);
__init[49].num_sps = (((1 as i32)) as u32);
__init[49].num_usptps = (((2 as i32)) as u32);
__init[49].statetype = (((36 as i32)) as u32);
__init[49].pipe_id = (((1 as i32)) as u32);
__init[49].context_id = (((1 as i32)) as u32);
__init[49].location_id = (0 as u32);
__init[49].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_shared_const_registers))) as *const u32);
__init[49].regbase = (((43008 as i32)) as u32);
__init[50].cluster_id = (((7 as i32)) as u32);
__init[50].slice_region = (((1 as i32)) as u32);
__init[50].num_sps = (((1 as i32)) as u32);
__init[50].num_usptps = (((2 as i32)) as u32);
__init[50].statetype = (((36 as i32)) as u32);
__init[50].pipe_id = (((1 as i32)) as u32);
__init[50].context_id = (((1 as i32)) as u32);
__init[50].location_id = (((1 as i32)) as u32);
__init[50].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[50].regbase = (((43008 as i32)) as u32);
__init[51].cluster_id = (((7 as i32)) as u32);
__init[51].slice_region = (((1 as i32)) as u32);
__init[51].num_sps = (((1 as i32)) as u32);
__init[51].num_usptps = (((2 as i32)) as u32);
__init[51].statetype = (((36 as i32)) as u32);
__init[51].pipe_id = (((1 as i32)) as u32);
__init[51].context_id = (((1 as i32)) as u32);
__init[51].location_id = (((2 as i32)) as u32);
__init[51].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_registers))) as *const u32);
__init[51].regbase = (((43008 as i32)) as u32);
__init[52].cluster_id = (((7 as i32)) as u32);
__init[52].slice_region = (((1 as i32)) as u32);
__init[52].num_sps = (((1 as i32)) as u32);
__init[52].num_usptps = (((2 as i32)) as u32);
__init[52].statetype = (((36 as i32)) as u32);
__init[52].pipe_id = (((1 as i32)) as u32);
__init[52].context_id = (((1 as i32)) as u32);
__init[52].location_id = (((2 as i32)) as u32);
__init[52].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[52].regbase = (((43008 as i32)) as u32);
__init[53].cluster_id = (((7 as i32)) as u32);
__init[53].slice_region = (((1 as i32)) as u32);
__init[53].num_sps = (((1 as i32)) as u32);
__init[53].num_usptps = (((2 as i32)) as u32);
__init[53].statetype = (((36 as i32)) as u32);
__init[53].pipe_id = (((1 as i32)) as u32);
__init[53].context_id = (((1 as i32)) as u32);
__init[53].location_id = (((3 as i32)) as u32);
__init[53].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[53].regbase = (((43008 as i32)) as u32);
__init[54].cluster_id = (((7 as i32)) as u32);
__init[54].slice_region = (((1 as i32)) as u32);
__init[54].num_sps = (((1 as i32)) as u32);
__init[54].num_usptps = (((2 as i32)) as u32);
__init[54].statetype = (((37 as i32)) as u32);
__init[54].pipe_id = (((1 as i32)) as u32);
__init[54].context_id = (((2 as i32)) as u32);
__init[54].location_id = (((1 as i32)) as u32);
__init[54].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[54].regbase = (((43008 as i32)) as u32);
__init[55].cluster_id = (((7 as i32)) as u32);
__init[55].slice_region = (((1 as i32)) as u32);
__init[55].num_sps = (((1 as i32)) as u32);
__init[55].num_usptps = (((2 as i32)) as u32);
__init[55].statetype = (((37 as i32)) as u32);
__init[55].pipe_id = (((1 as i32)) as u32);
__init[55].context_id = (((2 as i32)) as u32);
__init[55].location_id = (((2 as i32)) as u32);
__init[55].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[55].regbase = (((43008 as i32)) as u32);
__init[56].cluster_id = (((7 as i32)) as u32);
__init[56].slice_region = (((1 as i32)) as u32);
__init[56].num_sps = (((1 as i32)) as u32);
__init[56].num_usptps = (((2 as i32)) as u32);
__init[56].statetype = (((38 as i32)) as u32);
__init[56].pipe_id = (((1 as i32)) as u32);
__init[56].context_id = (((3 as i32)) as u32);
__init[56].location_id = (((1 as i32)) as u32);
__init[56].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers))) as *const u32);
__init[56].regbase = (((43008 as i32)) as u32);
__init[57].cluster_id = (((7 as i32)) as u32);
__init[57].slice_region = (((1 as i32)) as u32);
__init[57].num_sps = (((1 as i32)) as u32);
__init[57].num_usptps = (((2 as i32)) as u32);
__init[57].statetype = (((38 as i32)) as u32);
__init[57].pipe_id = (((1 as i32)) as u32);
__init[57].context_id = (((3 as i32)) as u32);
__init[57].location_id = (((2 as i32)) as u32);
__init[57].regs = (((&raw const (gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers))) as *const u32);
__init[57].regbase = (((43008 as i32)) as u32);
__init[58].cluster_id = (((3 as i32)) as u32);
__init[58].slice_region = (((1 as i32)) as u32);
__init[58].num_sps = (((1 as i32)) as u32);
__init[58].num_usptps = (((2 as i32)) as u32);
__init[58].statetype = (((1 as i32)) as u32);
__init[58].pipe_id = (((1 as i32)) as u32);
__init[58].context_id = (0 as u32);
__init[58].location_id = (((3 as i32)) as u32);
__init[58].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_vs_usptp_registers))) as *const u32);
__init[58].regbase = (((45056 as i32)) as u32);
__init[59].cluster_id = (((3 as i32)) as u32);
__init[59].slice_region = (((1 as i32)) as u32);
__init[59].num_sps = (((1 as i32)) as u32);
__init[59].num_usptps = (((2 as i32)) as u32);
__init[59].statetype = (((1 as i32)) as u32);
__init[59].pipe_id = (((2 as i32)) as u32);
__init[59].context_id = (0 as u32);
__init[59].location_id = (((3 as i32)) as u32);
__init[59].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_bv_cluster_sp_vs_usptp_registers))) as *const u32);
__init[59].regbase = (((45056 as i32)) as u32);
__init[60].cluster_id = (((3 as i32)) as u32);
__init[60].slice_region = (((1 as i32)) as u32);
__init[60].num_sps = (((1 as i32)) as u32);
__init[60].num_usptps = (((2 as i32)) as u32);
__init[60].statetype = (((3 as i32)) as u32);
__init[60].pipe_id = (((1 as i32)) as u32);
__init[60].context_id = (((1 as i32)) as u32);
__init[60].location_id = (((3 as i32)) as u32);
__init[60].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_vs_usptp_registers))) as *const u32);
__init[60].regbase = (((45056 as i32)) as u32);
__init[61].cluster_id = (((3 as i32)) as u32);
__init[61].slice_region = (((1 as i32)) as u32);
__init[61].num_sps = (((1 as i32)) as u32);
__init[61].num_usptps = (((2 as i32)) as u32);
__init[61].statetype = (((3 as i32)) as u32);
__init[61].pipe_id = (((2 as i32)) as u32);
__init[61].context_id = (((1 as i32)) as u32);
__init[61].location_id = (((3 as i32)) as u32);
__init[61].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_bv_cluster_sp_vs_usptp_registers))) as *const u32);
__init[61].regbase = (((45056 as i32)) as u32);
__init[62].cluster_id = (((7 as i32)) as u32);
__init[62].slice_region = (((1 as i32)) as u32);
__init[62].num_sps = (((1 as i32)) as u32);
__init[62].num_usptps = (((2 as i32)) as u32);
__init[62].statetype = (((2 as i32)) as u32);
__init[62].pipe_id = (((1 as i32)) as u32);
__init[62].context_id = (0 as u32);
__init[62].location_id = (((3 as i32)) as u32);
__init[62].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[62].regbase = (((45056 as i32)) as u32);
__init[63].cluster_id = (((7 as i32)) as u32);
__init[63].slice_region = (((1 as i32)) as u32);
__init[63].num_sps = (((1 as i32)) as u32);
__init[63].num_usptps = (((2 as i32)) as u32);
__init[63].statetype = (((2 as i32)) as u32);
__init[63].pipe_id = (((3 as i32)) as u32);
__init[63].context_id = (0 as u32);
__init[63].location_id = (((3 as i32)) as u32);
__init[63].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_lpac_cluster_sp_ps_usptp_registers))) as *const u32);
__init[63].regbase = (((45056 as i32)) as u32);
__init[64].cluster_id = (((7 as i32)) as u32);
__init[64].slice_region = (((1 as i32)) as u32);
__init[64].num_sps = (((1 as i32)) as u32);
__init[64].num_usptps = (((2 as i32)) as u32);
__init[64].statetype = (((4 as i32)) as u32);
__init[64].pipe_id = (((1 as i32)) as u32);
__init[64].context_id = (((1 as i32)) as u32);
__init[64].location_id = (((3 as i32)) as u32);
__init[64].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[64].regbase = (((45056 as i32)) as u32);
__init[65].cluster_id = (((7 as i32)) as u32);
__init[65].slice_region = (((1 as i32)) as u32);
__init[65].num_sps = (((1 as i32)) as u32);
__init[65].num_usptps = (((2 as i32)) as u32);
__init[65].statetype = (((5 as i32)) as u32);
__init[65].pipe_id = (((1 as i32)) as u32);
__init[65].context_id = (((2 as i32)) as u32);
__init[65].location_id = (((3 as i32)) as u32);
__init[65].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[65].regbase = (((45056 as i32)) as u32);
__init[66].cluster_id = (((7 as i32)) as u32);
__init[66].slice_region = (((1 as i32)) as u32);
__init[66].num_sps = (((1 as i32)) as u32);
__init[66].num_usptps = (((2 as i32)) as u32);
__init[66].statetype = (((6 as i32)) as u32);
__init[66].pipe_id = (((1 as i32)) as u32);
__init[66].context_id = (((3 as i32)) as u32);
__init[66].location_id = (((3 as i32)) as u32);
__init[66].regs = (((&raw const (gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers))) as *const u32);
__init[66].regbase = (((45056 as i32)) as u32);
__init } };
    pub static gen8_3_0_non_context_sp_pipe_none_hlsq_dp_str_registers: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((44549 as i32)) as u32);
__init[1] = (((44549 as i32)) as u32);
__init[2] = (((44640 as i32)) as u32);
__init[3] = (((44645 as i32)) as u32);
__init[4] = (((44651 as i32)) as u32);
__init[5] = (((44652 as i32)) as u32);
__init[6] = (((44659 as i32)) as u32);
__init[7] = (((44661 as i32)) as u32);
__init[8] = (((44736 as i32)) as u32);
__init[9] = (((44741 as i32)) as u32);
__init[10] = (!((0 as u32)));
__init[11] = (!((0 as u32)));
__init } };
    pub static mut gen8_3_0_cp_indexed_reg_list: [gen8_cp_indexed_reg; 11] = unsafe { { let mut __init: [gen8_cp_indexed_reg; 11] = core::mem::zeroed();
__init[0].addr = (((2288 as i32)) as u32);
__init[0].data = (((2289 as i32)) as u32);
__init[0].slice_region = (0 as u32);
__init[0].pipe_id = (((1 as i32)) as u32);
__init[0].size = (((64 as i32)) as u32);
__init[1].addr = (((2288 as i32)) as u32);
__init[1].data = (((2289 as i32)) as u32);
__init[1].slice_region = (0 as u32);
__init[1].pipe_id = (((2 as i32)) as u32);
__init[1].size = (((64 as i32)) as u32);
__init[2].addr = (((2290 as i32)) as u32);
__init[2].data = (((2291 as i32)) as u32);
__init[2].slice_region = (0 as u32);
__init[2].pipe_id = (((1 as i32)) as u32);
__init[2].size = (((512 as i32)) as u32);
__init[3].addr = (((2290 as i32)) as u32);
__init[3].data = (((2291 as i32)) as u32);
__init[3].slice_region = (0 as u32);
__init[3].pipe_id = (((2 as i32)) as u32);
__init[3].size = (((512 as i32)) as u32);
__init[4].addr = (((2292 as i32)) as u32);
__init[4].data = (((2293 as i32)) as u32);
__init[4].slice_region = (0 as u32);
__init[4].pipe_id = (((1 as i32)) as u32);
__init[4].size = (((2048 as i32)) as u32);
__init[5].addr = (((2292 as i32)) as u32);
__init[5].data = (((2293 as i32)) as u32);
__init[5].slice_region = (0 as u32);
__init[5].pipe_id = (((2 as i32)) as u32);
__init[5].size = (((2048 as i32)) as u32);
__init[6].addr = (((2296 as i32)) as u32);
__init[6].data = (((2297 as i32)) as u32);
__init[6].slice_region = (0 as u32);
__init[6].pipe_id = (((1 as i32)) as u32);
__init[6].size = (((32768 as i32)) as u32);
__init[7].addr = (((2296 as i32)) as u32);
__init[7].data = (((2297 as i32)) as u32);
__init[7].slice_region = (0 as u32);
__init[7].pipe_id = (((2 as i32)) as u32);
__init[7].size = (((32768 as i32)) as u32);
__init[8].addr = (((2298 as i32)) as u32);
__init[8].data = (((2299 as i32)) as u32);
__init[8].slice_region = (0 as u32);
__init[8].pipe_id = (0 as u32);
__init[8].size = (((16640 as i32)) as u32);
__init[9].addr = (((2302 as i32)) as u32);
__init[9].data = (((2303 as i32)) as u32);
__init[9].slice_region = (0 as u32);
__init[9].pipe_id = (((6 as i32)) as u32);
__init[9].size = (((4352 as i32)) as u32);
__init[10].addr = (((2302 as i32)) as u32);
__init[10].data = (((2303 as i32)) as u32);
__init[10].slice_region = (0 as u32);
__init[10].pipe_id = (((7 as i32)) as u32);
__init[10].size = (((4352 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static gen8_3_0_snapshot_block_list: gen8_snapshot_block_list = unsafe { { let mut __init: gen8_snapshot_block_list = core::mem::zeroed();
__init.pre_crashdumper_regs = (((&raw mut (gen8_0_0_ahb_registers))) as *mut gen8_reg_list);
__init.num_pre_crashdumper_regs = (4 as u64);
__init.debugbus_blocks = (((&raw const (gen8_3_0_debugbus_blocks))) as *const u32);
__init.debugbus_blocks_len = (54 as u64);
__init.gbif_debugbus_blocks = (((&raw const (gen8_gbif_debugbus_blocks))) as *const u32);
__init.gbif_debugbus_blocks_len = (1 as u64);
__init.cx_debugbus_blocks = (((&raw const (gen8_cx_debugbus_blocks))) as *const u32);
__init.cx_debugbus_blocks_len = (3 as u64);
__init.external_core_regs = (((&raw mut (gen8_3_0_external_core_regs))) as *mut *const u32);
__init.num_external_core_regs = (10 as u64);
__init.gmu_cx_unsliced_regs = (((&raw const (gen8_3_0_gmu_registers))) as *const u32);
__init.gmu_gx_regs = (((&raw mut (gen8_3_0_gmu_gx_regs))) as *mut gen8_reg_list);
__init.num_gmu_gx_regs = (2 as u64);
__init.rscc_regs = (((&raw const (gen8_3_0_rscc_rsc_registers))) as *const u32);
__init.reg_list = (((&raw mut (gen8_0_0_reg_list))) as *mut gen8_reg_list);
__init.cx_misc_regs = (((&raw const (gen8_0_0_cx_misc_registers))) as *const u32);
__init.shader_blocks = (((&raw mut (gen8_3_0_shader_blocks))) as *mut gen8_shader_block);
__init.num_shader_blocks = (96 as u64);
__init.cp_clusters = (((&raw mut (gen8_3_0_cp_clusters))) as *mut gen8_cluster_registers);
__init.num_cp_clusters = (10 as u64);
__init.clusters = (((&raw mut (gen8_3_0_mvc_clusters))) as *mut gen8_cluster_registers);
__init.num_clusters = (48 as u64);
__init.sptp_clusters = (((&raw mut (gen8_3_0_sptp_clusters))) as *mut gen8_sptp_cluster_registers);
__init.num_sptp_clusters = (67 as u64);
__init.index_registers = (((&raw mut (gen8_3_0_cp_indexed_reg_list))) as *mut gen8_cp_indexed_reg);
__init.index_registers_len = (11 as u64);
__init.mempool_index_registers = (((&raw mut (gen8_0_0_cp_mempool_reg_list))) as *mut gen8_cp_indexed_reg);
__init.mempool_index_registers_len = (4 as u64);
__init } };
    pub static gen8_6_0_debugbus_blocks: [u32; 109] = unsafe { { let mut __init: [u32; 109] = core::mem::zeroed();
__init[0] = (((9 as i32)) as u32);
__init[1] = (((10 as i32)) as u32);
__init[2] = (((11 as i32)) as u32);
__init[3] = (((12 as i32)) as u32);
__init[4] = (((13 as i32)) as u32);
__init[5] = (((14 as i32)) as u32);
__init[6] = (((15 as i32)) as u32);
__init[7] = (((20 as i32)) as u32);
__init[8] = (((21 as i32)) as u32);
__init[9] = (((24 as i32)) as u32);
__init[10] = (((25 as i32)) as u32);
__init[11] = (((40 as i32)) as u32);
__init[12] = (((41 as i32)) as u32);
__init[13] = (((42 as i32)) as u32);
__init[14] = (((56 as i32)) as u32);
__init[15] = (((57 as i32)) as u32);
__init[16] = (((58 as i32)) as u32);
__init[17] = (((59 as i32)) as u32);
__init[18] = (((60 as i32)) as u32);
__init[19] = (((61 as i32)) as u32);
__init[20] = (((80 as i32)) as u32);
__init[21] = (((81 as i32)) as u32);
__init[22] = (((82 as i32)) as u32);
__init[23] = (((128 as i32)) as u32);
__init[24] = (((129 as i32)) as u32);
__init[25] = (((130 as i32)) as u32);
__init[26] = (((131 as i32)) as u32);
__init[27] = (((132 as i32)) as u32);
__init[28] = (((133 as i32)) as u32);
__init[29] = (((134 as i32)) as u32);
__init[30] = (((135 as i32)) as u32);
__init[31] = (((136 as i32)) as u32);
__init[32] = (((137 as i32)) as u32);
__init[33] = (((138 as i32)) as u32);
__init[34] = (((139 as i32)) as u32);
__init[35] = (((140 as i32)) as u32);
__init[36] = (((141 as i32)) as u32);
__init[37] = (((142 as i32)) as u32);
__init[38] = (((143 as i32)) as u32);
__init[39] = (((144 as i32)) as u32);
__init[40] = (((145 as i32)) as u32);
__init[41] = (((146 as i32)) as u32);
__init[42] = (((147 as i32)) as u32);
__init[43] = (((148 as i32)) as u32);
__init[44] = (((149 as i32)) as u32);
__init[45] = (((150 as i32)) as u32);
__init[46] = (((151 as i32)) as u32);
__init[47] = (((152 as i32)) as u32);
__init[48] = (((160 as i32)) as u32);
__init[49] = (((161 as i32)) as u32);
__init[50] = (((166 as i32)) as u32);
__init[51] = (((167 as i32)) as u32);
__init[52] = (((168 as i32)) as u32);
__init[53] = (((169 as i32)) as u32);
__init[54] = (((178 as i32)) as u32);
__init[55] = (((179 as i32)) as u32);
__init[56] = (((180 as i32)) as u32);
__init[57] = (((181 as i32)) as u32);
__init[58] = (((190 as i32)) as u32);
__init[59] = (((191 as i32)) as u32);
__init[60] = (((196 as i32)) as u32);
__init[61] = (((197 as i32)) as u32);
__init[62] = (((202 as i32)) as u32);
__init[63] = (((203 as i32)) as u32);
__init[64] = (((208 as i32)) as u32);
__init[65] = (((209 as i32)) as u32);
__init[66] = (((256 as i32)) as u32);
__init[67] = (((257 as i32)) as u32);
__init[68] = (((258 as i32)) as u32);
__init[69] = (((259 as i32)) as u32);
__init[70] = (((260 as i32)) as u32);
__init[71] = (((261 as i32)) as u32);
__init[72] = (((262 as i32)) as u32);
__init[73] = (((263 as i32)) as u32);
__init[74] = (((264 as i32)) as u32);
__init[75] = (((265 as i32)) as u32);
__init[76] = (((266 as i32)) as u32);
__init[77] = (((267 as i32)) as u32);
__init[78] = (((268 as i32)) as u32);
__init[79] = (((269 as i32)) as u32);
__init[80] = (((270 as i32)) as u32);
__init[81] = (((271 as i32)) as u32);
__init[82] = (((272 as i32)) as u32);
__init[83] = (((273 as i32)) as u32);
__init[84] = (((274 as i32)) as u32);
__init[85] = (((275 as i32)) as u32);
__init[86] = (((276 as i32)) as u32);
__init[87] = (((277 as i32)) as u32);
__init[88] = (((278 as i32)) as u32);
__init[89] = (((279 as i32)) as u32);
__init[90] = (((280 as i32)) as u32);
__init[91] = (((288 as i32)) as u32);
__init[92] = (((289 as i32)) as u32);
__init[93] = (((294 as i32)) as u32);
__init[94] = (((295 as i32)) as u32);
__init[95] = (((296 as i32)) as u32);
__init[96] = (((297 as i32)) as u32);
__init[97] = (((306 as i32)) as u32);
__init[98] = (((307 as i32)) as u32);
__init[99] = (((308 as i32)) as u32);
__init[100] = (((309 as i32)) as u32);
__init[101] = (((318 as i32)) as u32);
__init[102] = (((319 as i32)) as u32);
__init[103] = (((324 as i32)) as u32);
__init[104] = (((325 as i32)) as u32);
__init[105] = (((330 as i32)) as u32);
__init[106] = (((331 as i32)) as u32);
__init[107] = (((336 as i32)) as u32);
__init[108] = (((337 as i32)) as u32);
__init } };
    pub static mut gen8_6_0_external_core_regs: [*const u32; 6] = unsafe { { let mut __init: [*const u32; 6] = core::mem::zeroed();
__init[0] = (((&raw const (gen8_0_0_gdpm_lkg_registers))) as *const u32);
__init[1] = (((&raw const (gen8_0_0_gpu_cc_ahb2phy_broadcast_swman_registers))) as *const u32);
__init[2] = (((&raw const (gen8_0_0_gpu_cc_ahb2phy_swman_registers))) as *const u32);
__init[3] = (((&raw const (gen8_6_0_gpu_cc_gpu_cc_reg_registers))) as *const u32);
__init[4] = (((&raw const (gen8_6_0_gpu_cc_pll0_cm_pll_lucid_ole_registers))) as *const u32);
__init[5] = (((&raw const (gen8_6_0_cpr_registers))) as *const u32);
__init } };
    pub static gen8_6_0_gpu_cc_gpu_cc_reg_registers: [u32; 58] = unsafe { { let mut __init: [u32; 58] = core::mem::zeroed();
__init[0] = (((152576 as i32)) as u32);
__init[1] = (((152580 as i32)) as u32);
__init[2] = (((153600 as i32)) as u32);
__init[3] = (((153604 as i32)) as u32);
__init[4] = (((154624 as i32)) as u32);
__init[5] = (((154628 as i32)) as u32);
__init[6] = (((155648 as i32)) as u32);
__init[7] = (((155652 as i32)) as u32);
__init[8] = (((156672 as i32)) as u32);
__init[9] = (((156678 as i32)) as u32);
__init[10] = (((156693 as i32)) as u32);
__init[11] = (((156696 as i32)) as u32);
__init[12] = (((156700 as i32)) as u32);
__init[13] = (((156701 as i32)) as u32);
__init[14] = (((156703 as i32)) as u32);
__init[15] = (((156727 as i32)) as u32);
__init[16] = (((156729 as i32)) as u32);
__init[17] = (((156730 as i32)) as u32);
__init[18] = (((156732 as i32)) as u32);
__init[19] = (((156735 as i32)) as u32);
__init[20] = (((156739 as i32)) as u32);
__init[21] = (((156740 as i32)) as u32);
__init[22] = (((156792 as i32)) as u32);
__init[23] = (((156794 as i32)) as u32);
__init[24] = (((156809 as i32)) as u32);
__init[25] = (((156810 as i32)) as u32);
__init[26] = (((156828 as i32)) as u32);
__init[27] = (((156830 as i32)) as u32);
__init[28] = (((156832 as i32)) as u32);
__init[29] = (((156833 as i32)) as u32);
__init[30] = (((156869 as i32)) as u32);
__init[31] = (((156871 as i32)) as u32);
__init[32] = (((156904 as i32)) as u32);
__init[33] = (((156906 as i32)) as u32);
__init[34] = (((156921 as i32)) as u32);
__init[35] = (((156924 as i32)) as u32);
__init[36] = (((156939 as i32)) as u32);
__init[37] = (((156939 as i32)) as u32);
__init[38] = (((156956 as i32)) as u32);
__init[39] = (((156958 as i32)) as u32);
__init[40] = (((156992 as i32)) as u32);
__init[41] = (((157003 as i32)) as u32);
__init[42] = (((157012 as i32)) as u32);
__init[43] = (((157014 as i32)) as u32);
__init[44] = (((157016 as i32)) as u32);
__init[45] = (((157020 as i32)) as u32);
__init[46] = (((157022 as i32)) as u32);
__init[47] = (((157023 as i32)) as u32);
__init[48] = (((157027 as i32)) as u32);
__init[49] = (((157027 as i32)) as u32);
__init[50] = (((157037 as i32)) as u32);
__init[51] = (((157043 as i32)) as u32);
__init[52] = (((157046 as i32)) as u32);
__init[53] = (((157046 as i32)) as u32);
__init[54] = (((157048 as i32)) as u32);
__init[55] = (((157050 as i32)) as u32);
__init[56] = (!((0 as u32)));
__init[57] = (!((0 as u32)));
__init } };
    pub static gen8_6_0_gpu_cc_pll0_cm_pll_lucid_ole_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((147456 as i32)) as u32);
__init[1] = (((147471 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_6_0_cpr_registers: [u32; 46] = unsafe { { let mut __init: [u32; 46] = core::mem::zeroed();
__init[0] = (((157696 as i32)) as u32);
__init[1] = (((157701 as i32)) as u32);
__init[2] = (((157704 as i32)) as u32);
__init[3] = (((157709 as i32)) as u32);
__init[4] = (((157716 as i32)) as u32);
__init[5] = (((157717 as i32)) as u32);
__init[6] = (((157724 as i32)) as u32);
__init[7] = (((157724 as i32)) as u32);
__init[8] = (((157728 as i32)) as u32);
__init[9] = (((157753 as i32)) as u32);
__init[10] = (((157760 as i32)) as u32);
__init[11] = (((157761 as i32)) as u32);
__init[12] = (((157768 as i32)) as u32);
__init[13] = (((157769 as i32)) as u32);
__init[14] = (((157776 as i32)) as u32);
__init[15] = (((157777 as i32)) as u32);
__init[16] = (((157824 as i32)) as u32);
__init[17] = (((157858 as i32)) as u32);
__init[18] = (((158080 as i32)) as u32);
__init[19] = (((158128 as i32)) as u32);
__init[20] = (((158144 as i32)) as u32);
__init[21] = (((158146 as i32)) as u32);
__init[22] = (((158150 as i32)) as u32);
__init[23] = (((158152 as i32)) as u32);
__init[24] = (((158176 as i32)) as u32);
__init[25] = (((158190 as i32)) as u32);
__init[26] = (((158203 as i32)) as u32);
__init[27] = (((158207 as i32)) as u32);
__init[28] = (((158210 as i32)) as u32);
__init[29] = (((158215 as i32)) as u32);
__init[30] = (((158217 as i32)) as u32);
__init[31] = (((158219 as i32)) as u32);
__init[32] = (((158224 as i32)) as u32);
__init[33] = (((158479 as i32)) as u32);
__init[34] = (((160832 as i32)) as u32);
__init[35] = (((160833 as i32)) as u32);
__init[36] = (((160836 as i32)) as u32);
__init[37] = (((160836 as i32)) as u32);
__init[38] = (((160896 as i32)) as u32);
__init[39] = (((160930 as i32)) as u32);
__init[40] = (((160940 as i32)) as u32);
__init[41] = (((160964 as i32)) as u32);
__init[42] = (((160968 as i32)) as u32);
__init[43] = (((160986 as i32)) as u32);
__init[44] = (!((0 as u32)));
__init[45] = (!((0 as u32)));
__init } };
    pub static gen8_6_0_gmu_registers: [u32; 312] = unsafe { { let mut __init: [u32; 312] = core::mem::zeroed();
__init[0] = (((65537 as i32)) as u32);
__init[1] = (((65537 as i32)) as u32);
__init[2] = (((65539 as i32)) as u32);
__init[3] = (((65539 as i32)) as u32);
__init[4] = (((66561 as i32)) as u32);
__init[5] = (((66561 as i32)) as u32);
__init[6] = (((66563 as i32)) as u32);
__init[7] = (((66563 as i32)) as u32);
__init[8] = (((67585 as i32)) as u32);
__init[9] = (((67585 as i32)) as u32);
__init[10] = (((67587 as i32)) as u32);
__init[11] = (((67587 as i32)) as u32);
__init[12] = (((68609 as i32)) as u32);
__init[13] = (((68609 as i32)) as u32);
__init[14] = (((68611 as i32)) as u32);
__init[15] = (((68611 as i32)) as u32);
__init[16] = (((69633 as i32)) as u32);
__init[17] = (((69633 as i32)) as u32);
__init[18] = (((69635 as i32)) as u32);
__init[19] = (((69635 as i32)) as u32);
__init[20] = (((70657 as i32)) as u32);
__init[21] = (((70657 as i32)) as u32);
__init[22] = (((70659 as i32)) as u32);
__init[23] = (((70659 as i32)) as u32);
__init[24] = (((71681 as i32)) as u32);
__init[25] = (((71681 as i32)) as u32);
__init[26] = (((71683 as i32)) as u32);
__init[27] = (((71683 as i32)) as u32);
__init[28] = (((72705 as i32)) as u32);
__init[29] = (((72705 as i32)) as u32);
__init[30] = (((72707 as i32)) as u32);
__init[31] = (((72707 as i32)) as u32);
__init[32] = (((128000 as i32)) as u32);
__init[33] = (((128011 as i32)) as u32);
__init[34] = (((128015 as i32)) as u32);
__init[35] = (((128017 as i32)) as u32);
__init[36] = (((128256 as i32)) as u32);
__init[37] = (((128256 as i32)) as u32);
__init[38] = (((128263 as i32)) as u32);
__init[39] = (((128263 as i32)) as u32);
__init[40] = (((128265 as i32)) as u32);
__init[41] = (((128267 as i32)) as u32);
__init[42] = (((128768 as i32)) as u32);
__init[43] = (((128769 as i32)) as u32);
__init[44] = (((128772 as i32)) as u32);
__init[45] = (((128774 as i32)) as u32);
__init[46] = (((128776 as i32)) as u32);
__init[47] = (((128777 as i32)) as u32);
__init[48] = (((128780 as i32)) as u32);
__init[49] = (((128781 as i32)) as u32);
__init[50] = (((128784 as i32)) as u32);
__init[51] = (((128785 as i32)) as u32);
__init[52] = (((128787 as i32)) as u32);
__init[53] = (((128790 as i32)) as u32);
__init[54] = (((128792 as i32)) as u32);
__init[55] = (((128797 as i32)) as u32);
__init[56] = (((128800 as i32)) as u32);
__init[57] = (((128805 as i32)) as u32);
__init[58] = (((128809 as i32)) as u32);
__init[59] = (((128809 as i32)) as u32);
__init[60] = (((128816 as i32)) as u32);
__init[61] = (((128839 as i32)) as u32);
__init[62] = (((128848 as i32)) as u32);
__init[63] = (((128858 as i32)) as u32);
__init[64] = (((128860 as i32)) as u32);
__init[65] = (((128860 as i32)) as u32);
__init[66] = (((128896 as i32)) as u32);
__init[67] = (((128897 as i32)) as u32);
__init[68] = (((128900 as i32)) as u32);
__init[69] = (((128907 as i32)) as u32);
__init[70] = (((128912 as i32)) as u32);
__init[71] = (((128919 as i32)) as u32);
__init[72] = (((128928 as i32)) as u32);
__init[73] = (((128935 as i32)) as u32);
__init[74] = (((128944 as i32)) as u32);
__init[75] = (((128951 as i32)) as u32);
__init[76] = (((128992 as i32)) as u32);
__init[77] = (((128993 as i32)) as u32);
__init[78] = (((128996 as i32)) as u32);
__init[79] = (((128997 as i32)) as u32);
__init[80] = (((129000 as i32)) as u32);
__init[81] = (((129001 as i32)) as u32);
__init[82] = (((129004 as i32)) as u32);
__init[83] = (((129005 as i32)) as u32);
__init[84] = (((129024 as i32)) as u32);
__init[85] = (((129028 as i32)) as u32);
__init[86] = (((129031 as i32)) as u32);
__init[87] = (((129032 as i32)) as u32);
__init[88] = (((129035 as i32)) as u32);
__init[89] = (((129036 as i32)) as u32);
__init[90] = (((129039 as i32)) as u32);
__init[91] = (((129039 as i32)) as u32);
__init[92] = (((129041 as i32)) as u32);
__init[93] = (((129041 as i32)) as u32);
__init[94] = (((129043 as i32)) as u32);
__init[95] = (((129047 as i32)) as u32);
__init[96] = (((129049 as i32)) as u32);
__init[97] = (((129052 as i32)) as u32);
__init[98] = (((129060 as i32)) as u32);
__init[99] = (((129072 as i32)) as u32);
__init[100] = (((129088 as i32)) as u32);
__init[101] = (((129090 as i32)) as u32);
__init[102] = (((129096 as i32)) as u32);
__init[103] = (((129096 as i32)) as u32);
__init[104] = (((129100 as i32)) as u32);
__init[105] = (((129100 as i32)) as u32);
__init[106] = (((129104 as i32)) as u32);
__init[107] = (((129104 as i32)) as u32);
__init[108] = (((129112 as i32)) as u32);
__init[109] = (((129113 as i32)) as u32);
__init[110] = (((129128 as i32)) as u32);
__init[111] = (((129129 as i32)) as u32);
__init[112] = (((129144 as i32)) as u32);
__init[113] = (((129155 as i32)) as u32);
__init[114] = (((129328 as i32)) as u32);
__init[115] = (((129329 as i32)) as u32);
__init[116] = (((129332 as i32)) as u32);
__init[117] = (((129333 as i32)) as u32);
__init[118] = (((129336 as i32)) as u32);
__init[119] = (((129337 as i32)) as u32);
__init[120] = (((129340 as i32)) as u32);
__init[121] = (((129341 as i32)) as u32);
__init[122] = (((129344 as i32)) as u32);
__init[123] = (((129345 as i32)) as u32);
__init[124] = (((129347 as i32)) as u32);
__init[125] = (((129347 as i32)) as u32);
__init[126] = (((129352 as i32)) as u32);
__init[127] = (((129354 as i32)) as u32);
__init[128] = (((129359 as i32)) as u32);
__init[129] = (((129361 as i32)) as u32);
__init[130] = (((129364 as i32)) as u32);
__init[131] = (((129365 as i32)) as u32);
__init[132] = (((129373 as i32)) as u32);
__init[133] = (((129373 as i32)) as u32);
__init[134] = (((129378 as i32)) as u32);
__init[135] = (((129387 as i32)) as u32);
__init[136] = (((129392 as i32)) as u32);
__init[137] = (((129392 as i32)) as u32);
__init[138] = (((129404 as i32)) as u32);
__init[139] = (((129406 as i32)) as u32);
__init[140] = (((129408 as i32)) as u32);
__init[141] = (((129409 as i32)) as u32);
__init[142] = (((129412 as i32)) as u32);
__init[143] = (((129414 as i32)) as u32);
__init[144] = (((129426 as i32)) as u32);
__init[145] = (((129427 as i32)) as u32);
__init[146] = (((129430 as i32)) as u32);
__init[147] = (((129438 as i32)) as u32);
__init[148] = (((129472 as i32)) as u32);
__init[149] = (((129487 as i32)) as u32);
__init[150] = (((129520 as i32)) as u32);
__init[151] = (((129521 as i32)) as u32);
__init[152] = (((129528 as i32)) as u32);
__init[153] = (((129530 as i32)) as u32);
__init[154] = (((129532 as i32)) as u32);
__init[155] = (((129532 as i32)) as u32);
__init[156] = (((129536 as i32)) as u32);
__init[157] = (((129539 as i32)) as u32);
__init[158] = (((130048 as i32)) as u32);
__init[159] = (((130049 as i32)) as u32);
__init[160] = (((130052 as i32)) as u32);
__init[161] = (((130055 as i32)) as u32);
__init[162] = (((130064 as i32)) as u32);
__init[163] = (((130064 as i32)) as u32);
__init[164] = (((130068 as i32)) as u32);
__init[165] = (((130068 as i32)) as u32);
__init[166] = (((130072 as i32)) as u32);
__init[167] = (((130073 as i32)) as u32);
__init[168] = (((130080 as i32)) as u32);
__init[169] = (((130080 as i32)) as u32);
__init[170] = (((130084 as i32)) as u32);
__init[171] = (((130086 as i32)) as u32);
__init[172] = (((130096 as i32)) as u32);
__init[173] = (((130099 as i32)) as u32);
__init[174] = (((130104 as i32)) as u32);
__init[175] = (((130107 as i32)) as u32);
__init[176] = (((130112 as i32)) as u32);
__init[177] = (((130121 as i32)) as u32);
__init[178] = (((130128 as i32)) as u32);
__init[179] = (((130137 as i32)) as u32);
__init[180] = (((130144 as i32)) as u32);
__init[181] = (((130175 as i32)) as u32);
__init[182] = (((130208 as i32)) as u32);
__init[183] = (((130287 as i32)) as u32);
__init[184] = (((131072 as i32)) as u32);
__init[185] = (((131079 as i32)) as u32);
__init[186] = (((131088 as i32)) as u32);
__init[187] = (((131093 as i32)) as u32);
__init[188] = (((131096 as i32)) as u32);
__init[189] = (((131098 as i32)) as u32);
__init[190] = (((131100 as i32)) as u32);
__init[191] = (((131101 as i32)) as u32);
__init[192] = (((131104 as i32)) as u32);
__init[193] = (((131105 as i32)) as u32);
__init[194] = (((131108 as i32)) as u32);
__init[195] = (((131109 as i32)) as u32);
__init[196] = (((131114 as i32)) as u32);
__init[197] = (((131116 as i32)) as u32);
__init[198] = (((131120 as i32)) as u32);
__init[199] = (((131121 as i32)) as u32);
__init[200] = (((131124 as i32)) as u32);
__init[201] = (((131126 as i32)) as u32);
__init[202] = (((131200 as i32)) as u32);
__init[203] = (((131207 as i32)) as u32);
__init[204] = (((131840 as i32)) as u32);
__init[205] = (((131841 as i32)) as u32);
__init[206] = (((131844 as i32)) as u32);
__init[207] = (((131845 as i32)) as u32);
__init[208] = (((131848 as i32)) as u32);
__init[209] = (((131852 as i32)) as u32);
__init[210] = (((131856 as i32)) as u32);
__init[211] = (((131860 as i32)) as u32);
__init[212] = (((131864 as i32)) as u32);
__init[213] = (((131866 as i32)) as u32);
__init[214] = (((131872 as i32)) as u32);
__init[215] = (((131874 as i32)) as u32);
__init[216] = (((131876 as i32)) as u32);
__init[217] = (((131878 as i32)) as u32);
__init[218] = (((131880 as i32)) as u32);
__init[219] = (((131882 as i32)) as u32);
__init[220] = (((131888 as i32)) as u32);
__init[221] = (((131891 as i32)) as u32);
__init[222] = (((131896 as i32)) as u32);
__init[223] = (((131896 as i32)) as u32);
__init[224] = (((131904 as i32)) as u32);
__init[225] = (((131920 as i32)) as u32);
__init[226] = (((131924 as i32)) as u32);
__init[227] = (((131931 as i32)) as u32);
__init[228] = (((131936 as i32)) as u32);
__init[229] = (((131943 as i32)) as u32);
__init[230] = (((131952 as i32)) as u32);
__init[231] = (((131959 as i32)) as u32);
__init[232] = (((145409 as i32)) as u32);
__init[233] = (((145409 as i32)) as u32);
__init[234] = (((145411 as i32)) as u32);
__init[235] = (((145411 as i32)) as u32);
__init[236] = (((145413 as i32)) as u32);
__init[237] = (((145413 as i32)) as u32);
__init[238] = (((145415 as i32)) as u32);
__init[239] = (((145415 as i32)) as u32);
__init[240] = (((145417 as i32)) as u32);
__init[241] = (((145417 as i32)) as u32);
__init[242] = (((145419 as i32)) as u32);
__init[243] = (((145419 as i32)) as u32);
__init[244] = (((145421 as i32)) as u32);
__init[245] = (((145421 as i32)) as u32);
__init[246] = (((145423 as i32)) as u32);
__init[247] = (((145423 as i32)) as u32);
__init[248] = (((145425 as i32)) as u32);
__init[249] = (((145425 as i32)) as u32);
__init[250] = (((145427 as i32)) as u32);
__init[251] = (((145427 as i32)) as u32);
__init[252] = (((145429 as i32)) as u32);
__init[253] = (((145429 as i32)) as u32);
__init[254] = (((145431 as i32)) as u32);
__init[255] = (((145431 as i32)) as u32);
__init[256] = (((145433 as i32)) as u32);
__init[257] = (((145433 as i32)) as u32);
__init[258] = (((145435 as i32)) as u32);
__init[259] = (((145435 as i32)) as u32);
__init[260] = (((145437 as i32)) as u32);
__init[261] = (((145437 as i32)) as u32);
__init[262] = (((145439 as i32)) as u32);
__init[263] = (((145440 as i32)) as u32);
__init[264] = (((145442 as i32)) as u32);
__init[265] = (((145442 as i32)) as u32);
__init[266] = (((145444 as i32)) as u32);
__init[267] = (((145444 as i32)) as u32);
__init[268] = (((145446 as i32)) as u32);
__init[269] = (((145446 as i32)) as u32);
__init[270] = (((145448 as i32)) as u32);
__init[271] = (((145448 as i32)) as u32);
__init[272] = (((145450 as i32)) as u32);
__init[273] = (((145450 as i32)) as u32);
__init[274] = (((145452 as i32)) as u32);
__init[275] = (((145452 as i32)) as u32);
__init[276] = (((145454 as i32)) as u32);
__init[277] = (((145454 as i32)) as u32);
__init[278] = (((145456 as i32)) as u32);
__init[279] = (((145456 as i32)) as u32);
__init[280] = (((145458 as i32)) as u32);
__init[281] = (((145458 as i32)) as u32);
__init[282] = (((145460 as i32)) as u32);
__init[283] = (((145460 as i32)) as u32);
__init[284] = (((145462 as i32)) as u32);
__init[285] = (((145462 as i32)) as u32);
__init[286] = (((145464 as i32)) as u32);
__init[287] = (((145464 as i32)) as u32);
__init[288] = (((145466 as i32)) as u32);
__init[289] = (((145466 as i32)) as u32);
__init[290] = (((145468 as i32)) as u32);
__init[291] = (((145468 as i32)) as u32);
__init[292] = (((145470 as i32)) as u32);
__init[293] = (((145470 as i32)) as u32);
__init[294] = (((145472 as i32)) as u32);
__init[295] = (((145479 as i32)) as u32);
__init[296] = (((146176 as i32)) as u32);
__init[297] = (((146177 as i32)) as u32);
__init[298] = (((146179 as i32)) as u32);
__init[299] = (((146179 as i32)) as u32);
__init[300] = (((146181 as i32)) as u32);
__init[301] = (((146190 as i32)) as u32);
__init[302] = (((146192 as i32)) as u32);
__init[303] = (((146195 as i32)) as u32);
__init[304] = (((146197 as i32)) as u32);
__init[305] = (((146198 as i32)) as u32);
__init[306] = (((146216 as i32)) as u32);
__init[307] = (((146216 as i32)) as u32);
__init[308] = (((146224 as i32)) as u32);
__init[309] = (((146224 as i32)) as u32);
__init[310] = (!((0 as u32)));
__init[311] = (!((0 as u32)));
__init } };
    pub static mut gen8_6_0_gmu_gx_registers: [gen8_reg_list; 7] = unsafe { { let mut __init: [gen8_reg_list; 7] = core::mem::zeroed();
__init[0].slice_region = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_gmugx_registers))) as *const u32);
__init[1].slice_region = (0 as u32);
__init[1].regs = (((&raw const (gen8_0_0_gx_clkctl_ahb2phy_broadcast_swman_registers))) as *const u32);
__init[2].slice_region = (0 as u32);
__init[2].regs = (((&raw const (gen8_0_0_gx_clkctl_ahb2phy_swman_registers))) as *const u32);
__init[3].slice_region = (0 as u32);
__init[3].regs = (((&raw const (gen8_6_0_gx_clkctl_pll0_cm_pll_lucid_ole_registers))) as *const u32);
__init[4].slice_region = (0 as u32);
__init[4].regs = (((&raw const (gen8_6_0_gx_clkctl_gx_clkctl_reg_registers))) as *const u32);
__init[5].slice_region = (0 as u32);
__init[5].regs = (((&raw const (gen8_6_0_acd_acd_registers))) as *const u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].regs = (((&raw const (gen8_0_0_gmugx_slice_registers))) as *const u32);
__init } };
    pub static gen8_6_0_gx_clkctl_pll0_cm_pll_lucid_ole_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((102400 as i32)) as u32);
__init[1] = (((102415 as i32)) as u32);
__init[2] = (!((0 as u32)));
__init[3] = (!((0 as u32)));
__init } };
    pub static gen8_6_0_gx_clkctl_gx_clkctl_reg_registers: [u32; 26] = unsafe { { let mut __init: [u32; 26] = core::mem::zeroed();
__init[0] = (((106496 as i32)) as u32);
__init[1] = (((106500 as i32)) as u32);
__init[2] = (((106504 as i32)) as u32);
__init[3] = (((106514 as i32)) as u32);
__init[4] = (((106516 as i32)) as u32);
__init[5] = (((106516 as i32)) as u32);
__init[6] = (((106519 as i32)) as u32);
__init[7] = (((106519 as i32)) as u32);
__init[8] = (((106521 as i32)) as u32);
__init[9] = (((106524 as i32)) as u32);
__init[10] = (((106530 as i32)) as u32);
__init[11] = (((106530 as i32)) as u32);
__init[12] = (((106532 as i32)) as u32);
__init[13] = (((106537 as i32)) as u32);
__init[14] = (((106559 as i32)) as u32);
__init[15] = (((106589 as i32)) as u32);
__init[16] = (((106592 as i32)) as u32);
__init[17] = (((106595 as i32)) as u32);
__init[18] = (((106597 as i32)) as u32);
__init[19] = (((106598 as i32)) as u32);
__init[20] = (((106600 as i32)) as u32);
__init[21] = (((106614 as i32)) as u32);
__init[22] = (((106616 as i32)) as u32);
__init[23] = (((106619 as i32)) as u32);
__init[24] = (!((0 as u32)));
__init[25] = (!((0 as u32)));
__init } };
    pub static gen8_6_0_acd_acd_registers: [u32; 22] = unsafe { { let mut __init: [u32; 22] = core::mem::zeroed();
__init[0] = (((107520 as i32)) as u32);
__init[1] = (((107542 as i32)) as u32);
__init[2] = (((107552 as i32)) as u32);
__init[3] = (((107565 as i32)) as u32);
__init[4] = (((107568 as i32)) as u32);
__init[5] = (((107569 as i32)) as u32);
__init[6] = (((107573 as i32)) as u32);
__init[7] = (((107573 as i32)) as u32);
__init[8] = (((107575 as i32)) as u32);
__init[9] = (((107575 as i32)) as u32);
__init[10] = (((107578 as i32)) as u32);
__init[11] = (((107578 as i32)) as u32);
__init[12] = (((107586 as i32)) as u32);
__init[13] = (((107586 as i32)) as u32);
__init[14] = (((107606 as i32)) as u32);
__init[15] = (((107608 as i32)) as u32);
__init[16] = (((107611 as i32)) as u32);
__init[17] = (((107613 as i32)) as u32);
__init[18] = (((107615 as i32)) as u32);
__init[19] = (((107618 as i32)) as u32);
__init[20] = (!((0 as u32)));
__init[21] = (!((0 as u32)));
__init } };
    pub static mut gen8_6_0_reg_list: [gen8_reg_list; 6] = unsafe { { let mut __init: [gen8_reg_list; 6] = core::mem::zeroed();
__init[0].slice_region = (0 as u32);
__init[0].regs = (((&raw const (gen8_6_0_gpu_registers))) as *const u32);
__init[1].slice_region = (((1 as i32)) as u32);
__init[1].regs = (((&raw const (gen8_6_0_gpu_slice_registers))) as *const u32);
__init[2].slice_region = (0 as u32);
__init[2].regs = (((&raw const (gen8_0_0_dbgc_registers))) as *const u32);
__init[3].slice_region = (((1 as i32)) as u32);
__init[3].regs = (((&raw const (gen8_0_0_dbgc_slice_registers))) as *const u32);
__init[4].slice_region = (0 as u32);
__init[4].regs = (((&raw const (gen8_0_0_cx_dbgc_registers))) as *const u32);
__init[5].slice_region = (0 as u32);
__init[5].regs = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
__init } };
    pub static gen8_6_0_gpu_registers: [u32; 238] = unsafe { { let mut __init: [u32; 238] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (0 as u32);
__init[2] = (((2 as i32)) as u32);
__init[3] = (((2 as i32)) as u32);
__init[4] = (((8 as i32)) as u32);
__init[5] = (((13 as i32)) as u32);
__init[6] = (((16 as i32)) as u32);
__init[7] = (((17 as i32)) as u32);
__init[8] = (((21 as i32)) as u32);
__init[9] = (((22 as i32)) as u32);
__init[10] = (((24 as i32)) as u32);
__init[11] = (((24 as i32)) as u32);
__init[12] = (((26 as i32)) as u32);
__init[13] = (((26 as i32)) as u32);
__init[14] = (((28 as i32)) as u32);
__init[15] = (((28 as i32)) as u32);
__init[16] = (((30 as i32)) as u32);
__init[17] = (((30 as i32)) as u32);
__init[18] = (((40 as i32)) as u32);
__init[19] = (((43 as i32)) as u32);
__init[20] = (((45 as i32)) as u32);
__init[21] = (((57 as i32)) as u32);
__init[22] = (((64 as i32)) as u32);
__init[23] = (((83 as i32)) as u32);
__init[24] = (((98 as i32)) as u32);
__init[25] = (((102 as i32)) as u32);
__init[26] = (((105 as i32)) as u32);
__init[27] = (((110 as i32)) as u32);
__init[28] = (((113 as i32)) as u32);
__init[29] = (((114 as i32)) as u32);
__init[30] = (((116 as i32)) as u32);
__init[31] = (((116 as i32)) as u32);
__init[32] = (((118 as i32)) as u32);
__init[33] = (((124 as i32)) as u32);
__init[34] = (((127 as i32)) as u32);
__init[35] = (((154 as i32)) as u32);
__init[36] = (((157 as i32)) as u32);
__init[37] = (((175 as i32)) as u32);
__init[38] = (((178 as i32)) as u32);
__init[39] = (((212 as i32)) as u32);
__init[40] = (((215 as i32)) as u32);
__init[41] = (((226 as i32)) as u32);
__init[42] = (((229 as i32)) as u32);
__init[43] = (((230 as i32)) as u32);
__init[44] = (((233 as i32)) as u32);
__init[45] = (((241 as i32)) as u32);
__init[46] = (((244 as i32)) as u32);
__init[47] = (((246 as i32)) as u32);
__init[48] = (((249 as i32)) as u32);
__init[49] = (((264 as i32)) as u32);
__init[50] = (((267 as i32)) as u32);
__init[51] = (((270 as i32)) as u32);
__init[52] = (((273 as i32)) as u32);
__init[53] = (((273 as i32)) as u32);
__init[54] = (((276 as i32)) as u32);
__init[55] = (((284 as i32)) as u32);
__init[56] = (((287 as i32)) as u32);
__init[57] = (((289 as i32)) as u32);
__init[58] = (((293 as i32)) as u32);
__init[59] = (((293 as i32)) as u32);
__init[60] = (((295 as i32)) as u32);
__init[61] = (((295 as i32)) as u32);
__init[62] = (((297 as i32)) as u32);
__init[63] = (((297 as i32)) as u32);
__init[64] = (((299 as i32)) as u32);
__init[65] = (((305 as i32)) as u32);
__init[66] = (((308 as i32)) as u32);
__init[67] = (((312 as i32)) as u32);
__init[68] = (((314 as i32)) as u32);
__init[69] = (((314 as i32)) as u32);
__init[70] = (((316 as i32)) as u32);
__init[71] = (((319 as i32)) as u32);
__init[72] = (((322 as i32)) as u32);
__init[73] = (((336 as i32)) as u32);
__init[74] = (((339 as i32)) as u32);
__init[75] = (((341 as i32)) as u32);
__init[76] = (((344 as i32)) as u32);
__init[77] = (((345 as i32)) as u32);
__init[78] = (((348 as i32)) as u32);
__init[79] = (((348 as i32)) as u32);
__init[80] = (((358 as i32)) as u32);
__init[81] = (((377 as i32)) as u32);
__init[82] = (((414 as i32)) as u32);
__init[83] = (((419 as i32)) as u32);
__init[84] = (((432 as i32)) as u32);
__init[85] = (((713 as i32)) as u32);
__init[86] = (((738 as i32)) as u32);
__init[87] = (((875 as i32)) as u32);
__init[88] = (((896 as i32)) as u32);
__init[89] = (((923 as i32)) as u32);
__init[90] = (((932 as i32)) as u32);
__init[91] = (((939 as i32)) as u32);
__init[92] = (((948 as i32)) as u32);
__init[93] = (((965 as i32)) as u32);
__init[94] = (((974 as i32)) as u32);
__init[95] = (((975 as i32)) as u32);
__init[96] = (((992 as i32)) as u32);
__init[97] = (((992 as i32)) as u32);
__init[98] = (((1008 as i32)) as u32);
__init[99] = (((1008 as i32)) as u32);
__init[100] = (((1088 as i32)) as u32);
__init[101] = (((1092 as i32)) as u32);
__init[102] = (((1120 as i32)) as u32);
__init[103] = (((1120 as i32)) as u32);
__init[104] = (((3074 as i32)) as u32);
__init[105] = (((3076 as i32)) as u32);
__init[106] = (((3078 as i32)) as u32);
__init[107] = (((3078 as i32)) as u32);
__init[108] = (((3088 as i32)) as u32);
__init[109] = (((3289 as i32)) as u32);
__init[110] = (((3296 as i32)) as u32);
__init[111] = (((3340 as i32)) as u32);
__init[112] = (((3568 as i32)) as u32);
__init[113] = (((3572 as i32)) as u32);
__init[114] = (((3585 as i32)) as u32);
__init[115] = (((3588 as i32)) as u32);
__init[116] = (((3590 as i32)) as u32);
__init[117] = (((3593 as i32)) as u32);
__init[118] = (((3598 as i32)) as u32);
__init[119] = (((3603 as i32)) as u32);
__init[120] = (((3605 as i32)) as u32);
__init[121] = (((3606 as i32)) as u32);
__init[122] = (((3616 as i32)) as u32);
__init[123] = (((3639 as i32)) as u32);
__init[124] = (((60416 as i32)) as u32);
__init[125] = (((60417 as i32)) as u32);
__init[126] = (((60421 as i32)) as u32);
__init[127] = (((60421 as i32)) as u32);
__init[128] = (((60423 as i32)) as u32);
__init[129] = (((60423 as i32)) as u32);
__init[130] = (((60426 as i32)) as u32);
__init[131] = (((60426 as i32)) as u32);
__init[132] = (((60434 as i32)) as u32);
__init[133] = (((60434 as i32)) as u32);
__init[134] = (((60454 as i32)) as u32);
__init[135] = (((60456 as i32)) as u32);
__init[136] = (((60459 as i32)) as u32);
__init[137] = (((60461 as i32)) as u32);
__init[138] = (((60463 as i32)) as u32);
__init[139] = (((60463 as i32)) as u32);
__init[140] = (((60480 as i32)) as u32);
__init[141] = (((60481 as i32)) as u32);
__init[142] = (((60485 as i32)) as u32);
__init[143] = (((60485 as i32)) as u32);
__init[144] = (((60487 as i32)) as u32);
__init[145] = (((60487 as i32)) as u32);
__init[146] = (((60490 as i32)) as u32);
__init[147] = (((60490 as i32)) as u32);
__init[148] = (((60498 as i32)) as u32);
__init[149] = (((60498 as i32)) as u32);
__init[150] = (((60518 as i32)) as u32);
__init[151] = (((60520 as i32)) as u32);
__init[152] = (((60523 as i32)) as u32);
__init[153] = (((60525 as i32)) as u32);
__init[154] = (((60527 as i32)) as u32);
__init[155] = (((60527 as i32)) as u32);
__init[156] = (((60544 as i32)) as u32);
__init[157] = (((60545 as i32)) as u32);
__init[158] = (((60549 as i32)) as u32);
__init[159] = (((60549 as i32)) as u32);
__init[160] = (((60551 as i32)) as u32);
__init[161] = (((60551 as i32)) as u32);
__init[162] = (((60554 as i32)) as u32);
__init[163] = (((60554 as i32)) as u32);
__init[164] = (((60562 as i32)) as u32);
__init[165] = (((60562 as i32)) as u32);
__init[166] = (((60582 as i32)) as u32);
__init[167] = (((60584 as i32)) as u32);
__init[168] = (((60587 as i32)) as u32);
__init[169] = (((60589 as i32)) as u32);
__init[170] = (((60591 as i32)) as u32);
__init[171] = (((60591 as i32)) as u32);
__init[172] = (((60608 as i32)) as u32);
__init[173] = (((60609 as i32)) as u32);
__init[174] = (((60613 as i32)) as u32);
__init[175] = (((60613 as i32)) as u32);
__init[176] = (((60615 as i32)) as u32);
__init[177] = (((60615 as i32)) as u32);
__init[178] = (((60618 as i32)) as u32);
__init[179] = (((60618 as i32)) as u32);
__init[180] = (((60626 as i32)) as u32);
__init[181] = (((60626 as i32)) as u32);
__init[182] = (((60646 as i32)) as u32);
__init[183] = (((60648 as i32)) as u32);
__init[184] = (((60651 as i32)) as u32);
__init[185] = (((60653 as i32)) as u32);
__init[186] = (((60655 as i32)) as u32);
__init[187] = (((60655 as i32)) as u32);
__init[188] = (((60672 as i32)) as u32);
__init[189] = (((60673 as i32)) as u32);
__init[190] = (((60677 as i32)) as u32);
__init[191] = (((60677 as i32)) as u32);
__init[192] = (((60679 as i32)) as u32);
__init[193] = (((60679 as i32)) as u32);
__init[194] = (((60682 as i32)) as u32);
__init[195] = (((60682 as i32)) as u32);
__init[196] = (((60690 as i32)) as u32);
__init[197] = (((60690 as i32)) as u32);
__init[198] = (((60710 as i32)) as u32);
__init[199] = (((60712 as i32)) as u32);
__init[200] = (((60715 as i32)) as u32);
__init[201] = (((60717 as i32)) as u32);
__init[202] = (((60719 as i32)) as u32);
__init[203] = (((60719 as i32)) as u32);
__init[204] = (((60736 as i32)) as u32);
__init[205] = (((60737 as i32)) as u32);
__init[206] = (((60741 as i32)) as u32);
__init[207] = (((60741 as i32)) as u32);
__init[208] = (((60743 as i32)) as u32);
__init[209] = (((60743 as i32)) as u32);
__init[210] = (((60746 as i32)) as u32);
__init[211] = (((60746 as i32)) as u32);
__init[212] = (((60754 as i32)) as u32);
__init[213] = (((60754 as i32)) as u32);
__init[214] = (((60774 as i32)) as u32);
__init[215] = (((60776 as i32)) as u32);
__init[216] = (((60779 as i32)) as u32);
__init[217] = (((60781 as i32)) as u32);
__init[218] = (((60783 as i32)) as u32);
__init[219] = (((60783 as i32)) as u32);
__init[220] = (((60800 as i32)) as u32);
__init[221] = (((60801 as i32)) as u32);
__init[222] = (((60805 as i32)) as u32);
__init[223] = (((60805 as i32)) as u32);
__init[224] = (((60807 as i32)) as u32);
__init[225] = (((60807 as i32)) as u32);
__init[226] = (((60810 as i32)) as u32);
__init[227] = (((60810 as i32)) as u32);
__init[228] = (((60818 as i32)) as u32);
__init[229] = (((60818 as i32)) as u32);
__init[230] = (((60838 as i32)) as u32);
__init[231] = (((60840 as i32)) as u32);
__init[232] = (((60843 as i32)) as u32);
__init[233] = (((60845 as i32)) as u32);
__init[234] = (((60847 as i32)) as u32);
__init[235] = (((60847 as i32)) as u32);
__init[236] = (!((0 as u32)));
__init[237] = (!((0 as u32)));
__init } };
    pub static gen8_6_0_gpu_slice_registers: [u32; 26] = unsafe { { let mut __init: [u32; 26] = core::mem::zeroed();
__init[0] = (((1280 as i32)) as u32);
__init[1] = (((1280 as i32)) as u32);
__init[2] = (((1411 as i32)) as u32);
__init[3] = (((1412 as i32)) as u32);
__init[4] = (((1414 as i32)) as u32);
__init[5] = (((1419 as i32)) as u32);
__init[6] = (((1423 as i32)) as u32);
__init[7] = (((1433 as i32)) as u32);
__init[8] = (((1440 as i32)) as u32);
__init[9] = (((1459 as i32)) as u32);
__init[10] = (((1472 as i32)) as u32);
__init[11] = (((1472 as i32)) as u32);
__init[12] = (((1474 as i32)) as u32);
__init[13] = (((1478 as i32)) as u32);
__init[14] = (((1504 as i32)) as u32);
__init[15] = (((1507 as i32)) as u32);
__init[16] = (((1516 as i32)) as u32);
__init[17] = (((1516 as i32)) as u32);
__init[18] = (((3841 as i32)) as u32);
__init[19] = (((3842 as i32)) as u32);
__init[20] = (((3844 as i32)) as u32);
__init[21] = (((3852 as i32)) as u32);
__init[22] = (((3872 as i32)) as u32);
__init[23] = (((3895 as i32)) as u32);
__init[24] = (!((0 as u32)));
__init[25] = (!((0 as u32)));
__init } };
    pub static mut gen8_6_0_shader_blocks: [gen8_shader_block; 99] = unsafe { { let mut __init: [gen8_shader_block; 99] = core::mem::zeroed();
__init[0].statetype = (((9 as i32)) as u32);
__init[0].size = (((512 as i32)) as u32);
__init[0].num_sps = (((2 as i32)) as u32);
__init[0].num_usptps = (((2 as i32)) as u32);
__init[0].pipeid = (((1 as i32)) as u32);
__init[0].location = (((3 as i32)) as u32);
__init[0].slice_region = (((1 as i32)) as u32);
__init[0].num_ctx = (((1 as i32)) as u32);
__init[1].statetype = (((10 as i32)) as u32);
__init[1].size = (((128 as i32)) as u32);
__init[1].num_sps = (((2 as i32)) as u32);
__init[1].num_usptps = (((2 as i32)) as u32);
__init[1].pipeid = (((1 as i32)) as u32);
__init[1].location = (((3 as i32)) as u32);
__init[1].slice_region = (((1 as i32)) as u32);
__init[1].num_ctx = (((1 as i32)) as u32);
__init[2].statetype = (((11 as i32)) as u32);
__init[2].size = (((128 as i32)) as u32);
__init[2].num_sps = (((2 as i32)) as u32);
__init[2].num_usptps = (((2 as i32)) as u32);
__init[2].pipeid = (((1 as i32)) as u32);
__init[2].location = (((3 as i32)) as u32);
__init[2].slice_region = (((1 as i32)) as u32);
__init[2].num_ctx = (((1 as i32)) as u32);
__init[3].statetype = (((31 as i32)) as u32);
__init[3].size = (((2048 as i32)) as u32);
__init[3].num_sps = (((2 as i32)) as u32);
__init[3].num_usptps = (((2 as i32)) as u32);
__init[3].pipeid = (((1 as i32)) as u32);
__init[3].location = (((3 as i32)) as u32);
__init[3].slice_region = (((1 as i32)) as u32);
__init[3].num_ctx = (((1 as i32)) as u32);
__init[4].statetype = (((39 as i32)) as u32);
__init[4].size = (((2048 as i32)) as u32);
__init[4].num_sps = (((2 as i32)) as u32);
__init[4].num_usptps = (((2 as i32)) as u32);
__init[4].pipeid = (((1 as i32)) as u32);
__init[4].location = (((3 as i32)) as u32);
__init[4].slice_region = (((1 as i32)) as u32);
__init[4].num_ctx = (((1 as i32)) as u32);
__init[5].statetype = (((40 as i32)) as u32);
__init[5].size = (((2048 as i32)) as u32);
__init[5].num_sps = (((2 as i32)) as u32);
__init[5].num_usptps = (((2 as i32)) as u32);
__init[5].pipeid = (((1 as i32)) as u32);
__init[5].location = (((3 as i32)) as u32);
__init[5].slice_region = (((1 as i32)) as u32);
__init[5].num_ctx = (((1 as i32)) as u32);
__init[6].statetype = (((41 as i32)) as u32);
__init[6].size = (((2048 as i32)) as u32);
__init[6].num_sps = (((2 as i32)) as u32);
__init[6].num_usptps = (((2 as i32)) as u32);
__init[6].pipeid = (((1 as i32)) as u32);
__init[6].location = (((3 as i32)) as u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].num_ctx = (((1 as i32)) as u32);
__init[7].statetype = (((42 as i32)) as u32);
__init[7].size = (((2048 as i32)) as u32);
__init[7].num_sps = (((2 as i32)) as u32);
__init[7].num_usptps = (((2 as i32)) as u32);
__init[7].pipeid = (((1 as i32)) as u32);
__init[7].location = (((3 as i32)) as u32);
__init[7].slice_region = (((1 as i32)) as u32);
__init[7].num_ctx = (((1 as i32)) as u32);
__init[8].statetype = (((43 as i32)) as u32);
__init[8].size = (((2048 as i32)) as u32);
__init[8].num_sps = (((2 as i32)) as u32);
__init[8].num_usptps = (((2 as i32)) as u32);
__init[8].pipeid = (((1 as i32)) as u32);
__init[8].location = (((3 as i32)) as u32);
__init[8].slice_region = (((1 as i32)) as u32);
__init[8].num_ctx = (((1 as i32)) as u32);
__init[9].statetype = (((44 as i32)) as u32);
__init[9].size = (((2048 as i32)) as u32);
__init[9].num_sps = (((2 as i32)) as u32);
__init[9].num_usptps = (((2 as i32)) as u32);
__init[9].pipeid = (((1 as i32)) as u32);
__init[9].location = (((3 as i32)) as u32);
__init[9].slice_region = (((1 as i32)) as u32);
__init[9].num_ctx = (((1 as i32)) as u32);
__init[10].statetype = (((45 as i32)) as u32);
__init[10].size = (((2048 as i32)) as u32);
__init[10].num_sps = (((2 as i32)) as u32);
__init[10].num_usptps = (((2 as i32)) as u32);
__init[10].pipeid = (((1 as i32)) as u32);
__init[10].location = (((3 as i32)) as u32);
__init[10].slice_region = (((1 as i32)) as u32);
__init[10].num_ctx = (((1 as i32)) as u32);
__init[11].statetype = (((46 as i32)) as u32);
__init[11].size = (((2048 as i32)) as u32);
__init[11].num_sps = (((2 as i32)) as u32);
__init[11].num_usptps = (((2 as i32)) as u32);
__init[11].pipeid = (((1 as i32)) as u32);
__init[11].location = (((3 as i32)) as u32);
__init[11].slice_region = (((1 as i32)) as u32);
__init[11].num_ctx = (((1 as i32)) as u32);
__init[12].statetype = (((47 as i32)) as u32);
__init[12].size = (((2048 as i32)) as u32);
__init[12].num_sps = (((2 as i32)) as u32);
__init[12].num_usptps = (((2 as i32)) as u32);
__init[12].pipeid = (((1 as i32)) as u32);
__init[12].location = (((3 as i32)) as u32);
__init[12].slice_region = (((1 as i32)) as u32);
__init[12].num_ctx = (((1 as i32)) as u32);
__init[13].statetype = (((48 as i32)) as u32);
__init[13].size = (((2048 as i32)) as u32);
__init[13].num_sps = (((2 as i32)) as u32);
__init[13].num_usptps = (((2 as i32)) as u32);
__init[13].pipeid = (((1 as i32)) as u32);
__init[13].location = (((3 as i32)) as u32);
__init[13].slice_region = (((1 as i32)) as u32);
__init[13].num_ctx = (((1 as i32)) as u32);
__init[14].statetype = (((49 as i32)) as u32);
__init[14].size = (((912 as i32)) as u32);
__init[14].num_sps = (((2 as i32)) as u32);
__init[14].num_usptps = (((2 as i32)) as u32);
__init[14].pipeid = (((1 as i32)) as u32);
__init[14].location = (((3 as i32)) as u32);
__init[14].slice_region = (((1 as i32)) as u32);
__init[14].num_ctx = (((1 as i32)) as u32);
__init[15].statetype = (((50 as i32)) as u32);
__init[15].size = (((2048 as i32)) as u32);
__init[15].num_sps = (((2 as i32)) as u32);
__init[15].num_usptps = (((2 as i32)) as u32);
__init[15].pipeid = (((1 as i32)) as u32);
__init[15].location = (((3 as i32)) as u32);
__init[15].slice_region = (((1 as i32)) as u32);
__init[15].num_ctx = (((1 as i32)) as u32);
__init[16].statetype = (((51 as i32)) as u32);
__init[16].size = (((2048 as i32)) as u32);
__init[16].num_sps = (((2 as i32)) as u32);
__init[16].num_usptps = (((2 as i32)) as u32);
__init[16].pipeid = (((1 as i32)) as u32);
__init[16].location = (((3 as i32)) as u32);
__init[16].slice_region = (((1 as i32)) as u32);
__init[16].num_ctx = (((1 as i32)) as u32);
__init[17].statetype = (((52 as i32)) as u32);
__init[17].size = (((256 as i32)) as u32);
__init[17].num_sps = (((2 as i32)) as u32);
__init[17].num_usptps = (((2 as i32)) as u32);
__init[17].pipeid = (((1 as i32)) as u32);
__init[17].location = (((3 as i32)) as u32);
__init[17].slice_region = (((1 as i32)) as u32);
__init[17].num_ctx = (((1 as i32)) as u32);
__init[18].statetype = (((53 as i32)) as u32);
__init[18].size = (((2048 as i32)) as u32);
__init[18].num_sps = (((2 as i32)) as u32);
__init[18].num_usptps = (((2 as i32)) as u32);
__init[18].pipeid = (((1 as i32)) as u32);
__init[18].location = (((3 as i32)) as u32);
__init[18].slice_region = (((1 as i32)) as u32);
__init[18].num_ctx = (((1 as i32)) as u32);
__init[19].statetype = (((54 as i32)) as u32);
__init[19].size = (((128 as i32)) as u32);
__init[19].num_sps = (((2 as i32)) as u32);
__init[19].num_usptps = (((2 as i32)) as u32);
__init[19].pipeid = (((1 as i32)) as u32);
__init[19].location = (((3 as i32)) as u32);
__init[19].slice_region = (((1 as i32)) as u32);
__init[19].num_ctx = (((1 as i32)) as u32);
__init[20].statetype = (((55 as i32)) as u32);
__init[20].size = (((128 as i32)) as u32);
__init[20].num_sps = (((2 as i32)) as u32);
__init[20].num_usptps = (((2 as i32)) as u32);
__init[20].pipeid = (((1 as i32)) as u32);
__init[20].location = (((3 as i32)) as u32);
__init[20].slice_region = (((1 as i32)) as u32);
__init[20].num_ctx = (((1 as i32)) as u32);
__init[21].statetype = (((56 as i32)) as u32);
__init[21].size = (((64 as i32)) as u32);
__init[21].num_sps = (((2 as i32)) as u32);
__init[21].num_usptps = (((2 as i32)) as u32);
__init[21].pipeid = (((1 as i32)) as u32);
__init[21].location = (((3 as i32)) as u32);
__init[21].slice_region = (((1 as i32)) as u32);
__init[21].num_ctx = (((1 as i32)) as u32);
__init[22].statetype = (((57 as i32)) as u32);
__init[22].size = (((512 as i32)) as u32);
__init[22].num_sps = (((2 as i32)) as u32);
__init[22].num_usptps = (((2 as i32)) as u32);
__init[22].pipeid = (((1 as i32)) as u32);
__init[22].location = (((3 as i32)) as u32);
__init[22].slice_region = (((1 as i32)) as u32);
__init[22].num_ctx = (((1 as i32)) as u32);
__init[23].statetype = (((58 as i32)) as u32);
__init[23].size = (((128 as i32)) as u32);
__init[23].num_sps = (((2 as i32)) as u32);
__init[23].num_usptps = (((2 as i32)) as u32);
__init[23].pipeid = (((1 as i32)) as u32);
__init[23].location = (((3 as i32)) as u32);
__init[23].slice_region = (((1 as i32)) as u32);
__init[23].num_ctx = (((1 as i32)) as u32);
__init[24].statetype = (((59 as i32)) as u32);
__init[24].size = (((2048 as i32)) as u32);
__init[24].num_sps = (((2 as i32)) as u32);
__init[24].num_usptps = (((2 as i32)) as u32);
__init[24].pipeid = (((1 as i32)) as u32);
__init[24].location = (((3 as i32)) as u32);
__init[24].slice_region = (((1 as i32)) as u32);
__init[24].num_ctx = (((1 as i32)) as u32);
__init[25].statetype = (((60 as i32)) as u32);
__init[25].size = (((2048 as i32)) as u32);
__init[25].num_sps = (((2 as i32)) as u32);
__init[25].num_usptps = (((2 as i32)) as u32);
__init[25].pipeid = (((1 as i32)) as u32);
__init[25].location = (((3 as i32)) as u32);
__init[25].slice_region = (((1 as i32)) as u32);
__init[25].num_ctx = (((1 as i32)) as u32);
__init[26].statetype = (((61 as i32)) as u32);
__init[26].size = (((2048 as i32)) as u32);
__init[26].num_sps = (((2 as i32)) as u32);
__init[26].num_usptps = (((2 as i32)) as u32);
__init[26].pipeid = (((1 as i32)) as u32);
__init[26].location = (((3 as i32)) as u32);
__init[26].slice_region = (((1 as i32)) as u32);
__init[26].num_ctx = (((1 as i32)) as u32);
__init[27].statetype = (((62 as i32)) as u32);
__init[27].size = (((2048 as i32)) as u32);
__init[27].num_sps = (((2 as i32)) as u32);
__init[27].num_usptps = (((2 as i32)) as u32);
__init[27].pipeid = (((1 as i32)) as u32);
__init[27].location = (((3 as i32)) as u32);
__init[27].slice_region = (((1 as i32)) as u32);
__init[27].num_ctx = (((1 as i32)) as u32);
__init[28].statetype = (((63 as i32)) as u32);
__init[28].size = (((2048 as i32)) as u32);
__init[28].num_sps = (((2 as i32)) as u32);
__init[28].num_usptps = (((2 as i32)) as u32);
__init[28].pipeid = (((1 as i32)) as u32);
__init[28].location = (((3 as i32)) as u32);
__init[28].slice_region = (((1 as i32)) as u32);
__init[28].num_ctx = (((1 as i32)) as u32);
__init[29].statetype = (((64 as i32)) as u32);
__init[29].size = (((1536 as i32)) as u32);
__init[29].num_sps = (((1 as i32)) as u32);
__init[29].num_usptps = (((1 as i32)) as u32);
__init[29].pipeid = (((1 as i32)) as u32);
__init[29].location = (0 as u32);
__init[29].slice_region = (0 as u32);
__init[29].num_ctx = (((1 as i32)) as u32);
__init[30].statetype = (((64 as i32)) as u32);
__init[30].size = (((32 as i32)) as u32);
__init[30].num_sps = (((1 as i32)) as u32);
__init[30].num_usptps = (((1 as i32)) as u32);
__init[30].pipeid = (((2 as i32)) as u32);
__init[30].location = (0 as u32);
__init[30].slice_region = (0 as u32);
__init[30].num_ctx = (((1 as i32)) as u32);
__init[31].statetype = (((65 as i32)) as u32);
__init[31].size = (((160 as i32)) as u32);
__init[31].num_sps = (((1 as i32)) as u32);
__init[31].num_usptps = (((1 as i32)) as u32);
__init[31].pipeid = (((1 as i32)) as u32);
__init[31].location = (0 as u32);
__init[31].slice_region = (0 as u32);
__init[31].num_ctx = (((1 as i32)) as u32);
__init[32].statetype = (((65 as i32)) as u32);
__init[32].size = (((12 as i32)) as u32);
__init[32].num_sps = (((1 as i32)) as u32);
__init[32].num_usptps = (((1 as i32)) as u32);
__init[32].pipeid = (((2 as i32)) as u32);
__init[32].location = (0 as u32);
__init[32].slice_region = (0 as u32);
__init[32].num_ctx = (((1 as i32)) as u32);
__init[33].statetype = (((65 as i32)) as u32);
__init[33].size = (((8 as i32)) as u32);
__init[33].num_sps = (((1 as i32)) as u32);
__init[33].num_usptps = (((1 as i32)) as u32);
__init[33].pipeid = (((3 as i32)) as u32);
__init[33].location = (0 as u32);
__init[33].slice_region = (0 as u32);
__init[33].num_ctx = (((1 as i32)) as u32);
__init[34].statetype = (((66 as i32)) as u32);
__init[34].size = (((72 as i32)) as u32);
__init[34].num_sps = (((1 as i32)) as u32);
__init[34].num_usptps = (((1 as i32)) as u32);
__init[34].pipeid = (((1 as i32)) as u32);
__init[34].location = (0 as u32);
__init[34].slice_region = (0 as u32);
__init[34].num_ctx = (((1 as i32)) as u32);
__init[35].statetype = (((66 as i32)) as u32);
__init[35].size = (((72 as i32)) as u32);
__init[35].num_sps = (((1 as i32)) as u32);
__init[35].num_usptps = (((1 as i32)) as u32);
__init[35].pipeid = (((2 as i32)) as u32);
__init[35].location = (0 as u32);
__init[35].slice_region = (0 as u32);
__init[35].num_ctx = (((1 as i32)) as u32);
__init[36].statetype = (((66 as i32)) as u32);
__init[36].size = (((32 as i32)) as u32);
__init[36].num_sps = (((1 as i32)) as u32);
__init[36].num_usptps = (((1 as i32)) as u32);
__init[36].pipeid = (((3 as i32)) as u32);
__init[36].location = (0 as u32);
__init[36].slice_region = (0 as u32);
__init[36].num_ctx = (((1 as i32)) as u32);
__init[37].statetype = (((67 as i32)) as u32);
__init[37].size = (((512 as i32)) as u32);
__init[37].num_sps = (((1 as i32)) as u32);
__init[37].num_usptps = (((1 as i32)) as u32);
__init[37].pipeid = (((1 as i32)) as u32);
__init[37].location = (0 as u32);
__init[37].slice_region = (0 as u32);
__init[37].num_ctx = (((1 as i32)) as u32);
__init[38].statetype = (((68 as i32)) as u32);
__init[38].size = (((1140 as i32)) as u32);
__init[38].num_sps = (((1 as i32)) as u32);
__init[38].num_usptps = (((1 as i32)) as u32);
__init[38].pipeid = (((1 as i32)) as u32);
__init[38].location = (0 as u32);
__init[38].slice_region = (0 as u32);
__init[38].num_ctx = (((1 as i32)) as u32);
__init[39].statetype = (((69 as i32)) as u32);
__init[39].size = (((256 as i32)) as u32);
__init[39].num_sps = (((1 as i32)) as u32);
__init[39].num_usptps = (((1 as i32)) as u32);
__init[39].pipeid = (((1 as i32)) as u32);
__init[39].location = (0 as u32);
__init[39].slice_region = (0 as u32);
__init[39].num_ctx = (((1 as i32)) as u32);
__init[40].statetype = (((69 as i32)) as u32);
__init[40].size = (((256 as i32)) as u32);
__init[40].num_sps = (((1 as i32)) as u32);
__init[40].num_usptps = (((1 as i32)) as u32);
__init[40].pipeid = (((2 as i32)) as u32);
__init[40].location = (0 as u32);
__init[40].slice_region = (0 as u32);
__init[40].num_ctx = (((1 as i32)) as u32);
__init[41].statetype = (((70 as i32)) as u32);
__init[41].size = (((256 as i32)) as u32);
__init[41].num_sps = (((1 as i32)) as u32);
__init[41].num_usptps = (((1 as i32)) as u32);
__init[41].pipeid = (((1 as i32)) as u32);
__init[41].location = (0 as u32);
__init[41].slice_region = (0 as u32);
__init[41].num_ctx = (((1 as i32)) as u32);
__init[42].statetype = (((71 as i32)) as u32);
__init[42].size = (((1024 as i32)) as u32);
__init[42].num_sps = (((1 as i32)) as u32);
__init[42].num_usptps = (((1 as i32)) as u32);
__init[42].pipeid = (((1 as i32)) as u32);
__init[42].location = (0 as u32);
__init[42].slice_region = (0 as u32);
__init[42].num_ctx = (((1 as i32)) as u32);
__init[43].statetype = (((71 as i32)) as u32);
__init[43].size = (((1024 as i32)) as u32);
__init[43].num_sps = (((1 as i32)) as u32);
__init[43].num_usptps = (((1 as i32)) as u32);
__init[43].pipeid = (((2 as i32)) as u32);
__init[43].location = (0 as u32);
__init[43].slice_region = (0 as u32);
__init[43].num_ctx = (((1 as i32)) as u32);
__init[44].statetype = (((72 as i32)) as u32);
__init[44].size = (((2048 as i32)) as u32);
__init[44].num_sps = (((1 as i32)) as u32);
__init[44].num_usptps = (((1 as i32)) as u32);
__init[44].pipeid = (((1 as i32)) as u32);
__init[44].location = (0 as u32);
__init[44].slice_region = (0 as u32);
__init[44].num_ctx = (((1 as i32)) as u32);
__init[45].statetype = (((73 as i32)) as u32);
__init[45].size = (((448 as i32)) as u32);
__init[45].num_sps = (((1 as i32)) as u32);
__init[45].num_usptps = (((1 as i32)) as u32);
__init[45].pipeid = (((1 as i32)) as u32);
__init[45].location = (0 as u32);
__init[45].slice_region = (0 as u32);
__init[45].num_ctx = (((1 as i32)) as u32);
__init[46].statetype = (((73 as i32)) as u32);
__init[46].size = (((448 as i32)) as u32);
__init[46].num_sps = (((1 as i32)) as u32);
__init[46].num_usptps = (((1 as i32)) as u32);
__init[46].pipeid = (((2 as i32)) as u32);
__init[46].location = (0 as u32);
__init[46].slice_region = (0 as u32);
__init[46].num_ctx = (((1 as i32)) as u32);
__init[47].statetype = (((74 as i32)) as u32);
__init[47].size = (((768 as i32)) as u32);
__init[47].num_sps = (((1 as i32)) as u32);
__init[47].num_usptps = (((1 as i32)) as u32);
__init[47].pipeid = (((1 as i32)) as u32);
__init[47].location = (0 as u32);
__init[47].slice_region = (0 as u32);
__init[47].num_ctx = (((1 as i32)) as u32);
__init[48].statetype = (((74 as i32)) as u32);
__init[48].size = (((384 as i32)) as u32);
__init[48].num_sps = (((1 as i32)) as u32);
__init[48].num_usptps = (((1 as i32)) as u32);
__init[48].pipeid = (((3 as i32)) as u32);
__init[48].location = (0 as u32);
__init[48].slice_region = (0 as u32);
__init[48].num_ctx = (((1 as i32)) as u32);
__init[49].statetype = (((75 as i32)) as u32);
__init[49].size = (((64 as i32)) as u32);
__init[49].num_sps = (((1 as i32)) as u32);
__init[49].num_usptps = (((1 as i32)) as u32);
__init[49].pipeid = (((1 as i32)) as u32);
__init[49].location = (0 as u32);
__init[49].slice_region = (0 as u32);
__init[49].num_ctx = (((1 as i32)) as u32);
__init[50].statetype = (((75 as i32)) as u32);
__init[50].size = (((64 as i32)) as u32);
__init[50].num_sps = (((1 as i32)) as u32);
__init[50].num_usptps = (((1 as i32)) as u32);
__init[50].pipeid = (((2 as i32)) as u32);
__init[50].location = (0 as u32);
__init[50].slice_region = (0 as u32);
__init[50].num_ctx = (((1 as i32)) as u32);
__init[51].statetype = (((76 as i32)) as u32);
__init[51].size = (((64 as i32)) as u32);
__init[51].num_sps = (((1 as i32)) as u32);
__init[51].num_usptps = (((1 as i32)) as u32);
__init[51].pipeid = (((1 as i32)) as u32);
__init[51].location = (0 as u32);
__init[51].slice_region = (0 as u32);
__init[51].num_ctx = (((1 as i32)) as u32);
__init[52].statetype = (((76 as i32)) as u32);
__init[52].size = (((64 as i32)) as u32);
__init[52].num_sps = (((1 as i32)) as u32);
__init[52].num_usptps = (((1 as i32)) as u32);
__init[52].pipeid = (((3 as i32)) as u32);
__init[52].location = (0 as u32);
__init[52].slice_region = (0 as u32);
__init[52].num_ctx = (((1 as i32)) as u32);
__init[53].statetype = (((77 as i32)) as u32);
__init[53].size = (((16 as i32)) as u32);
__init[53].num_sps = (((1 as i32)) as u32);
__init[53].num_usptps = (((1 as i32)) as u32);
__init[53].pipeid = (((1 as i32)) as u32);
__init[53].location = (0 as u32);
__init[53].slice_region = (0 as u32);
__init[53].num_ctx = (((1 as i32)) as u32);
__init[54].statetype = (((77 as i32)) as u32);
__init[54].size = (((16 as i32)) as u32);
__init[54].num_sps = (((1 as i32)) as u32);
__init[54].num_usptps = (((1 as i32)) as u32);
__init[54].pipeid = (((2 as i32)) as u32);
__init[54].location = (0 as u32);
__init[54].slice_region = (0 as u32);
__init[54].num_ctx = (((1 as i32)) as u32);
__init[55].statetype = (((78 as i32)) as u32);
__init[55].size = (((16 as i32)) as u32);
__init[55].num_sps = (((1 as i32)) as u32);
__init[55].num_usptps = (((1 as i32)) as u32);
__init[55].pipeid = (((1 as i32)) as u32);
__init[55].location = (0 as u32);
__init[55].slice_region = (0 as u32);
__init[55].num_ctx = (((1 as i32)) as u32);
__init[56].statetype = (((78 as i32)) as u32);
__init[56].size = (((16 as i32)) as u32);
__init[56].num_sps = (((1 as i32)) as u32);
__init[56].num_usptps = (((1 as i32)) as u32);
__init[56].pipeid = (((3 as i32)) as u32);
__init[56].location = (0 as u32);
__init[56].slice_region = (0 as u32);
__init[56].num_ctx = (((1 as i32)) as u32);
__init[57].statetype = (((79 as i32)) as u32);
__init[57].size = (((1344 as i32)) as u32);
__init[57].num_sps = (((1 as i32)) as u32);
__init[57].num_usptps = (((1 as i32)) as u32);
__init[57].pipeid = (((1 as i32)) as u32);
__init[57].location = (0 as u32);
__init[57].slice_region = (0 as u32);
__init[57].num_ctx = (((1 as i32)) as u32);
__init[58].statetype = (((79 as i32)) as u32);
__init[58].size = (((1344 as i32)) as u32);
__init[58].num_sps = (((1 as i32)) as u32);
__init[58].num_usptps = (((1 as i32)) as u32);
__init[58].pipeid = (((2 as i32)) as u32);
__init[58].location = (0 as u32);
__init[58].slice_region = (0 as u32);
__init[58].num_ctx = (((1 as i32)) as u32);
__init[59].statetype = (((80 as i32)) as u32);
__init[59].size = (((2048 as i32)) as u32);
__init[59].num_sps = (((1 as i32)) as u32);
__init[59].num_usptps = (((1 as i32)) as u32);
__init[59].pipeid = (((1 as i32)) as u32);
__init[59].location = (0 as u32);
__init[59].slice_region = (0 as u32);
__init[59].num_ctx = (((1 as i32)) as u32);
__init[60].statetype = (((80 as i32)) as u32);
__init[60].size = (((176 as i32)) as u32);
__init[60].num_sps = (((1 as i32)) as u32);
__init[60].num_usptps = (((1 as i32)) as u32);
__init[60].pipeid = (((3 as i32)) as u32);
__init[60].location = (0 as u32);
__init[60].slice_region = (0 as u32);
__init[60].num_ctx = (((1 as i32)) as u32);
__init[61].statetype = (((81 as i32)) as u32);
__init[61].size = (((2048 as i32)) as u32);
__init[61].num_sps = (((1 as i32)) as u32);
__init[61].num_usptps = (((1 as i32)) as u32);
__init[61].pipeid = (((1 as i32)) as u32);
__init[61].location = (0 as u32);
__init[61].slice_region = (0 as u32);
__init[61].num_ctx = (((1 as i32)) as u32);
__init[62].statetype = (((82 as i32)) as u32);
__init[62].size = (((2048 as i32)) as u32);
__init[62].num_sps = (((1 as i32)) as u32);
__init[62].num_usptps = (((1 as i32)) as u32);
__init[62].pipeid = (((1 as i32)) as u32);
__init[62].location = (0 as u32);
__init[62].slice_region = (0 as u32);
__init[62].num_ctx = (((1 as i32)) as u32);
__init[63].statetype = (((82 as i32)) as u32);
__init[63].size = (((2048 as i32)) as u32);
__init[63].num_sps = (((1 as i32)) as u32);
__init[63].num_usptps = (((1 as i32)) as u32);
__init[63].pipeid = (((2 as i32)) as u32);
__init[63].location = (0 as u32);
__init[63].slice_region = (0 as u32);
__init[63].num_ctx = (((1 as i32)) as u32);
__init[64].statetype = (((82 as i32)) as u32);
__init[64].size = (((512 as i32)) as u32);
__init[64].num_sps = (((1 as i32)) as u32);
__init[64].num_usptps = (((1 as i32)) as u32);
__init[64].pipeid = (((3 as i32)) as u32);
__init[64].location = (0 as u32);
__init[64].slice_region = (0 as u32);
__init[64].num_ctx = (((1 as i32)) as u32);
__init[65].statetype = (((83 as i32)) as u32);
__init[65].size = (((2048 as i32)) as u32);
__init[65].num_sps = (((1 as i32)) as u32);
__init[65].num_usptps = (((1 as i32)) as u32);
__init[65].pipeid = (((1 as i32)) as u32);
__init[65].location = (0 as u32);
__init[65].slice_region = (0 as u32);
__init[65].num_ctx = (((1 as i32)) as u32);
__init[66].statetype = (((83 as i32)) as u32);
__init[66].size = (((2048 as i32)) as u32);
__init[66].num_sps = (((1 as i32)) as u32);
__init[66].num_usptps = (((1 as i32)) as u32);
__init[66].pipeid = (((2 as i32)) as u32);
__init[66].location = (0 as u32);
__init[66].slice_region = (0 as u32);
__init[66].num_ctx = (((1 as i32)) as u32);
__init[67].statetype = (((84 as i32)) as u32);
__init[67].size = (((2048 as i32)) as u32);
__init[67].num_sps = (((1 as i32)) as u32);
__init[67].num_usptps = (((1 as i32)) as u32);
__init[67].pipeid = (((1 as i32)) as u32);
__init[67].location = (0 as u32);
__init[67].slice_region = (0 as u32);
__init[67].num_ctx = (((1 as i32)) as u32);
__init[68].statetype = (((84 as i32)) as u32);
__init[68].size = (((2048 as i32)) as u32);
__init[68].num_sps = (((1 as i32)) as u32);
__init[68].num_usptps = (((1 as i32)) as u32);
__init[68].pipeid = (((3 as i32)) as u32);
__init[68].location = (0 as u32);
__init[68].slice_region = (0 as u32);
__init[68].num_ctx = (((1 as i32)) as u32);
__init[69].statetype = (((85 as i32)) as u32);
__init[69].size = (((96 as i32)) as u32);
__init[69].num_sps = (((1 as i32)) as u32);
__init[69].num_usptps = (((1 as i32)) as u32);
__init[69].pipeid = (((1 as i32)) as u32);
__init[69].location = (0 as u32);
__init[69].slice_region = (0 as u32);
__init[69].num_ctx = (((1 as i32)) as u32);
__init[70].statetype = (((85 as i32)) as u32);
__init[70].size = (((96 as i32)) as u32);
__init[70].num_sps = (((1 as i32)) as u32);
__init[70].num_usptps = (((1 as i32)) as u32);
__init[70].pipeid = (((2 as i32)) as u32);
__init[70].location = (0 as u32);
__init[70].slice_region = (0 as u32);
__init[70].num_ctx = (((1 as i32)) as u32);
__init[71].statetype = (((86 as i32)) as u32);
__init[71].size = (((1536 as i32)) as u32);
__init[71].num_sps = (((1 as i32)) as u32);
__init[71].num_usptps = (((1 as i32)) as u32);
__init[71].pipeid = (((1 as i32)) as u32);
__init[71].location = (0 as u32);
__init[71].slice_region = (0 as u32);
__init[71].num_ctx = (((1 as i32)) as u32);
__init[72].statetype = (((86 as i32)) as u32);
__init[72].size = (((18 as i32)) as u32);
__init[72].num_sps = (((1 as i32)) as u32);
__init[72].num_usptps = (((1 as i32)) as u32);
__init[72].pipeid = (((3 as i32)) as u32);
__init[72].location = (0 as u32);
__init[72].slice_region = (0 as u32);
__init[72].num_ctx = (((1 as i32)) as u32);
__init[73].statetype = (((87 as i32)) as u32);
__init[73].size = (((64 as i32)) as u32);
__init[73].num_sps = (((1 as i32)) as u32);
__init[73].num_usptps = (((1 as i32)) as u32);
__init[73].pipeid = (((1 as i32)) as u32);
__init[73].location = (0 as u32);
__init[73].slice_region = (0 as u32);
__init[73].num_ctx = (((1 as i32)) as u32);
__init[74].statetype = (((87 as i32)) as u32);
__init[74].size = (((16 as i32)) as u32);
__init[74].num_sps = (((1 as i32)) as u32);
__init[74].num_usptps = (((1 as i32)) as u32);
__init[74].pipeid = (((2 as i32)) as u32);
__init[74].location = (0 as u32);
__init[74].slice_region = (0 as u32);
__init[74].num_ctx = (((1 as i32)) as u32);
__init[75].statetype = (((87 as i32)) as u32);
__init[75].size = (((4 as i32)) as u32);
__init[75].num_sps = (((1 as i32)) as u32);
__init[75].num_usptps = (((1 as i32)) as u32);
__init[75].pipeid = (((3 as i32)) as u32);
__init[75].location = (0 as u32);
__init[75].slice_region = (0 as u32);
__init[75].num_ctx = (((1 as i32)) as u32);
__init[76].statetype = (((88 as i32)) as u32);
__init[76].size = (((64 as i32)) as u32);
__init[76].num_sps = (((1 as i32)) as u32);
__init[76].num_usptps = (((1 as i32)) as u32);
__init[76].pipeid = (((1 as i32)) as u32);
__init[76].location = (0 as u32);
__init[76].slice_region = (0 as u32);
__init[76].num_ctx = (((1 as i32)) as u32);
__init[77].statetype = (((88 as i32)) as u32);
__init[77].size = (((64 as i32)) as u32);
__init[77].num_sps = (((1 as i32)) as u32);
__init[77].num_usptps = (((1 as i32)) as u32);
__init[77].pipeid = (((2 as i32)) as u32);
__init[77].location = (0 as u32);
__init[77].slice_region = (0 as u32);
__init[77].num_ctx = (((1 as i32)) as u32);
__init[78].statetype = (((89 as i32)) as u32);
__init[78].size = (((96 as i32)) as u32);
__init[78].num_sps = (((1 as i32)) as u32);
__init[78].num_usptps = (((1 as i32)) as u32);
__init[78].pipeid = (((1 as i32)) as u32);
__init[78].location = (0 as u32);
__init[78].slice_region = (0 as u32);
__init[78].num_ctx = (((1 as i32)) as u32);
__init[79].statetype = (((89 as i32)) as u32);
__init[79].size = (((32 as i32)) as u32);
__init[79].num_sps = (((1 as i32)) as u32);
__init[79].num_usptps = (((1 as i32)) as u32);
__init[79].pipeid = (((3 as i32)) as u32);
__init[79].location = (0 as u32);
__init[79].slice_region = (0 as u32);
__init[79].num_ctx = (((1 as i32)) as u32);
__init[80].statetype = (((90 as i32)) as u32);
__init[80].size = (((960 as i32)) as u32);
__init[80].num_sps = (((1 as i32)) as u32);
__init[80].num_usptps = (((1 as i32)) as u32);
__init[80].pipeid = (((1 as i32)) as u32);
__init[80].location = (0 as u32);
__init[80].slice_region = (0 as u32);
__init[80].num_ctx = (((1 as i32)) as u32);
__init[81].statetype = (((90 as i32)) as u32);
__init[81].size = (((640 as i32)) as u32);
__init[81].num_sps = (((1 as i32)) as u32);
__init[81].num_usptps = (((1 as i32)) as u32);
__init[81].pipeid = (((2 as i32)) as u32);
__init[81].location = (0 as u32);
__init[81].slice_region = (0 as u32);
__init[81].num_ctx = (((1 as i32)) as u32);
__init[82].statetype = (((90 as i32)) as u32);
__init[82].size = (((80 as i32)) as u32);
__init[82].num_sps = (((1 as i32)) as u32);
__init[82].num_usptps = (((1 as i32)) as u32);
__init[82].pipeid = (((3 as i32)) as u32);
__init[82].location = (0 as u32);
__init[82].slice_region = (0 as u32);
__init[82].num_ctx = (((1 as i32)) as u32);
__init[83].statetype = (((91 as i32)) as u32);
__init[83].size = (((20 as i32)) as u32);
__init[83].num_sps = (((1 as i32)) as u32);
__init[83].num_usptps = (((1 as i32)) as u32);
__init[83].pipeid = (((1 as i32)) as u32);
__init[83].location = (0 as u32);
__init[83].slice_region = (0 as u32);
__init[83].num_ctx = (((1 as i32)) as u32);
__init[84].statetype = (((91 as i32)) as u32);
__init[84].size = (((12 as i32)) as u32);
__init[84].num_sps = (((1 as i32)) as u32);
__init[84].num_usptps = (((1 as i32)) as u32);
__init[84].pipeid = (((2 as i32)) as u32);
__init[84].location = (0 as u32);
__init[84].slice_region = (0 as u32);
__init[84].num_ctx = (((1 as i32)) as u32);
__init[85].statetype = (((92 as i32)) as u32);
__init[85].size = (((2048 as i32)) as u32);
__init[85].num_sps = (((1 as i32)) as u32);
__init[85].num_usptps = (((1 as i32)) as u32);
__init[85].pipeid = (((1 as i32)) as u32);
__init[85].location = (0 as u32);
__init[85].slice_region = (0 as u32);
__init[85].num_ctx = (((1 as i32)) as u32);
__init[86].statetype = (((93 as i32)) as u32);
__init[86].size = (((1024 as i32)) as u32);
__init[86].num_sps = (((1 as i32)) as u32);
__init[86].num_usptps = (((1 as i32)) as u32);
__init[86].pipeid = (((1 as i32)) as u32);
__init[86].location = (0 as u32);
__init[86].slice_region = (0 as u32);
__init[86].num_ctx = (((1 as i32)) as u32);
__init[87].statetype = (((94 as i32)) as u32);
__init[87].size = (((392 as i32)) as u32);
__init[87].num_sps = (((1 as i32)) as u32);
__init[87].num_usptps = (((1 as i32)) as u32);
__init[87].pipeid = (((1 as i32)) as u32);
__init[87].location = (0 as u32);
__init[87].slice_region = (0 as u32);
__init[87].num_ctx = (((1 as i32)) as u32);
__init[88].statetype = (((94 as i32)) as u32);
__init[88].size = (((392 as i32)) as u32);
__init[88].num_sps = (((1 as i32)) as u32);
__init[88].num_usptps = (((1 as i32)) as u32);
__init[88].pipeid = (((2 as i32)) as u32);
__init[88].location = (0 as u32);
__init[88].slice_region = (0 as u32);
__init[88].num_ctx = (((1 as i32)) as u32);
__init[89].statetype = (((94 as i32)) as u32);
__init[89].size = (((192 as i32)) as u32);
__init[89].num_sps = (((1 as i32)) as u32);
__init[89].num_usptps = (((1 as i32)) as u32);
__init[89].pipeid = (((3 as i32)) as u32);
__init[89].location = (0 as u32);
__init[89].slice_region = (0 as u32);
__init[89].num_ctx = (((1 as i32)) as u32);
__init[90].statetype = (((95 as i32)) as u32);
__init[90].size = (((2048 as i32)) as u32);
__init[90].num_sps = (((1 as i32)) as u32);
__init[90].num_usptps = (((1 as i32)) as u32);
__init[90].pipeid = (((1 as i32)) as u32);
__init[90].location = (0 as u32);
__init[90].slice_region = (0 as u32);
__init[90].num_ctx = (((1 as i32)) as u32);
__init[91].statetype = (((96 as i32)) as u32);
__init[91].size = (((32 as i32)) as u32);
__init[91].num_sps = (((1 as i32)) as u32);
__init[91].num_usptps = (((1 as i32)) as u32);
__init[91].pipeid = (((1 as i32)) as u32);
__init[91].location = (0 as u32);
__init[91].slice_region = (0 as u32);
__init[91].num_ctx = (((1 as i32)) as u32);
__init[92].statetype = (((97 as i32)) as u32);
__init[92].size = (((128 as i32)) as u32);
__init[92].num_sps = (((1 as i32)) as u32);
__init[92].num_usptps = (((1 as i32)) as u32);
__init[92].pipeid = (((1 as i32)) as u32);
__init[92].location = (0 as u32);
__init[92].slice_region = (0 as u32);
__init[92].num_ctx = (((1 as i32)) as u32);
__init[93].statetype = (((97 as i32)) as u32);
__init[93].size = (((128 as i32)) as u32);
__init[93].num_sps = (((1 as i32)) as u32);
__init[93].num_usptps = (((1 as i32)) as u32);
__init[93].pipeid = (((2 as i32)) as u32);
__init[93].location = (0 as u32);
__init[93].slice_region = (0 as u32);
__init[93].num_ctx = (((1 as i32)) as u32);
__init[94].statetype = (((97 as i32)) as u32);
__init[94].size = (((128 as i32)) as u32);
__init[94].num_sps = (((1 as i32)) as u32);
__init[94].num_usptps = (((1 as i32)) as u32);
__init[94].pipeid = (((3 as i32)) as u32);
__init[94].location = (0 as u32);
__init[94].slice_region = (0 as u32);
__init[94].num_ctx = (((1 as i32)) as u32);
__init[95].statetype = (((98 as i32)) as u32);
__init[95].size = (((16 as i32)) as u32);
__init[95].num_sps = (((1 as i32)) as u32);
__init[95].num_usptps = (((1 as i32)) as u32);
__init[95].pipeid = (((1 as i32)) as u32);
__init[95].location = (0 as u32);
__init[95].slice_region = (0 as u32);
__init[95].num_ctx = (((1 as i32)) as u32);
__init[96].statetype = (((99 as i32)) as u32);
__init[96].size = (((52 as i32)) as u32);
__init[96].num_sps = (((1 as i32)) as u32);
__init[96].num_usptps = (((1 as i32)) as u32);
__init[96].pipeid = (((1 as i32)) as u32);
__init[96].location = (0 as u32);
__init[96].slice_region = (0 as u32);
__init[96].num_ctx = (((1 as i32)) as u32);
__init[97].statetype = (((99 as i32)) as u32);
__init[97].size = (((52 as i32)) as u32);
__init[97].num_sps = (((1 as i32)) as u32);
__init[97].num_usptps = (((1 as i32)) as u32);
__init[97].pipeid = (((2 as i32)) as u32);
__init[97].location = (0 as u32);
__init[97].slice_region = (0 as u32);
__init[97].num_ctx = (((1 as i32)) as u32);
__init[98].statetype = (((99 as i32)) as u32);
__init[98].size = (((32 as i32)) as u32);
__init[98].num_sps = (((1 as i32)) as u32);
__init[98].num_usptps = (((1 as i32)) as u32);
__init[98].pipeid = (((3 as i32)) as u32);
__init[98].location = (0 as u32);
__init[98].slice_region = (0 as u32);
__init[98].num_ctx = (((1 as i32)) as u32);
__init } };
    pub static mut gen8_6_0_mvc_clusters: [gen8_cluster_registers; 48] = unsafe { { let mut __init: [gen8_cluster_registers; 48] = core::mem::zeroed();
__init[0].cluster_id = (0 as u32);
__init[0].slice_region = (0 as u32);
__init[0].pipe_id = (((1 as i32)) as u32);
__init[0].context_id = (0 as u32);
__init[0].regs = (((&raw const (gen8_0_0_non_context_pipe_br_registers))) as *const u32);
__init[1].cluster_id = (0 as u32);
__init[1].slice_region = (((1 as i32)) as u32);
__init[1].pipe_id = (((1 as i32)) as u32);
__init[1].context_id = (0 as u32);
__init[1].regs = (((&raw const (gen8_6_0_non_context_slice_pipe_br_registers))) as *const u32);
__init[2].cluster_id = (0 as u32);
__init[2].slice_region = (0 as u32);
__init[2].pipe_id = (((2 as i32)) as u32);
__init[2].context_id = (0 as u32);
__init[2].regs = (((&raw const (gen8_0_0_non_context_pipe_bv_registers))) as *const u32);
__init[3].cluster_id = (0 as u32);
__init[3].slice_region = (((1 as i32)) as u32);
__init[3].pipe_id = (((2 as i32)) as u32);
__init[3].context_id = (0 as u32);
__init[3].regs = (((&raw const (gen8_6_0_non_context_slice_pipe_bv_registers))) as *const u32);
__init[4].cluster_id = (0 as u32);
__init[4].slice_region = (0 as u32);
__init[4].pipe_id = (((3 as i32)) as u32);
__init[4].context_id = (0 as u32);
__init[4].regs = (((&raw const (gen8_0_0_non_context_pipe_lpac_registers))) as *const u32);
__init[5].cluster_id = (0 as u32);
__init[5].slice_region = (0 as u32);
__init[5].pipe_id = (((1 as i32)) as u32);
__init[5].context_id = (0 as u32);
__init[5].regs = (((&raw const (gen8_0_0_non_context_rb_pipe_br_rbp_registers))) as *const u32);
__init[5].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[6].cluster_id = (0 as u32);
__init[6].slice_region = (((1 as i32)) as u32);
__init[6].pipe_id = (((1 as i32)) as u32);
__init[6].context_id = (0 as u32);
__init[6].regs = (((&raw const (gen8_0_0_non_context_rb_slice_pipe_br_rac_registers))) as *const u32);
__init[6].sel = (((&raw const (gen8_0_0_rb_rac_sel))) as *const sel_reg);
__init[7].cluster_id = (0 as u32);
__init[7].slice_region = (((1 as i32)) as u32);
__init[7].pipe_id = (((1 as i32)) as u32);
__init[7].context_id = (0 as u32);
__init[7].regs = (((&raw const (gen8_0_0_non_context_rb_slice_pipe_br_rbp_registers))) as *const u32);
__init[7].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[8].cluster_id = (((9 as i32)) as u32);
__init[8].slice_region = (((1 as i32)) as u32);
__init[8].pipe_id = (((1 as i32)) as u32);
__init[8].context_id = (((2 as i32)) as u32);
__init[8].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rac_registers))) as *const u32);
__init[8].sel = (((&raw const (gen8_0_0_rb_rac_sel))) as *const sel_reg);
__init[9].cluster_id = (((9 as i32)) as u32);
__init[9].slice_region = (((1 as i32)) as u32);
__init[9].pipe_id = (((1 as i32)) as u32);
__init[9].context_id = (((3 as i32)) as u32);
__init[9].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rac_registers))) as *const u32);
__init[9].sel = (((&raw const (gen8_0_0_rb_rac_sel))) as *const sel_reg);
__init[10].cluster_id = (((9 as i32)) as u32);
__init[10].slice_region = (((1 as i32)) as u32);
__init[10].pipe_id = (((1 as i32)) as u32);
__init[10].context_id = (((2 as i32)) as u32);
__init[10].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rbp_registers))) as *const u32);
__init[10].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[11].cluster_id = (((9 as i32)) as u32);
__init[11].slice_region = (((1 as i32)) as u32);
__init[11].pipe_id = (((1 as i32)) as u32);
__init[11].context_id = (((3 as i32)) as u32);
__init[11].regs = (((&raw const (gen8_0_0_rb_slice_pipe_br_cluster_ps_rbp_registers))) as *const u32);
__init[11].sel = (((&raw const (gen8_0_0_rb_rbp_sel))) as *const sel_reg);
__init[12].cluster_id = (((4 as i32)) as u32);
__init[12].slice_region = (((1 as i32)) as u32);
__init[12].pipe_id = (((1 as i32)) as u32);
__init[12].context_id = (((2 as i32)) as u32);
__init[12].regs = (((&raw const (gen8_0_0_gras_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[13].cluster_id = (((4 as i32)) as u32);
__init[13].slice_region = (((1 as i32)) as u32);
__init[13].pipe_id = (((1 as i32)) as u32);
__init[13].context_id = (((3 as i32)) as u32);
__init[13].regs = (((&raw const (gen8_0_0_gras_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[14].cluster_id = (((6 as i32)) as u32);
__init[14].slice_region = (((1 as i32)) as u32);
__init[14].pipe_id = (((1 as i32)) as u32);
__init[14].context_id = (((2 as i32)) as u32);
__init[14].regs = (((&raw const (gen8_0_0_gras_slice_pipe_br_cluster_gras_registers))) as *const u32);
__init[15].cluster_id = (((6 as i32)) as u32);
__init[15].slice_region = (((1 as i32)) as u32);
__init[15].pipe_id = (((1 as i32)) as u32);
__init[15].context_id = (((3 as i32)) as u32);
__init[15].regs = (((&raw const (gen8_0_0_gras_slice_pipe_br_cluster_gras_registers))) as *const u32);
__init[16].cluster_id = (((4 as i32)) as u32);
__init[16].slice_region = (((1 as i32)) as u32);
__init[16].pipe_id = (((2 as i32)) as u32);
__init[16].context_id = (((2 as i32)) as u32);
__init[16].regs = (((&raw const (gen8_0_0_gras_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[17].cluster_id = (((4 as i32)) as u32);
__init[17].slice_region = (((1 as i32)) as u32);
__init[17].pipe_id = (((2 as i32)) as u32);
__init[17].context_id = (((3 as i32)) as u32);
__init[17].regs = (((&raw const (gen8_0_0_gras_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[18].cluster_id = (((6 as i32)) as u32);
__init[18].slice_region = (((1 as i32)) as u32);
__init[18].pipe_id = (((2 as i32)) as u32);
__init[18].context_id = (((2 as i32)) as u32);
__init[18].regs = (((&raw const (gen8_0_0_gras_slice_pipe_bv_cluster_gras_registers))) as *const u32);
__init[19].cluster_id = (((6 as i32)) as u32);
__init[19].slice_region = (((1 as i32)) as u32);
__init[19].pipe_id = (((2 as i32)) as u32);
__init[19].context_id = (((3 as i32)) as u32);
__init[19].regs = (((&raw const (gen8_0_0_gras_slice_pipe_bv_cluster_gras_registers))) as *const u32);
__init[20].cluster_id = (((1 as i32)) as u32);
__init[20].slice_region = (0 as u32);
__init[20].pipe_id = (((1 as i32)) as u32);
__init[20].context_id = (((2 as i32)) as u32);
__init[20].regs = (((&raw const (gen8_0_0_pc_pipe_br_cluster_fe_us_registers))) as *const u32);
__init[21].cluster_id = (((1 as i32)) as u32);
__init[21].slice_region = (0 as u32);
__init[21].pipe_id = (((1 as i32)) as u32);
__init[21].context_id = (((3 as i32)) as u32);
__init[21].regs = (((&raw const (gen8_0_0_pc_pipe_br_cluster_fe_us_registers))) as *const u32);
__init[22].cluster_id = (((2 as i32)) as u32);
__init[22].slice_region = (((1 as i32)) as u32);
__init[22].pipe_id = (((1 as i32)) as u32);
__init[22].context_id = (((2 as i32)) as u32);
__init[22].regs = (((&raw const (gen8_0_0_pc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[23].cluster_id = (((2 as i32)) as u32);
__init[23].slice_region = (((1 as i32)) as u32);
__init[23].pipe_id = (((1 as i32)) as u32);
__init[23].context_id = (((3 as i32)) as u32);
__init[23].regs = (((&raw const (gen8_0_0_pc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[24].cluster_id = (((1 as i32)) as u32);
__init[24].slice_region = (0 as u32);
__init[24].pipe_id = (((2 as i32)) as u32);
__init[24].context_id = (((2 as i32)) as u32);
__init[24].regs = (((&raw const (gen8_0_0_pc_pipe_bv_cluster_fe_us_registers))) as *const u32);
__init[25].cluster_id = (((1 as i32)) as u32);
__init[25].slice_region = (0 as u32);
__init[25].pipe_id = (((2 as i32)) as u32);
__init[25].context_id = (((3 as i32)) as u32);
__init[25].regs = (((&raw const (gen8_0_0_pc_pipe_bv_cluster_fe_us_registers))) as *const u32);
__init[26].cluster_id = (((2 as i32)) as u32);
__init[26].slice_region = (((1 as i32)) as u32);
__init[26].pipe_id = (((2 as i32)) as u32);
__init[26].context_id = (((2 as i32)) as u32);
__init[26].regs = (((&raw const (gen8_0_0_pc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[27].cluster_id = (((2 as i32)) as u32);
__init[27].slice_region = (((1 as i32)) as u32);
__init[27].pipe_id = (((2 as i32)) as u32);
__init[27].context_id = (((3 as i32)) as u32);
__init[27].regs = (((&raw const (gen8_0_0_pc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[28].cluster_id = (((2 as i32)) as u32);
__init[28].slice_region = (((1 as i32)) as u32);
__init[28].pipe_id = (((1 as i32)) as u32);
__init[28].context_id = (((2 as i32)) as u32);
__init[28].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[29].cluster_id = (((2 as i32)) as u32);
__init[29].slice_region = (((1 as i32)) as u32);
__init[29].pipe_id = (((1 as i32)) as u32);
__init[29].context_id = (((3 as i32)) as u32);
__init[29].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[30].cluster_id = (((2 as i32)) as u32);
__init[30].slice_region = (((1 as i32)) as u32);
__init[30].pipe_id = (((2 as i32)) as u32);
__init[30].context_id = (((2 as i32)) as u32);
__init[30].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[31].cluster_id = (((2 as i32)) as u32);
__init[31].slice_region = (((1 as i32)) as u32);
__init[31].pipe_id = (((2 as i32)) as u32);
__init[31].context_id = (((3 as i32)) as u32);
__init[31].regs = (((&raw const (gen8_0_0_vfd_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[32].cluster_id = (((2 as i32)) as u32);
__init[32].slice_region = (((1 as i32)) as u32);
__init[32].pipe_id = (((1 as i32)) as u32);
__init[32].context_id = (((2 as i32)) as u32);
__init[32].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[33].cluster_id = (((2 as i32)) as u32);
__init[33].slice_region = (((1 as i32)) as u32);
__init[33].pipe_id = (((1 as i32)) as u32);
__init[33].context_id = (((3 as i32)) as u32);
__init[33].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_fe_s_registers))) as *const u32);
__init[34].cluster_id = (((4 as i32)) as u32);
__init[34].slice_region = (((1 as i32)) as u32);
__init[34].pipe_id = (((1 as i32)) as u32);
__init[34].context_id = (((2 as i32)) as u32);
__init[34].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[35].cluster_id = (((4 as i32)) as u32);
__init[35].slice_region = (((1 as i32)) as u32);
__init[35].pipe_id = (((1 as i32)) as u32);
__init[35].context_id = (((3 as i32)) as u32);
__init[35].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_vs_registers))) as *const u32);
__init[36].cluster_id = (((5 as i32)) as u32);
__init[36].slice_region = (0 as u32);
__init[36].pipe_id = (((1 as i32)) as u32);
__init[36].context_id = (((2 as i32)) as u32);
__init[36].regs = (((&raw const (gen8_0_0_vpc_pipe_br_cluster_vpc_us_registers))) as *const u32);
__init[37].cluster_id = (((5 as i32)) as u32);
__init[37].slice_region = (0 as u32);
__init[37].pipe_id = (((1 as i32)) as u32);
__init[37].context_id = (((3 as i32)) as u32);
__init[37].regs = (((&raw const (gen8_0_0_vpc_pipe_br_cluster_vpc_us_registers))) as *const u32);
__init[38].cluster_id = (((8 as i32)) as u32);
__init[38].slice_region = (((1 as i32)) as u32);
__init[38].pipe_id = (((1 as i32)) as u32);
__init[38].context_id = (((2 as i32)) as u32);
__init[38].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_ps_registers))) as *const u32);
__init[39].cluster_id = (((8 as i32)) as u32);
__init[39].slice_region = (((1 as i32)) as u32);
__init[39].pipe_id = (((1 as i32)) as u32);
__init[39].context_id = (((3 as i32)) as u32);
__init[39].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_br_cluster_vpc_ps_registers))) as *const u32);
__init[40].cluster_id = (((2 as i32)) as u32);
__init[40].slice_region = (((1 as i32)) as u32);
__init[40].pipe_id = (((2 as i32)) as u32);
__init[40].context_id = (((2 as i32)) as u32);
__init[40].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[41].cluster_id = (((2 as i32)) as u32);
__init[41].slice_region = (((1 as i32)) as u32);
__init[41].pipe_id = (((2 as i32)) as u32);
__init[41].context_id = (((3 as i32)) as u32);
__init[41].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_fe_s_registers))) as *const u32);
__init[42].cluster_id = (((4 as i32)) as u32);
__init[42].slice_region = (((1 as i32)) as u32);
__init[42].pipe_id = (((2 as i32)) as u32);
__init[42].context_id = (((2 as i32)) as u32);
__init[42].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[43].cluster_id = (((4 as i32)) as u32);
__init[43].slice_region = (((1 as i32)) as u32);
__init[43].pipe_id = (((2 as i32)) as u32);
__init[43].context_id = (((3 as i32)) as u32);
__init[43].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_vs_registers))) as *const u32);
__init[44].cluster_id = (((5 as i32)) as u32);
__init[44].slice_region = (0 as u32);
__init[44].pipe_id = (((2 as i32)) as u32);
__init[44].context_id = (((2 as i32)) as u32);
__init[44].regs = (((&raw const (gen8_0_0_vpc_pipe_bv_cluster_vpc_us_registers))) as *const u32);
__init[45].cluster_id = (((5 as i32)) as u32);
__init[45].slice_region = (0 as u32);
__init[45].pipe_id = (((2 as i32)) as u32);
__init[45].context_id = (((3 as i32)) as u32);
__init[45].regs = (((&raw const (gen8_0_0_vpc_pipe_bv_cluster_vpc_us_registers))) as *const u32);
__init[46].cluster_id = (((8 as i32)) as u32);
__init[46].slice_region = (((1 as i32)) as u32);
__init[46].pipe_id = (((2 as i32)) as u32);
__init[46].context_id = (((2 as i32)) as u32);
__init[46].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_ps_registers))) as *const u32);
__init[47].cluster_id = (((8 as i32)) as u32);
__init[47].slice_region = (((1 as i32)) as u32);
__init[47].pipe_id = (((2 as i32)) as u32);
__init[47].context_id = (((3 as i32)) as u32);
__init[47].regs = (((&raw const (gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_ps_registers))) as *const u32);
__init } };
    pub static gen8_6_0_non_context_slice_pipe_br_registers: [u32; 44] = unsafe { { let mut __init: [u32; 44] = core::mem::zeroed();
__init[0] = (((34304 as i32)) as u32);
__init[1] = (((34306 as i32)) as u32);
__init[2] = (((34320 as i32)) as u32);
__init[3] = (((34323 as i32)) as u32);
__init[4] = (((34560 as i32)) as u32);
__init[5] = (((34564 as i32)) as u32);
__init[6] = (((34576 as i32)) as u32);
__init[7] = (((34579 as i32)) as u32);
__init[8] = (((34592 as i32)) as u32);
__init[9] = (((34595 as i32)) as u32);
__init[10] = (((34608 as i32)) as u32);
__init[11] = (((34611 as i32)) as u32);
__init[12] = (((34624 as i32)) as u32);
__init[13] = (((34628 as i32)) as u32);
__init[14] = (((38528 as i32)) as u32);
__init[15] = (((38529 as i32)) as u32);
__init[16] = (((38544 as i32)) as u32);
__init[17] = (((38555 as i32)) as u32);
__init[18] = (((38720 as i32)) as u32);
__init[19] = (((38725 as i32)) as u32);
__init[20] = (((38736 as i32)) as u32);
__init[21] = (((38747 as i32)) as u32);
__init[22] = (((38768 as i32)) as u32);
__init[23] = (((38895 as i32)) as u32);
__init[24] = (((40704 as i32)) as u32);
__init[25] = (((40719 as i32)) as u32);
__init[26] = (((40736 as i32)) as u32);
__init[27] = (((40739 as i32)) as u32);
__init[28] = (((40752 as i32)) as u32);
__init[29] = (((40753 as i32)) as u32);
__init[30] = (((42496 as i32)) as u32);
__init[31] = (((42496 as i32)) as u32);
__init[32] = (((42499 as i32)) as u32);
__init[33] = (((42499 as i32)) as u32);
__init[34] = (((42512 as i32)) as u32);
__init[35] = (((42527 as i32)) as u32);
__init[36] = (((42544 as i32)) as u32);
__init[37] = (((42546 as i32)) as u32);
__init[38] = (((42552 as i32)) as u32);
__init[39] = (((42556 as i32)) as u32);
__init[40] = (((42560 as i32)) as u32);
__init[41] = (((42623 as i32)) as u32);
__init[42] = (!((0 as u32)));
__init[43] = (!((0 as u32)));
__init } };
    pub static gen8_6_0_non_context_slice_pipe_bv_registers: [u32; 44] = unsafe { { let mut __init: [u32; 44] = core::mem::zeroed();
__init[0] = (((34304 as i32)) as u32);
__init[1] = (((34306 as i32)) as u32);
__init[2] = (((34320 as i32)) as u32);
__init[3] = (((34323 as i32)) as u32);
__init[4] = (((34560 as i32)) as u32);
__init[5] = (((34564 as i32)) as u32);
__init[6] = (((34576 as i32)) as u32);
__init[7] = (((34579 as i32)) as u32);
__init[8] = (((34592 as i32)) as u32);
__init[9] = (((34595 as i32)) as u32);
__init[10] = (((34608 as i32)) as u32);
__init[11] = (((34611 as i32)) as u32);
__init[12] = (((34624 as i32)) as u32);
__init[13] = (((34628 as i32)) as u32);
__init[14] = (((38528 as i32)) as u32);
__init[15] = (((38529 as i32)) as u32);
__init[16] = (((38544 as i32)) as u32);
__init[17] = (((38555 as i32)) as u32);
__init[18] = (((38720 as i32)) as u32);
__init[19] = (((38725 as i32)) as u32);
__init[20] = (((38736 as i32)) as u32);
__init[21] = (((38747 as i32)) as u32);
__init[22] = (((38768 as i32)) as u32);
__init[23] = (((38895 as i32)) as u32);
__init[24] = (((40704 as i32)) as u32);
__init[25] = (((40719 as i32)) as u32);
__init[26] = (((40736 as i32)) as u32);
__init[27] = (((40739 as i32)) as u32);
__init[28] = (((40752 as i32)) as u32);
__init[29] = (((40753 as i32)) as u32);
__init[30] = (((42496 as i32)) as u32);
__init[31] = (((42496 as i32)) as u32);
__init[32] = (((42499 as i32)) as u32);
__init[33] = (((42499 as i32)) as u32);
__init[34] = (((42512 as i32)) as u32);
__init[35] = (((42527 as i32)) as u32);
__init[36] = (((42544 as i32)) as u32);
__init[37] = (((42546 as i32)) as u32);
__init[38] = (((42552 as i32)) as u32);
__init[39] = (((42556 as i32)) as u32);
__init[40] = (((42560 as i32)) as u32);
__init[41] = (((42623 as i32)) as u32);
__init[42] = (!((0 as u32)));
__init[43] = (!((0 as u32)));
__init } };
    #[unsafe(no_mangle)]
    pub static gen8_6_0_snapshot_block_list: gen8_snapshot_block_list = unsafe { { let mut __init: gen8_snapshot_block_list = core::mem::zeroed();
__init.pre_crashdumper_regs = (((&raw mut (gen8_0_0_ahb_registers))) as *mut gen8_reg_list);
__init.num_pre_crashdumper_regs = (4 as u64);
__init.debugbus_blocks = (((&raw const (gen8_6_0_debugbus_blocks))) as *const u32);
__init.debugbus_blocks_len = (109 as u64);
__init.gbif_debugbus_blocks = (((&raw const (gen8_gbif_debugbus_blocks))) as *const u32);
__init.gbif_debugbus_blocks_len = (1 as u64);
__init.cx_debugbus_blocks = (((&raw const (gen8_cx_debugbus_blocks))) as *const u32);
__init.cx_debugbus_blocks_len = (3 as u64);
__init.external_core_regs = (((&raw mut (gen8_6_0_external_core_regs))) as *mut *const u32);
__init.num_external_core_regs = (6 as u64);
__init.gmu_cx_unsliced_regs = (((&raw const (gen8_6_0_gmu_registers))) as *const u32);
__init.gmu_gx_regs = (((&raw mut (gen8_6_0_gmu_gx_registers))) as *mut gen8_reg_list);
__init.num_gmu_gx_regs = (7 as u64);
__init.rscc_regs = (((&raw const (gen8_0_0_rscc_rsc_registers))) as *const u32);
__init.reg_list = (((&raw mut (gen8_6_0_reg_list))) as *mut gen8_reg_list);
__init.cx_misc_regs = (((&raw const (gen8_0_0_cx_misc_registers))) as *const u32);
__init.shader_blocks = (((&raw mut (gen8_6_0_shader_blocks))) as *mut gen8_shader_block);
__init.num_shader_blocks = (99 as u64);
__init.cp_clusters = (((&raw mut (gen8_0_0_cp_clusters))) as *mut gen8_cluster_registers);
__init.num_cp_clusters = (10 as u64);
__init.clusters = (((&raw mut (gen8_6_0_mvc_clusters))) as *mut gen8_cluster_registers);
__init.num_clusters = (48 as u64);
__init.sptp_clusters = (((&raw mut (gen8_0_0_sptp_clusters))) as *mut gen8_sptp_cluster_registers);
__init.num_sptp_clusters = (66 as u64);
__init.index_registers = (((&raw mut (gen8_0_0_cp_indexed_reg_list))) as *mut gen8_cp_indexed_reg);
__init.index_registers_len = (28 as u64);
__init.mempool_index_registers = (((&raw mut (gen8_0_0_cp_mempool_reg_list))) as *mut gen8_cp_indexed_reg);
__init.mempool_index_registers_len = (4 as u64);
__init } };
}
use __globals::gen8_capturescript;
use __globals::gen8_crashdump_registers;
use __globals::gen8_cd_reg_end;
use __globals::gen8_snapshot_block_list;
use __globals::gen8_crashdump_timedout;
use __globals::tmc_virt;
use __globals::gen8_0_0_ahb_registers;
use __globals::gen8_0_0_gbif_registers;
use __globals::gen8_0_0_ahb_precd_gpu_registers;
use __globals::gen8_0_0_ahb_precd_gpu_slice_slice_registers;
use __globals::gen8_0_0_ahb_secure_gpu_registers;
use __globals::gen8_debugbus_blocks;
use __globals::gen8_gbif_debugbus_blocks;
use __globals::gen8_cx_debugbus_blocks;
use __globals::gen8_0_0_external_core_regs;
use __globals::gen8_0_0_gdpm_lkg_registers;
use __globals::gen8_0_0_gpu_cc_ahb2phy_broadcast_swman_registers;
use __globals::gen8_0_0_gpu_cc_ahb2phy_swman_registers;
use __globals::gen8_0_0_gpu_cc_gpu_cc_reg_registers;
use __globals::gen8_0_0_gpu_cc_pll0_cm_pll_taycan_common_registers;
use __globals::gen8_0_0_cpr_registers;
use __globals::gen8_0_0_gmu_registers;
use __globals::gen8_gmu_gx_registers;
use __globals::gen8_0_0_gmugx_registers;
use __globals::gen8_0_0_gx_clkctl_ahb2phy_broadcast_swman_registers;
use __globals::gen8_0_0_gx_clkctl_ahb2phy_swman_registers;
use __globals::gen8_0_0_gx_clkctl_pll0_cm_pll_taycan_common_registers;
use __globals::gen8_0_0_gx_clkctl_gx_clkctl_reg_registers;
use __globals::gen8_0_0_acd_acd_mnd_registers;
use __globals::gen8_0_0_gmugx_slice_registers;
use __globals::gen8_0_0_rscc_rsc_registers;
use __globals::gen8_0_0_reg_list;
use __globals::gen8_0_0_gpu_registers;
use __globals::gen8_0_0_gpu_slice_registers;
use __globals::gen8_0_0_dbgc_registers;
use __globals::gen8_0_0_dbgc_slice_registers;
use __globals::gen8_0_0_cx_dbgc_registers;
use __globals::gen8_0_0_cx_misc_registers;
use __globals::gen8_0_0_shader_blocks;
use __globals::gen8_0_0_cp_clusters;
use __globals::gen8_0_0_cp_cp_pipe_none_registers;
use __globals::gen8_0_0_cp_cp_pipe_br_registers;
use __globals::gen8_0_0_cp_slice_cp_pipe_br_registers;
use __globals::gen8_0_0_cp_cp_pipe_bv_registers;
use __globals::gen8_0_0_cp_slice_cp_pipe_bv_registers;
use __globals::gen8_0_0_cp_cp_pipe_lpac_registers;
use __globals::gen8_0_0_cp_cp_pipe_aqe0_registers;
use __globals::gen8_0_0_cp_cp_pipe_aqe1_registers;
use __globals::gen8_0_0_cp_cp_pipe_dde_br_registers;
use __globals::gen8_0_0_cp_cp_pipe_dde_bv_registers;
use __globals::gen8_0_0_mvc_clusters;
use __globals::gen8_0_0_non_context_pipe_br_registers;
use __globals::gen8_0_0_non_context_slice_pipe_br_registers;
use __globals::gen8_0_0_non_context_pipe_bv_registers;
use __globals::gen8_0_0_non_context_slice_pipe_bv_registers;
use __globals::gen8_0_0_non_context_pipe_lpac_registers;
use __globals::gen8_0_0_non_context_rb_pipe_br_rbp_registers;
use __globals::gen8_0_0_rb_rbp_sel;
use __globals::gen8_0_0_non_context_rb_slice_pipe_br_rac_registers;
use __globals::gen8_0_0_rb_rac_sel;
use __globals::gen8_0_0_non_context_rb_slice_pipe_br_rbp_registers;
use __globals::gen8_0_0_rb_slice_pipe_br_cluster_ps_rac_registers;
use __globals::gen8_0_0_rb_slice_pipe_br_cluster_ps_rbp_registers;
use __globals::gen8_0_0_gras_slice_pipe_br_cluster_vpc_vs_registers;
use __globals::gen8_0_0_gras_slice_pipe_br_cluster_gras_registers;
use __globals::gen8_0_0_gras_slice_pipe_bv_cluster_vpc_vs_registers;
use __globals::gen8_0_0_gras_slice_pipe_bv_cluster_gras_registers;
use __globals::gen8_0_0_pc_pipe_br_cluster_fe_us_registers;
use __globals::gen8_0_0_pc_slice_pipe_br_cluster_fe_s_registers;
use __globals::gen8_0_0_pc_pipe_bv_cluster_fe_us_registers;
use __globals::gen8_0_0_pc_slice_pipe_bv_cluster_fe_s_registers;
use __globals::gen8_0_0_vfd_slice_pipe_br_cluster_fe_s_registers;
use __globals::gen8_0_0_vfd_slice_pipe_bv_cluster_fe_s_registers;
use __globals::gen8_0_0_vpc_slice_pipe_br_cluster_fe_s_registers;
use __globals::gen8_0_0_vpc_slice_pipe_br_cluster_vpc_vs_registers;
use __globals::gen8_0_0_vpc_pipe_br_cluster_vpc_us_registers;
use __globals::gen8_0_0_vpc_slice_pipe_br_cluster_vpc_ps_registers;
use __globals::gen8_0_0_vpc_slice_pipe_bv_cluster_fe_s_registers;
use __globals::gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_vs_registers;
use __globals::gen8_0_0_vpc_pipe_bv_cluster_vpc_us_registers;
use __globals::gen8_0_0_vpc_slice_pipe_bv_cluster_vpc_ps_registers;
use __globals::gen8_0_0_sptp_clusters;
use __globals::gen8_0_0_non_context_sp_pipe_br_hlsq_state_registers;
use __globals::gen8_0_0_non_context_sp_pipe_br_sp_top_registers;
use __globals::gen8_0_0_non_context_sp_pipe_br_usptp_registers;
use __globals::gen8_0_0_non_context_tpl1_pipe_br_usptp_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_cctx_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_hlsq_state_shared_const_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_sp_top_cctx_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_vs_usptp_shared_const_registers;
use __globals::gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_registers;
use __globals::gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_cctx_registers;
use __globals::gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_hlsq_state_shared_const_registers;
use __globals::gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_registers;
use __globals::gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_sp_top_cctx_registers;
use __globals::gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_registers;
use __globals::gen8_0_0_sp_slice_pipe_bv_cluster_sp_vs_usptp_shared_const_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_cctx_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_state_shared_const_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_hlsq_dp_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_sp_top_cctx_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_registers;
use __globals::gen8_0_0_sp_slice_pipe_br_cluster_sp_ps_usptp_shared_const_registers;
use __globals::gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_registers;
use __globals::gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_cctx_registers;
use __globals::gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_state_shared_const_registers;
use __globals::gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_hlsq_dp_registers;
use __globals::gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_sp_top_registers;
use __globals::gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_sp_top_cctx_registers;
use __globals::gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_usptp_registers;
use __globals::gen8_0_0_sp_slice_pipe_lpac_cluster_sp_ps_usptp_shared_const_registers;
use __globals::gen8_0_0_tpl1_slice_pipe_br_cluster_sp_vs_usptp_registers;
use __globals::gen8_0_0_tpl1_slice_pipe_bv_cluster_sp_vs_usptp_registers;
use __globals::gen8_0_0_tpl1_slice_pipe_br_cluster_sp_ps_usptp_registers;
use __globals::gen8_0_0_tpl1_slice_pipe_lpac_cluster_sp_ps_usptp_registers;
use __globals::gen8_0_0_cp_indexed_reg_list;
use __globals::gen8_0_0_cp_mempool_reg_list;
pub use __globals::gen8_0_0_snapshot_block_list;
use __globals::gen8_3_0_debugbus_blocks;
use __globals::gen8_3_0_external_core_regs;
use __globals::gen8_3_0_gdpm_lkg_registers;
use __globals::gen8_3_0_gpu_cc_gpu_cc_reg_registers;
use __globals::gen8_3_0_gpu_cc_pll0_cm_pll_lucid_ole_registers;
use __globals::gen8_3_0_acd_acd_mnd_registers;
use __globals::gen8_3_0_gx_clkctl_pll0_cm_pll_lucid_ole_registers;
use __globals::gen8_3_0_gx_clkctl_gx_clkctl_reg_registers;
use __globals::gen8_3_0_gmu_registers;
use __globals::gen8_3_0_gmu_gx_regs;
use __globals::gen8_3_0_gmugx_registers;
use __globals::gen8_3_0_gmugx_slice_registers;
use __globals::gen8_3_0_rscc_rsc_registers;
use __globals::gen8_3_0_shader_blocks;
use __globals::gen8_3_0_cp_clusters;
use __globals::gen8_3_0_cp_cp_pipe_none_registers;
use __globals::gen8_3_0_cp_cp_pipe_lpac_registers;
use __globals::gen8_3_0_cp_cp_pipe_aqe0_registers;
use __globals::gen8_3_0_cp_cp_pipe_aqe1_registers;
use __globals::gen8_3_0_cp_cp_pipe_dde_br_registers;
use __globals::gen8_3_0_cp_cp_pipe_dde_bv_registers;
use __globals::gen8_3_0_mvc_clusters;
use __globals::gen8_3_0_gras_slice_pipe_br_cluster_vpc_vs_registers;
use __globals::gen8_3_0_gras_slice_pipe_br_cluster_gras_registers;
use __globals::gen8_3_0_gras_slice_pipe_bv_cluster_vpc_vs_registers;
use __globals::gen8_3_0_gras_slice_pipe_bv_cluster_gras_registers;
use __globals::gen8_3_0_sptp_clusters;
use __globals::gen8_3_0_non_context_sp_pipe_none_hlsq_dp_str_registers;
use __globals::gen8_3_0_cp_indexed_reg_list;
pub use __globals::gen8_3_0_snapshot_block_list;
use __globals::gen8_6_0_debugbus_blocks;
use __globals::gen8_6_0_external_core_regs;
use __globals::gen8_6_0_gpu_cc_gpu_cc_reg_registers;
use __globals::gen8_6_0_gpu_cc_pll0_cm_pll_lucid_ole_registers;
use __globals::gen8_6_0_cpr_registers;
use __globals::gen8_6_0_gmu_registers;
use __globals::gen8_6_0_gmu_gx_registers;
use __globals::gen8_6_0_gx_clkctl_pll0_cm_pll_lucid_ole_registers;
use __globals::gen8_6_0_gx_clkctl_gx_clkctl_reg_registers;
use __globals::gen8_6_0_acd_acd_registers;
use __globals::gen8_6_0_reg_list;
use __globals::gen8_6_0_gpu_registers;
use __globals::gen8_6_0_gpu_slice_registers;
use __globals::gen8_6_0_shader_blocks;
use __globals::gen8_6_0_mvc_clusters;
use __globals::gen8_6_0_non_context_slice_pipe_br_registers;
use __globals::gen8_6_0_non_context_slice_pipe_bv_registers;
pub use __globals::gen8_6_0_snapshot_block_list;

// source line 135
unsafe extern "C" fn CD_WRITE(mut ptr: *mut u64, mut offset: u32, mut val: u64) -> u32 {
    (*(ptr).wrapping_offset(((0 as i32)) as isize)) = val;
    (*(ptr).wrapping_offset(((1 as i32)) as isize)) = (((({ {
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
((((((offset) as u64)) << (((44 as i32)) as u32))) & ((18446726481523507200 as u64))) } }) | ((2097152 as u64)))) | ((1 as u64)));
    return (((2 as i32)) as u32);
}

// source line 143
unsafe extern "C" fn CD_READ(mut ptr: *mut u64, mut offset: u32, mut size: u32, mut target: u64) -> u32 {
    (*(ptr).wrapping_offset(((0 as i32)) as isize)) = target;
    (*(ptr).wrapping_offset(((1 as i32)) as isize)) = (({ {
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
((((((offset) as u64)) << (((44 as i32)) as u32))) & ((18446726481523507200 as u64))) } }) | (((size) as u64)));
    return (((2 as i32)) as u32);
}

// source line 151
unsafe extern "C" fn CD_FINISH(mut ptr: *mut u64, mut offset: u32) {
    gen8_cd_reg_end = ((((((*(gen8_crashdump_registers)).hostptr) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
    (*(gen8_cd_reg_end)) = (2863311530 as u32);
    (*(ptr).wrapping_offset(((0 as i32)) as isize)) = (((*(gen8_crashdump_registers)).gpuaddr).wrapping_add(((offset) as u64)));
    (*(ptr).wrapping_offset(((1 as i32)) as isize)) = (37242657856028673 as u64);
    (*(ptr).wrapping_offset(((2 as i32)) as isize)) = (0 as u64);
    (*(ptr).wrapping_offset(((3 as i32)) as isize)) = (0 as u64);
}

// source line 161
unsafe extern "C" fn CD_SCRIPT_CHECK(mut device: *mut kgsl_device) -> bool {
    return (((((((((((((adreno_smmu_is_stalled({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })) as i32)) != 0) || ((((kgsl_mmu_ctx_terminated_on_fault((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu))) as i32)) != 0))) || ((!((*(device)).snapshot_crashdumper))))) || ((((IS_ERR_OR_NULL(((gen8_capturescript) as *const core::ffi::c_void))) as i32)) != 0))) || ((((IS_ERR_OR_NULL(((gen8_crashdump_registers) as *const core::ffi::c_void))) as i32)) != 0))) || ((((gen8_crashdump_timedout) as i32)) != 0));
}

// source line 171
unsafe extern "C" fn _gen8_do_crashdump(mut device: *mut kgsl_device) -> bool {
    let mut reg: u32 = (0 as u32);
    let mut timeout: i64 = 0 as i64;
    if CD_SCRIPT_CHECK(device) {
        return ((0 as i32)) != 0;
    }
    kgsl_regwrite(device, (((2114 as i32)) as u32), (((((*(gen8_capturescript)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2115 as i32)) as u32), (((((((*(gen8_capturescript)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2116 as i32)) as u32), (((1 as i32)) as u32));
    timeout = ktime_add_ms(ktime_get(), (((500 as i32)) as u64));
    if (!((*(device)).snapshot_atomic)) {
        {
        }
    }
    {
        '__kf_loop_1: loop {
            {
                {
                }
                core::arch::asm!("dsb ld", options(nostack));
            }
            if (((*(gen8_cd_reg_end))) != ((2863311530 as u32))) {
                break '__kf_loop_1;
            }
            if ((ktime_compare(ktime_get(), timeout)) > ((0 as i32))) {
                break '__kf_loop_1;
            }
            if (!((*(device)).snapshot_atomic)) {
                usleep_range((((100 as i32)) as u64), (((1000 as i32)) as u64));
            }
        }
    }
    kgsl_regread(device, (((2117 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    kgsl_regwrite(device, (((2116 as i32)) as u32), (0 as u32));
    if ({ let mut __ret_warn_on: i32 = (((!((!((!((((reg) & ((((2 as i32)) as u32)))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Crashdumper timed out\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_gen8_snapshot_152();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        gen8_crashdump_timedout = ((1 as i32)) != 0;
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_legacy_snapshot_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut info: *mut gen8_reg_list_info = ((r#priv) as *mut gen8_reg_list_info);
    let mut ptr: *const u32 = (*((*(info)).regs)).regs;
    let mut header: *mut kgsl_snapshot_mvc_regs_v3 = ((buf) as *mut kgsl_snapshot_mvc_regs_v3);
    let mut data: *mut u32 = (((buf).wrapping_offset(((28u64)) as isize)) as *mut u32);
    let mut size: u32 = ((((((((adreno_snapshot_regs_count(ptr)) as u64)).wrapping_mul((4u64)))).wrapping_add((28u64)))) as u32);
    let mut count: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    if ((remain) < (((size) as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_legacy_snapshot_registers\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).pipe_id)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).location_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).sp_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).usptp_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).slice_id)) as *mut u32, (if (((*((*(info)).regs)).slice_region) == ((((1 as i32)) as u32))) { (*(info)).slice_id } else { (!((0 as u32))) }));
    if !((*((*(info)).regs)).sel).is_null() {
        kgsl_regwrite(device, (*((*((*(info)).regs)).sel)).host_reg, (*((*((*(info)).regs)).sel)).val);
    }
    if ((*((*(info)).regs)).slice_region) != 0 {
        kgsl_regwrite(device, (((2076 as i32)) as u32), (((((8388608 as u64)) | ({ {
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
(((((((*(info)).slice_id) as u64)) << (((16 as i32)) as u32))) & ((458752 as u64))) } }))) as u32));
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    {
        ptr = (*((*(info)).regs)).regs;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv }; }
            if !((((*(ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            count = (((((*(ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
            if ((count) == ((((1 as i32)) as u32))) {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((0 as i32)) as isize));
            } else {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((*(ptr).wrapping_offset(((0 as i32)) as isize))) | (((((-2147483648i128) as i32)) as u32)));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((1 as i32)) as isize));
            }
            {
                k = (*(ptr).wrapping_offset(((0 as i32)) as isize));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((k) <= ((*(ptr).wrapping_offset(((1 as i32)) as isize))))) { break '__kf_loop_2; }
                    kgsl_regread(device, k, { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old });
                }
            }
        }
    }
    return ((size) as u64);
}

// source line 278
unsafe extern "C" fn gen8_snapshot_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut info: *mut gen8_reg_list_info = ((r#priv) as *mut gen8_reg_list_info);
    let mut ptr: *const u32 = (*((*(info)).regs)).regs;
    let mut header: *mut kgsl_snapshot_mvc_regs_v3 = ((buf) as *mut kgsl_snapshot_mvc_regs_v3);
    let mut data: *mut u32 = (((buf).wrapping_offset(((28u64)) as isize)) as *mut u32);
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cnt: u32 = 0 as u32;
    let mut size: u32 = ((((((((adreno_snapshot_regs_count(ptr)) as u64)).wrapping_mul((4u64)))).wrapping_add((28u64)))) as u32);
    if ((remain) < (((size) as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_registers\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).pipe_id)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).location_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).sp_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).usptp_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).slice_id)) as *mut u32, (if (((*((*(info)).regs)).slice_region) == ((((1 as i32)) as u32))) { (*(info)).slice_id } else { (!((0 as u32))) }));
    src = ((((((*(gen8_crashdump_registers)).hostptr) as *mut u8).wrapping_offset(((*(info)).offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
    {
        ptr = (*((*(info)).regs)).regs;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv }; }
            if !((((*(ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            cnt = (((((*(ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
            if ((cnt) == ((((1 as i32)) as u32))) {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((0 as i32)) as isize));
            } else {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((((2147483648 as u64)) | ((((*(ptr).wrapping_offset(((0 as i32)) as isize))) as u64)))) as u32);
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((1 as i32)) as isize));
            }
            memcpy(((data) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((((cnt) << (((2 as i32)) as u32))) as u64));
            { let __old = data; let __nv = __old.wrapping_offset((cnt) as isize); data = __nv; __nv };
            { let __old = src; let __nv = __old.wrapping_offset((cnt) as isize); src = __nv; __nv };
        }
    }
    return ((size) as u64);
}

// source line 323
unsafe extern "C" fn gen8_legacy_snapshot_shader(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_shader_v3 = ((buf) as *mut kgsl_snapshot_shader_v3);
    let mut info: *mut gen8_shader_block_info = ((r#priv) as *mut gen8_shader_block_info);
    let mut block: *mut gen8_shader_block = (*(info)).block;
    let mut data: *mut u32 = (((buf).wrapping_offset(((32u64)) as isize)) as *mut u32);
    let mut read_sel: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    if ((remain) < ((((32u64)).wrapping_add((((((*(block)).size) << (((2 as i32)) as u32))) as u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_legacy_snapshot_shader\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"SHADER MEMORY\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut u32, (*(block)).statetype);
    core::ptr::write_unaligned(((&raw mut (*(header)).slice_id)) as *mut u32, (if (((*(block)).slice_region) == ((((1 as i32)) as u32))) { (*(info)).slice_id } else { (!((0 as u32))) }));
    core::ptr::write_unaligned(((&raw mut (*(header)).sp_index)) as *mut u32, (*(info)).sp_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).usptp)) as *mut u32, (*(info)).usptp);
    core::ptr::write_unaligned(((&raw mut (*(header)).pipe_id)) as *mut u32, (*(block)).pipeid);
    core::ptr::write_unaligned(((&raw mut (*(header)).location)) as *mut u32, (*(block)).location);
    core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u32, (*(block)).size);
    read_sel = (((((((((((({ {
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
(((((((*(info)).slice_id) as u64)) << (((21 as i32)) as u32))) & ((65011712 as u64))) } }) | ({ {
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
(((((((*(block)).location) as u64)) << (((18 as i32)) as u32))) & ((1835008 as u64))) } }))) | ({ {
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
(((((((*(block)).pipeid) as u64)) << (((16 as i32)) as u32))) & ((196608 as u64))) } }))) | ({ {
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
(((((((*(block)).statetype) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | ({ {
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
(((((((*(info)).usptp) as u64)) << (((4 as i32)) as u32))) & ((240 as u64))) } }))) | ({ {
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
(((((*(info)).sp_id) as u64)) & ((15 as u64))) } }))) as u32);
    kgsl_regwrite(device, (((44653 as i32)) as u32), read_sel);
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(block)).size))) { break '__kf_loop_1; }
            (*(data).wrapping_offset((i) as isize)) = kgsl_regmap_read((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((((49152 as i32)) as u32)).wrapping_add(i)));
        }
    }
    return (((32u64)).wrapping_add((((((*(block)).size) << (((2 as i32)) as u32))) as u64)));
}

// source line 364
unsafe extern "C" fn gen8_snapshot_shader_memory(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_shader_v3 = ((buf) as *mut kgsl_snapshot_shader_v3);
    let mut info: *mut gen8_shader_block_info = ((r#priv) as *mut gen8_shader_block_info);
    let mut block: *mut gen8_shader_block = (*(info)).block;
    let mut data: *mut u32 = (((buf).wrapping_offset(((32u64)) as isize)) as *mut u32);
    if ((remain) < ((((32u64)).wrapping_add((((((*(block)).size) << (((2 as i32)) as u32))) as u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_shader_memory\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"SHADER MEMORY\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut u32, (*(block)).statetype);
    core::ptr::write_unaligned(((&raw mut (*(header)).slice_id)) as *mut u32, (if (((*(block)).slice_region) == ((((1 as i32)) as u32))) { (*(info)).slice_id } else { (!((0 as u32))) }));
    core::ptr::write_unaligned(((&raw mut (*(header)).sp_index)) as *mut u32, (*(info)).sp_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).usptp)) as *mut u32, (*(info)).usptp);
    core::ptr::write_unaligned(((&raw mut (*(header)).pipe_id)) as *mut u32, (*(block)).pipeid);
    core::ptr::write_unaligned(((&raw mut (*(header)).location)) as *mut u32, (*(block)).location);
    core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u32, (*(block)).size);
    memcpy(((data) as *mut core::ffi::c_void), ((((((*(gen8_crashdump_registers)).hostptr) as *mut u8).wrapping_offset(((*(info)).offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((((*(block)).size) << (((2 as i32)) as u32))) as u64));
    return (((32u64)).wrapping_add((((((*(block)).size) << (((2 as i32)) as u32))) as u64)));
}

// source line 393
unsafe extern "C" fn qdss_regwrite(mut regbase: *mut core::ffi::c_void, mut offsetbytes: u32, mut value: u32) {
    let mut reg: *mut core::ffi::c_void = (((regbase) as *mut u8).wrapping_offset((offsetbytes) as isize) as *mut core::ffi::c_void);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    __raw_writel(value, ((reg) as *mut core::ffi::c_void));
}

// source line 404
unsafe extern "C" fn qdss_regread(mut regbase: *mut core::ffi::c_void, mut offsetbytes: u32) -> u32 {
    let mut reg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    reg = (((regbase) as *mut u8).wrapping_offset((offsetbytes) as isize) as *mut core::ffi::c_void);
    val = __raw_readl(((reg) as *const core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    return val;
}

// source line 417
unsafe extern "C" fn gen8_snapshot_trace_buffer_gfx_trace(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut start_idx: u32 = (0 as u32);
    let mut status: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut wrap_count: u32 = (0 as u32);
    let mut write_ptr: u32 = (0 as u32);
    let mut header: *mut kgsl_snapshot_trace_buffer = ((buf) as *mut kgsl_snapshot_trace_buffer);
    let mut data: *mut u32 = (((buf).wrapping_offset(((26u64)) as isize)) as *mut u32);
    let mut info: *mut gen8_trace_buffer_info = ((r#priv) as *mut gen8_trace_buffer_info);
    if ((remain) < ((2074 as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_trace_buffer_gfx_trace\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"TRACE 2K BUFFER\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    memcpy((((((&raw mut (*(header)).ping_blk)) as *mut u16)) as *mut core::ffi::c_void), (((((&raw mut (*(info)).ping_blk)) as *mut u16)) as *const core::ffi::c_void), (8u64));
    memcpy((((((&raw mut (*(header)).ping_idx)) as *mut u16)) as *mut core::ffi::c_void), (((((&raw mut (*(info)).ping_idx)) as *mut u16)) as *const core::ffi::c_void), (8u64));
    core::ptr::write_unaligned(((&raw mut (*(header)).granularity)) as *mut u16, (*(info)).granularity);
    core::ptr::write_unaligned(((&raw mut (*(header)).segment)) as *mut u16, (*(info)).segment);
    core::ptr::write_unaligned(((&raw mut (*(header)).dbgc_ctrl)) as *mut u16, (*(info)).dbgc_ctrl);
    kgsl_regread(device, (((1632 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    if (!((status) != 0)) {
        core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u32, (0 as u32));
        return (26u64);
    }
    wrap_count = (({ {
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
((((((status) as u64)) & ((4294963200 as u64)))) >> (((12 as i32)) as u32)) } }) as u32);
    write_ptr = (({ {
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
((((status) as u64)) & ((511 as u64))) } }) as u32);
    if (!((wrap_count) != 0)) {
        count = write_ptr;
        core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u32, ((count) << (((2 as i32)) as u32)));
        start_idx = (0 as u32);
    } else {
        start_idx = ((write_ptr).wrapping_add((((1 as i32)) as u32)));
        count = (((512 as i32)) as u32);
        core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u32, (((2048 as i32)) as u32));
    }
    kgsl_regmap_read_indexed_interleaved((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((1634 as i32)) as u32), (((1635 as i32)) as u32), data, start_idx, ((count) as i32));
    return (((26u64)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(header)).size)) as *const u32)) as u64)));
}

// source line 479
unsafe extern "C" fn gen8_snapshot_trace_buffer_etb(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut read_ptr: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut write_ptr: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut idx: u32 = (0 as u32);
    let mut header: *mut kgsl_snapshot_trace_buffer = ((buf) as *mut kgsl_snapshot_trace_buffer);
    let mut data: *mut u32 = (((buf).wrapping_offset(((26u64)) as isize)) as *mut u32);
    let mut info: *mut gen8_trace_buffer_info = ((r#priv) as *mut gen8_trace_buffer_info);
    qdss_regwrite(tmc_virt, (((4016 as i32)) as u32), (3316436565 as u32));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    val = qdss_regread(tmc_virt, (((772 as i32)) as u32));
    qdss_regwrite(tmc_virt, (((772 as i32)) as u32), ((val) | ((((64 as i32)) as u32))));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    qdss_regwrite(tmc_virt, (((32 as i32)) as u32), (0 as u32));
    qdss_regwrite(tmc_virt, (((40 as i32)) as u32), (0 as u32));
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    count = ((qdss_regread(tmc_virt, (((4 as i32)) as u32))) << (((2 as i32)) as u32));
    read_ptr = qdss_regread(tmc_virt, (((20 as i32)) as u32));
    write_ptr = qdss_regread(tmc_virt, (((24 as i32)) as u32));
    count = (if ((read_ptr) == (write_ptr)) { count } else { ((write_ptr).wrapping_sub(read_ptr)) });
    if ((remain) < (((((count) as u64)).wrapping_add((26u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_trace_buffer_etb\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"ETB BUFFER\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    count = ((((((count).wrapping_sub((((3 as i32)) as u32)))).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut u32, count);
    core::ptr::write_unaligned(((&raw mut (*(header)).dbgc_ctrl)) as *mut u16, (*(info)).dbgc_ctrl);
    memcpy((((((&raw mut (*(header)).ping_blk)) as *mut u16)) as *mut core::ffi::c_void), (((((&raw mut (*(info)).ping_blk)) as *mut u16)) as *const core::ffi::c_void), (8u64));
    memcpy((((((&raw mut (*(header)).ping_idx)) as *mut u16)) as *mut core::ffi::c_void), (((((&raw mut (*(info)).ping_idx)) as *mut u16)) as *const core::ffi::c_void), (8u64));
    core::ptr::write_unaligned(((&raw mut (*(header)).granularity)) as *mut u16, (*(info)).granularity);
    core::ptr::write_unaligned(((&raw mut (*(header)).segment)) as *mut u16, (*(info)).segment);
    '__kf_loop_1: while ((count) != ((0 as u32))) {
        (*(data).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = qdss_regread(tmc_virt, (((16 as i32)) as u32));
        count = ((count).wrapping_sub((((4 as i32)) as u32)));
    }
    return (((26u64)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(header)).size)) as *const u32)) as u64)));
}

// source line 545
unsafe extern "C" fn gen8_snapshot_trace_buffer(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut val_tmc_ctrl: u32 = 0 as u32;
    let mut val_etr_ctrl: u32 = 0 as u32;
    let mut val_etr1_ctrl: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut sel_gx: u32 = 0 as u32;
    let mut sel_cx: u32 = 0 as u32;
    let mut val_gx: u32 = 0 as u32;
    let mut val_cx: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut info: gen8_trace_buffer_info = core::mem::zeroed::<gen8_trace_buffer_info>();
    let mut res1: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut res2: *mut resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut resource);
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut ret: i32 = 0 as i32;
    let mut etr_virt: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_err_clk_put: {
        '__lbl_err_unmap: {
            val_tmc_ctrl = (0 as u32);
            val_etr_ctrl = (0 as u32);
            val_etr1_ctrl = (0 as u32);
            i = (0 as u32);
            sel_gx = (0 as u32);
            sel_cx = (0 as u32);
            val_gx = (0 as u32);
            val_cx = (0 as u32);
            val = (0 as u32);
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
                    kgsl_regread(device, (((((1536 as i32)) as u32)).wrapping_add(i)), (((&raw mut (sel_gx))) as *mut u32));
                    kgsl_regread(device, (((((99328 as i32)) as u32)).wrapping_add(i)), (((&raw mut (sel_cx))) as *mut u32));
                    { let __old = val_gx; let __nv = (__old | (sel_gx)); val_gx = __nv; __nv };
                    { let __old = val_cx; let __nv = (__old | (sel_cx)); val_cx = __nv; __nv };
                    (*((((&raw mut (info).ping_idx)) as *mut u16)).wrapping_offset((i) as isize)) = (({ {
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
((((((sel_gx) | (sel_cx))) as u64)) & ((255 as u64))) } }) as u16);
                    (*((((&raw mut (info).ping_blk)) as *mut u16)).wrapping_offset((i) as isize)) = (({ {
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
((((((((sel_gx) | (sel_cx))) as u64)) & ((33488896 as u64)))) >> (((16 as i32)) as u32)) } }) as u16);
                }
            }
            if (((!((val_gx) != 0))) && ((!((val_cx) != 0)))) {
                kgsl_snapshot_add_section(device, (((6401 as i32)) as u16), snapshot, (Option::<unsafe extern "C" fn(*mut kgsl_device, *mut u8, u64, *mut core::ffi::c_void) -> u64>::None), (((((&raw mut (info))) as *mut gen8_trace_buffer_info)) as *mut core::ffi::c_void));
                return;
            }
            clk = clk_get((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), ((b"apb_pclk\0".as_ptr()) as *const u8));
            if __kforge_is_err(((clk) as *const core::ffi::c_void)) {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unable to get QDSS clock\n\0".as_ptr()) as *const u8));
 };
                return;
            }
            ret = clk_prepare_enable(clk);
            if (ret) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"QDSS Clock enable error: %d\n\0".as_ptr()) as *const u8), ret);
 };
                clk_put(clk);
                return;
            }
            res1 = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"qdss_etr\0".as_ptr()) as *const u8));
            res2 = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"qdss_tmc\0".as_ptr()) as *const u8));
            if (((!(!(res1).is_null()))) || ((!(!(res2).is_null())))) {
                break '__lbl_err_clk_put;
            }
            etr_virt = __ioremap_prot((*(res1)).start, resource_size(((res1) as *const resource)), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
            tmc_virt = __ioremap_prot((*(res2)).start, resource_size(((res2) as *const resource)), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
            if (((!(!(etr_virt).is_null()))) || ((!(!(tmc_virt).is_null())))) {
                break '__lbl_err_unmap;
            }
            if (val_gx) != 0 {
                (info).dbgc_ctrl = (((1 as i32)) as u16);
                kgsl_regread(device, (((1540 as i32)) as u32), (((&raw mut (val))) as *mut u32));
            } else {
                (info).dbgc_ctrl = (((2 as i32)) as u16);
                kgsl_regread(device, (((99332 as i32)) as u32), (((&raw mut (val))) as *mut u32));
            }
            (info).granularity = (({ {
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
((((((val) as u64)) & ((28672 as u64)))) >> (((12 as i32)) as u32)) } }) as u16);
            (info).segment = (({ {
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
((((((val) as u64)) & ((4026531840 as u64)))) >> (((28 as i32)) as u32)) } }) as u16);
            val_tmc_ctrl = qdss_regread(tmc_virt, (((32 as i32)) as u32));
            if (!((val_tmc_ctrl) != 0)) {
                if (val_gx) != 0 {
                    kgsl_snapshot_add_section(device, (((6401 as i32)) as u16), snapshot, Some(gen8_snapshot_trace_buffer_gfx_trace), (((((&raw mut (info))) as *mut gen8_trace_buffer_info)) as *mut core::ffi::c_void));
                } else {
                    kgsl_snapshot_add_section(device, (((6401 as i32)) as u16), snapshot, (Option::<unsafe extern "C" fn(*mut kgsl_device, *mut u8, u64, *mut core::ffi::c_void) -> u64>::None), (((((&raw mut (info))) as *mut gen8_trace_buffer_info)) as *mut core::ffi::c_void));
                }
            } else {
                val_etr_ctrl = qdss_regread(etr_virt, (((32 as i32)) as u32));
                val_etr1_ctrl = qdss_regread(etr_virt, (((28704 as i32)) as u32));
                if (((!((val_etr_ctrl) != 0))) && ((!((val_etr1_ctrl) != 0)))) {
                    kgsl_snapshot_add_section(device, (((6401 as i32)) as u16), snapshot, Some(gen8_snapshot_trace_buffer_etb), (((((&raw mut (info))) as *mut gen8_trace_buffer_info)) as *mut core::ffi::c_void));
                }
                qdss_regwrite(tmc_virt, (((32 as i32)) as u32), (0 as u32));
            }
        } // label: err_unmap
        iounmap(((tmc_virt) as *mut core::ffi::c_void));
        iounmap(((etr_virt) as *mut core::ffi::c_void));
    } // label: err_clk_put
    clk_disable_unprepare(clk);
    clk_put(clk);
}

// source line 655
unsafe extern "C" fn gen8_snapshot_shader(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) -> bool {
    let mut info: gen8_shader_block_info = { let mut __init: gen8_shader_block_info = core::mem::zeroed();
__init.block = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_shader_block);
__init };
    let mut ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut offset: u32 = (0 as u32);
    let mut shader_blocks: *mut gen8_shader_block = (*(gen8_snapshot_block_list)).shader_blocks;
    let mut num_shader_blocks: u64 = (*(gen8_snapshot_block_list)).num_shader_blocks;
    let mut i: u32 = 0 as u32;
    let mut sp: u32 = 0 as u32;
    let mut usptp: u32 = 0 as u32;
    let mut slice: u32 = 0 as u32;
    if CD_SCRIPT_CHECK(device) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < (num_shader_blocks))) { break '__kf_loop_1; }
                let mut block: *mut gen8_shader_block = ((((shader_blocks).wrapping_offset((i) as isize))) as *mut gen8_shader_block);
                let mut slices: u32 = (if (((*(block)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) } else { (((1 as i32)) as u32) });
                {
                    slice = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = slice; let __nv = (__old).wrapping_add(1); slice = __nv; __old }; }
                        if !(((slice) < (slices))) { break '__kf_loop_2; }
                        {
                            sp = (0 as u32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = sp; let __nv = (__old).wrapping_add(1); sp = __nv; __old }; }
                                if !(((sp) < ((*(block)).num_sps))) { break '__kf_loop_3; }
                                {
                                    usptp = (0 as u32);
                                    let mut __kf_first_4: bool = true;
                                    '__kf_loop_4: loop {
                                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = usptp; let __nv = (__old).wrapping_add(1); usptp = __nv; __old }; }
                                        if !(((usptp) < ((*(block)).num_usptps))) { break '__kf_loop_4; }
                                        (info).block = block;
                                        (info).sp_id = sp;
                                        (info).usptp = usptp;
                                        (info).slice_id = slice;
                                        (info).offset = ((offset) as u64);
                                        { let __old = offset; let __nv = __old.wrapping_add((((*(block)).size) << (((2 as i32)) as u32))); offset = __nv; __nv };
                                        kgsl_snapshot_add_section(device, (((4611 as i32)) as u16), snapshot, Some(gen8_legacy_snapshot_shader), (((((&raw mut (info))) as *mut gen8_shader_block_info)) as *mut core::ffi::c_void));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (num_shader_blocks))) { break '__kf_loop_5; }
            let mut block: *mut gen8_shader_block = ((((shader_blocks).wrapping_offset((i) as isize))) as *mut gen8_shader_block);
            let mut slices: u32 = (if (((*(block)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) } else { (((1 as i32)) as u32) });
            ptr = (((*(gen8_capturescript)).hostptr) as *mut u64);
            offset = (0 as u32);
            {
                slice = (0 as u32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = slice; let __nv = (__old).wrapping_add(1); slice = __nv; __old }; }
                    if !(((slice) < (slices))) { break '__kf_loop_6; }
                    {
                        sp = (0 as u32);
                        let mut __kf_first_7: bool = true;
                        '__kf_loop_7: loop {
                            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = sp; let __nv = (__old).wrapping_add(1); sp = __nv; __old }; }
                            if !(((sp) < ((*(block)).num_sps))) { break '__kf_loop_7; }
                            {
                                usptp = (0 as u32);
                                let mut __kf_first_8: bool = true;
                                '__kf_loop_8: loop {
                                    if __kf_first_8 { __kf_first_8 = false; } else { { let __old = usptp; let __nv = (__old).wrapping_add(1); usptp = __nv; __old }; }
                                    if !(((usptp) < ((*(block)).num_usptps))) { break '__kf_loop_8; }
                                    { let __old = ptr; let __nv = __old.wrapping_offset((CD_WRITE(ptr, (((44653 as i32)) as u32), (((((((((({ {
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
((((((slice) as u64)) << (((21 as i32)) as u32))) & ((65011712 as u64))) } }) | ({ {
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
(((((((*(block)).location) as u64)) << (((18 as i32)) as u32))) & ((1835008 as u64))) } }))) | ({ {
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
(((((((*(block)).pipeid) as u64)) << (((16 as i32)) as u32))) & ((196608 as u64))) } }))) | ({ {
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
(((((((*(block)).statetype) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | ({ {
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
((((((usptp) as u64)) << (((4 as i32)) as u32))) & ((240 as u64))) } }))) | ({ {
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
((((sp) as u64)) & ((15 as u64))) } })))) as isize); ptr = __nv; __nv };
                                    { let __old = ptr; let __nv = __old.wrapping_offset((CD_READ(ptr, (((49152 as i32)) as u32), (*(block)).size, (((*(gen8_crashdump_registers)).gpuaddr).wrapping_add(((offset) as u64))))) as isize); ptr = __nv; __nv };
                                    { let __old = offset; let __nv = __old.wrapping_add((((*(block)).size) << (((2 as i32)) as u32))); offset = __nv; __nv };
                                }
                            }
                        }
                    }
                }
            }
            CD_FINISH(ptr, offset);
            if (!(_gen8_do_crashdump(device))) {
                return ((0 as i32)) != 0;
            }
            offset = (0 as u32);
            {
                slice = (0 as u32);
                let mut __kf_first_9: bool = true;
                '__kf_loop_9: loop {
                    if __kf_first_9 { __kf_first_9 = false; } else { { let __old = slice; let __nv = (__old).wrapping_add(1); slice = __nv; __old }; }
                    if !(((slice) < (slices))) { break '__kf_loop_9; }
                    {
                        sp = (0 as u32);
                        let mut __kf_first_10: bool = true;
                        '__kf_loop_10: loop {
                            if __kf_first_10 { __kf_first_10 = false; } else { { let __old = sp; let __nv = (__old).wrapping_add(1); sp = __nv; __old }; }
                            if !(((sp) < ((*(block)).num_sps))) { break '__kf_loop_10; }
                            {
                                usptp = (0 as u32);
                                let mut __kf_first_11: bool = true;
                                '__kf_loop_11: loop {
                                    if __kf_first_11 { __kf_first_11 = false; } else { { let __old = usptp; let __nv = (__old).wrapping_add(1); usptp = __nv; __old }; }
                                    if !(((usptp) < ((*(block)).num_usptps))) { break '__kf_loop_11; }
                                    (info).block = block;
                                    (info).sp_id = sp;
                                    (info).usptp = usptp;
                                    (info).slice_id = slice;
                                    (info).offset = ((offset) as u64);
                                    { let __old = offset; let __nv = __old.wrapping_add((((*(block)).size) << (((2 as i32)) as u32))); offset = __nv; __nv };
                                    kgsl_snapshot_add_section(device, (((4611 as i32)) as u16), snapshot, Some(gen8_snapshot_shader_memory), (((((&raw mut (info))) as *mut gen8_shader_block_info)) as *mut core::ffi::c_void));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 745
unsafe extern "C" fn gen8_rmw_aperture(mut device: *mut kgsl_device, mut offsetwords: u32, mut mask: u32, mut val: u32, mut pipe: u32, mut slice_id: u32, mut use_slice_id: u32) {
    gen8_host_aperture_set({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, pipe, slice_id, use_slice_id);
    kgsl_regmap_rmw((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), offsetwords, mask, val);
}

// source line 753
unsafe extern "C" fn gen8_snapshot_mempool(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut cp_indexed_reg: *mut gen8_cp_indexed_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_cp_indexed_reg);
    let mut mempool_index_registers_len: u64 = (*(gen8_snapshot_block_list)).mempool_index_registers_len;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut slice: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (mempool_index_registers_len))) { break '__kf_loop_1; }
            cp_indexed_reg = (((((*(gen8_snapshot_block_list)).mempool_index_registers).wrapping_offset((i) as isize))) as *mut gen8_cp_indexed_reg);
            slice = (if (((*(cp_indexed_reg)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) } else { (((1 as i32)) as u32) });
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (slice))) { break '__kf_loop_2; }
                    gen8_rmw_aperture(device, (((2226 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32), (*(cp_indexed_reg)).pipe_id, (0 as u32), (0 as u32));
                    gen8_rmw_aperture(device, (((2963 as i32)) as u32), (((4 as i32)) as u32), (((4 as i32)) as u32), (*(cp_indexed_reg)).pipe_id, j, (((1 as i32)) as u32));
                    kgsl_snapshot_indexed_registers_v2(device, snapshot, (*(cp_indexed_reg)).addr, (*(cp_indexed_reg)).data, (0 as u32), (*(cp_indexed_reg)).size, (*(cp_indexed_reg)).pipe_id, (if (((*(cp_indexed_reg)).slice_region) == ((((1 as i32)) as u32))) { j } else { (!((0 as u32))) }));
                    gen8_rmw_aperture(device, (((2226 as i32)) as u32), (((4 as i32)) as u32), (0 as u32), (*(cp_indexed_reg)).pipe_id, (0 as u32), (0 as u32));
                    gen8_rmw_aperture(device, (((2963 as i32)) as u32), (((4 as i32)) as u32), (0 as u32), (*(cp_indexed_reg)).pipe_id, j, (((1 as i32)) as u32));
                }
            }
        }
    }
    gen8_host_aperture_set({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }, (0 as u32), (0 as u32), (0 as u32));
}

// source line 791
unsafe extern "C" fn gen8_read_dbgahb(mut device: *mut kgsl_device, mut regbase: u32, mut reg: u32) -> u32 {
    let mut val: u32 = 0 as u32;
    kgsl_regread(device, (((((((49152 as i32)) as u32)).wrapping_add(reg))).wrapping_sub(regbase)), (((&raw mut (val))) as *mut u32));
    return val;
}

// source line 800
unsafe extern "C" fn gen8_legacy_snapshot_cluster_dbgahb(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_mvc_regs_v3 = ((buf) as *mut kgsl_snapshot_mvc_regs_v3);
    let mut info: *mut gen8_sptp_cluster_registers_info = ((r#priv) as *mut gen8_sptp_cluster_registers_info);
    let mut ptr: *const u32 = (*((*(info)).cluster)).regs;
    let mut data: *mut u32 = (((buf).wrapping_offset(((28u64)) as isize)) as *mut u32);
    let mut read_sel: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut size: u32 = ((((((adreno_snapshot_regs_count(ptr)) as u64)).wrapping_mul((4u64)))) as u32);
    if ((remain) < ((((28u64)).wrapping_add(((size) as u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_legacy_snapshot_cluster_dbgahb\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"MVC REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut u32, (*(info)).context_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut u32, (*(info)).cluster_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).pipe_id)) as *mut u32, (*(info)).pipe_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).location_id)) as *mut u32, (*(info)).location_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).sp_id)) as *mut u32, (*(info)).sp_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).usptp_id)) as *mut u32, (*(info)).usptp_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).slice_id)) as *mut u32, (if (((*((*(info)).cluster)).slice_region) == ((((1 as i32)) as u32))) { (*(info)).slice_id } else { (!((0 as u32))) }));
    read_sel = (((((((((((({ {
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
(((((((*(info)).slice_id) as u64)) << (((21 as i32)) as u32))) & ((65011712 as u64))) } }) | ({ {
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
(((((((*(info)).location_id) as u64)) << (((18 as i32)) as u32))) & ((1835008 as u64))) } }))) | ({ {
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
(((((((*(info)).pipe_id) as u64)) << (((16 as i32)) as u32))) & ((196608 as u64))) } }))) | ({ {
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
(((((((*(info)).statetype_id) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | ({ {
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
(((((((*(info)).usptp_id) as u64)) << (((4 as i32)) as u32))) & ((240 as u64))) } }))) | ({ {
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
(((((*(info)).sp_id) as u64)) & ((15 as u64))) } }))) as u32);
    kgsl_regwrite(device, (((44653 as i32)) as u32), read_sel);
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv }; }
            if !((((*(ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            let mut count: u32 = (((((*(ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
            if ((count) == ((((1 as i32)) as u32))) {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((0 as i32)) as isize));
            } else {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((*(ptr).wrapping_offset(((0 as i32)) as isize))) | (((((-2147483648i128) as i32)) as u32)));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((1 as i32)) as isize));
            }
            {
                j = (*(ptr).wrapping_offset(((0 as i32)) as isize));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) <= ((*(ptr).wrapping_offset(((1 as i32)) as isize))))) { break '__kf_loop_2; }
                    (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = gen8_read_dbgahb(device, (*((*(info)).cluster)).regbase, j);
                }
            }
        }
    }
    return ((((size) as u64)).wrapping_add((28u64)));
}

// source line 852
unsafe extern "C" fn gen8_snapshot_cluster_dbgahb(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_mvc_regs_v3 = ((buf) as *mut kgsl_snapshot_mvc_regs_v3);
    let mut info: *mut gen8_sptp_cluster_registers_info = ((r#priv) as *mut gen8_sptp_cluster_registers_info);
    let mut ptr: *const u32 = (*((*(info)).cluster)).regs;
    let mut data: *mut u32 = (((buf).wrapping_offset(((28u64)) as isize)) as *mut u32);
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut size: u32 = ((((((adreno_snapshot_regs_count(ptr)) as u64)).wrapping_mul((4u64)))) as u32);
    if ((remain) < ((((28u64)).wrapping_add(((size) as u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_cluster_dbgahb\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut u32, (*(info)).context_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut u32, (*(info)).cluster_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).pipe_id)) as *mut u32, (*(info)).pipe_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).location_id)) as *mut u32, (*(info)).location_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).sp_id)) as *mut u32, (*(info)).sp_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).usptp_id)) as *mut u32, (*(info)).usptp_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).slice_id)) as *mut u32, (if (((*((*(info)).cluster)).slice_region) == ((((1 as i32)) as u32))) { (*(info)).slice_id } else { (!((0 as u32))) }));
    src = ((((((*(gen8_crashdump_registers)).hostptr) as *mut u8).wrapping_offset(((*(info)).offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
    {
        ptr = (*((*(info)).cluster)).regs;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv }; }
            if !((((*(ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            let mut cnt: u32 = (((((*(ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
            if ((cnt) == ((((1 as i32)) as u32))) {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((0 as i32)) as isize));
            } else {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((*(ptr).wrapping_offset(((0 as i32)) as isize))) | (((((-2147483648i128) as i32)) as u32)));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((1 as i32)) as isize));
            }
            memcpy(((data) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((((cnt) << (((2 as i32)) as u32))) as u64));
            { let __old = data; let __nv = __old.wrapping_offset((cnt) as isize); data = __nv; __nv };
            { let __old = src; let __nv = __old.wrapping_offset((cnt) as isize); src = __nv; __nv };
        }
    }
    return ((((size) as u64)).wrapping_add((28u64)));
}

// source line 896
unsafe extern "C" fn gen8_snapshot_dbgahb_regs(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) -> bool {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut sp: u32 = 0 as u32;
    let mut usptp: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut slice: u32 = 0 as u32;
    let mut ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut offset: u64 = (0 as u64);
    let mut info: gen8_sptp_cluster_registers_info = { let mut __init: gen8_sptp_cluster_registers_info = core::mem::zeroed();
__init.cluster = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_sptp_cluster_registers);
__init };
    let mut sptp_clusters: *mut gen8_sptp_cluster_registers = (*(gen8_snapshot_block_list)).sptp_clusters;
    let mut num_sptp_clusters: u64 = (*(gen8_snapshot_block_list)).num_sptp_clusters;
    if CD_SCRIPT_CHECK(device) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < (num_sptp_clusters))) { break '__kf_loop_1; }
                let mut cluster: *mut gen8_sptp_cluster_registers = ((((sptp_clusters).wrapping_offset((i) as isize))) as *mut gen8_sptp_cluster_registers);
                slice = (if (((*(cluster)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) } else { (((1 as i32)) as u32) });
                {
                    sp = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = sp; let __nv = (__old).wrapping_add(1); sp = __nv; __old }; }
                        if !(((sp) < ((*(cluster)).num_sps))) { break '__kf_loop_2; }
                        {
                            usptp = (0 as u32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = usptp; let __nv = (__old).wrapping_add(1); usptp = __nv; __old }; }
                                if !(((usptp) < ((*(cluster)).num_usptps))) { break '__kf_loop_3; }
                                {
                                    j = (0 as u32);
                                    let mut __kf_first_4: bool = true;
                                    '__kf_loop_4: loop {
                                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                        if !(((j) < (slice))) { break '__kf_loop_4; }
                                        (info).cluster = cluster;
                                        (info).location_id = (*(cluster)).location_id;
                                        (info).pipe_id = (*(cluster)).pipe_id;
                                        (info).usptp_id = usptp;
                                        (info).sp_id = sp;
                                        (info).slice_id = (if (((*(cluster)).slice_region) == ((((1 as i32)) as u32))) { j } else { (0 as u32) });
                                        (info).statetype_id = (*(cluster)).statetype;
                                        (info).cluster_id = (*(cluster)).cluster_id;
                                        (info).context_id = (*(cluster)).context_id;
                                        kgsl_snapshot_add_section(device, (((5379 as i32)) as u16), snapshot, Some(gen8_legacy_snapshot_cluster_dbgahb), (((((&raw mut (info))) as *mut gen8_sptp_cluster_registers_info)) as *mut core::ffi::c_void));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (num_sptp_clusters))) { break '__kf_loop_5; }
            let mut cluster: *mut gen8_sptp_cluster_registers = ((((sptp_clusters).wrapping_offset((i) as isize))) as *mut gen8_sptp_cluster_registers);
            slice = (if (((*(cluster)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) } else { (((1 as i32)) as u32) });
            (*(cluster)).offset = ((offset) as u32);
            {
                sp = (0 as u32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = sp; let __nv = (__old).wrapping_add(1); sp = __nv; __old }; }
                    if !(((sp) < ((*(cluster)).num_sps))) { break '__kf_loop_6; }
                    {
                        usptp = (0 as u32);
                        let mut __kf_first_7: bool = true;
                        '__kf_loop_7: loop {
                            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = usptp; let __nv = (__old).wrapping_add(1); usptp = __nv; __old }; }
                            if !(((usptp) < ((*(cluster)).num_usptps))) { break '__kf_loop_7; }
                            {
                                j = (0 as u32);
                                let mut __kf_first_8: bool = true;
                                '__kf_loop_8: loop {
                                    if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < (slice))) { break '__kf_loop_8; }
                                    let mut regs: *const u32 = (*(cluster)).regs;
                                    (info).cluster = cluster;
                                    (info).location_id = (*(cluster)).location_id;
                                    (info).pipe_id = (*(cluster)).pipe_id;
                                    (info).usptp_id = usptp;
                                    (info).sp_id = sp;
                                    (info).slice_id = (if (((*(cluster)).slice_region) == ((((1 as i32)) as u32))) { j } else { (0 as u32) });
                                    (info).statetype_id = (*(cluster)).statetype;
                                    (info).cluster_id = (*(cluster)).cluster_id;
                                    (info).context_id = (*(cluster)).context_id;
                                    (info).offset = offset;
                                    ptr = (((*(gen8_capturescript)).hostptr) as *mut u64);
                                    { let __old = ptr; let __nv = __old.wrapping_offset((CD_WRITE(ptr, (((44653 as i32)) as u32), (((((((((({ {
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
((((((j) as u64)) << (((21 as i32)) as u32))) & ((65011712 as u64))) } }) | ({ {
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
(((((((*(cluster)).location_id) as u64)) << (((18 as i32)) as u32))) & ((1835008 as u64))) } }))) | ({ {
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
(((((((*(cluster)).pipe_id) as u64)) << (((16 as i32)) as u32))) & ((196608 as u64))) } }))) | ({ {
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
(((((((*(cluster)).statetype) as u64)) << (((8 as i32)) as u32))) & ((65280 as u64))) } }))) | ({ {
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
((((((usptp) as u64)) << (((4 as i32)) as u32))) & ((240 as u64))) } }))) | ({ {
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
((((sp) as u64)) & ((15 as u64))) } })))) as isize); ptr = __nv; __nv };
                                    {
                                        let mut __kf_first_9: bool = true;
                                        '__kf_loop_9: loop {
                                            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = regs; let __nv = __old.wrapping_offset(((2 as i32)) as isize); regs = __nv; __nv }; }
                                            if !((((*(regs).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_9; }
                                            count = (((((*(regs).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(regs).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
                                            { let __old = ptr; let __nv = __old.wrapping_offset((CD_READ(ptr, (((((((49152 as i32)) as u32)).wrapping_add((*(regs).wrapping_offset(((0 as i32)) as isize))))).wrapping_sub((*(cluster)).regbase)), count, (((*(gen8_crashdump_registers)).gpuaddr).wrapping_add(offset)))) as isize); ptr = __nv; __nv };
                                            { let __old = offset; let __nv = __old.wrapping_add(((((count) as u64)).wrapping_mul((4u64)))); offset = __nv; __nv };
                                        }
                                    }
                                    CD_FINISH(ptr, ((offset) as u32));
                                    if (!(_gen8_do_crashdump(device))) {
                                        return ((0 as i32)) != 0;
                                    }
                                    kgsl_snapshot_add_section(device, (((5379 as i32)) as u16), snapshot, Some(gen8_snapshot_cluster_dbgahb), (((((&raw mut (info))) as *mut gen8_sptp_cluster_registers_info)) as *mut core::ffi::c_void));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 989
unsafe extern "C" fn gen8_legacy_snapshot_mvc(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_mvc_regs_v3 = ((buf) as *mut kgsl_snapshot_mvc_regs_v3);
    let mut data: *mut u32 = (((buf).wrapping_offset(((28u64)) as isize)) as *mut u32);
    let mut info: *mut gen8_cluster_registers_info = ((r#priv) as *mut gen8_cluster_registers_info);
    let mut ptr: *const u32 = (*((*(info)).cluster)).regs;
    let mut size: u32 = ((((((adreno_snapshot_regs_count(ptr)) as u64)).wrapping_mul((4u64)))) as u32);
    let mut j: u32 = 0 as u32;
    if ((remain) < ((((28u64)).wrapping_add(((size) as u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_legacy_snapshot_mvc\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"MVC REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut u32, (((if (((*(info)).context_id) == ((((3 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut u32, (*(info)).cluster_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).pipe_id)) as *mut u32, (*(info)).pipe_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).location_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).sp_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).usptp_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).slice_id)) as *mut u32, (if (((*((*(info)).cluster)).slice_region) == ((((1 as i32)) as u32))) { (*(info)).slice_id } else { (!((0 as u32))) }));
    kgsl_regwrite(device, (((2076 as i32)) as u32), (((((((((((8388608 as u64)) | ({ {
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
(((((((*(info)).slice_id) as u64)) << (((16 as i32)) as u32))) & ((458752 as u64))) } }))) | ({ {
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
(((((((*(info)).pipe_id) as u64)) << (((12 as i32)) as u32))) & ((61440 as u64))) } }))) | ({ {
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
(((((((*(info)).cluster_id) as u64)) << (((8 as i32)) as u32))) & ((3840 as u64))) } }))) | ({ {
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
(((((((*(info)).context_id) as u64)) << (((4 as i32)) as u32))) & ((48 as u64))) } }))) as u32));
    if !((*((*(info)).cluster)).sel).is_null() {
        kgsl_regwrite(device, (*((*((*(info)).cluster)).sel)).host_reg, (*((*((*(info)).cluster)).sel)).val);
    }
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv }; }
            if !((((*(ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            let mut count: u32 = (((((*(ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
            if ((count) == ((((1 as i32)) as u32))) {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((0 as i32)) as isize));
            } else {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((*(ptr).wrapping_offset(((0 as i32)) as isize))) | (((((-2147483648i128) as i32)) as u32)));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((1 as i32)) as isize));
            }
            {
                j = (*(ptr).wrapping_offset(((0 as i32)) as isize));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) <= ((*(ptr).wrapping_offset(((1 as i32)) as isize))))) { break '__kf_loop_2; }
                    kgsl_regread(device, j, { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old });
                }
            }
        }
    }
    return ((((size) as u64)).wrapping_add((28u64)));
}

// source line 1043
unsafe extern "C" fn gen8_snapshot_mvc(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_mvc_regs_v3 = ((buf) as *mut kgsl_snapshot_mvc_regs_v3);
    let mut info: *mut gen8_cluster_registers_info = ((r#priv) as *mut gen8_cluster_registers_info);
    let mut ptr: *const u32 = (*((*(info)).cluster)).regs;
    let mut data: *mut u32 = (((buf).wrapping_offset(((28u64)) as isize)) as *mut u32);
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cnt: u32 = 0 as u32;
    let mut size: u32 = ((((((adreno_snapshot_regs_count(ptr)) as u64)).wrapping_mul((4u64)))) as u32);
    if ((remain) < ((((28u64)).wrapping_add(((size) as u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_mvc\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"MVC REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut u32, (((if (((*(info)).context_id) == ((((3 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) as u32));
    core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut u32, (*(info)).cluster_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).pipe_id)) as *mut u32, (*(info)).pipe_id);
    core::ptr::write_unaligned(((&raw mut (*(header)).location_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).sp_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).usptp_id)) as *mut u32, (!((0 as u32))));
    core::ptr::write_unaligned(((&raw mut (*(header)).slice_id)) as *mut u32, (if (((*((*(info)).cluster)).slice_region) == ((((1 as i32)) as u32))) { (*(info)).slice_id } else { (!((0 as u32))) }));
    src = ((((((*(gen8_crashdump_registers)).hostptr) as *mut u8).wrapping_offset(((*(info)).offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv }; }
            if !((((*(ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            cnt = (((((*(ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
            if ((cnt) == ((((1 as i32)) as u32))) {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((0 as i32)) as isize));
            } else {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((*(ptr).wrapping_offset(((0 as i32)) as isize))) | (((((-2147483648i128) as i32)) as u32)));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((1 as i32)) as isize));
            }
            memcpy(((data) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((((cnt) << (((2 as i32)) as u32))) as u64));
            { let __old = src; let __nv = __old.wrapping_offset((cnt) as isize); src = __nv; __nv };
            { let __old = data; let __nv = __old.wrapping_offset((cnt) as isize); data = __nv; __nv };
        }
    }
    return ((((size) as u64)).wrapping_add((28u64)));
}

// source line 1088
unsafe extern "C" fn gen8_snapshot_mvc_regs(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut clusters: *mut gen8_cluster_registers, mut num_cluster: u64) -> bool {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut offset: u64 = (0 as u64);
    let mut count: u32 = 0 as u32;
    let mut slice: u32 = 0 as u32;
    let mut info: gen8_cluster_registers_info = { let mut __init: gen8_cluster_registers_info = core::mem::zeroed();
__init.cluster = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_cluster_registers);
__init };
    if CD_SCRIPT_CHECK(device) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < (num_cluster))) { break '__kf_loop_1; }
                let mut cluster: *mut gen8_cluster_registers = ((((clusters).wrapping_offset((i) as isize))) as *mut gen8_cluster_registers);
                slice = (if (((*(cluster)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) } else { (((1 as i32)) as u32) });
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (slice))) { break '__kf_loop_2; }
                        (info).cluster = cluster;
                        (info).pipe_id = (*(cluster)).pipe_id;
                        (info).cluster_id = (*(cluster)).cluster_id;
                        (info).context_id = (*(cluster)).context_id;
                        (info).slice_id = (if (((*(cluster)).slice_region) == ((((1 as i32)) as u32))) { j } else { (0 as u32) });
                        kgsl_snapshot_add_section(device, (((5379 as i32)) as u16), snapshot, Some(gen8_legacy_snapshot_mvc), (((((&raw mut (info))) as *mut gen8_cluster_registers_info)) as *mut core::ffi::c_void));
                    }
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < (num_cluster))) { break '__kf_loop_3; }
            let mut cluster: *mut gen8_cluster_registers = ((((clusters).wrapping_offset((i) as isize))) as *mut gen8_cluster_registers);
            slice = (if (((*(cluster)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) } else { (((1 as i32)) as u32) });
            (*(cluster)).offset = ((offset) as u32);
            {
                j = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (slice))) { break '__kf_loop_4; }
                    let mut regs: *const u32 = (*(cluster)).regs;
                    (info).cluster = cluster;
                    (info).pipe_id = (*(cluster)).pipe_id;
                    (info).cluster_id = (*(cluster)).cluster_id;
                    (info).context_id = (*(cluster)).context_id;
                    (info).slice_id = (if (((*(cluster)).slice_region) == ((((1 as i32)) as u32))) { j } else { (0 as u32) });
                    (info).offset = offset;
                    ptr = (((*(gen8_capturescript)).hostptr) as *mut u64);
                    { let __old = ptr; let __nv = __old.wrapping_offset((CD_WRITE(ptr, (((2078 as i32)) as u32), (((((((((8388608 as u64)) | ({ {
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
((((((j) as u64)) << (((16 as i32)) as u32))) & ((458752 as u64))) } }))) | ({ {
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
(((((((*(cluster)).pipe_id) as u64)) << (((12 as i32)) as u32))) & ((61440 as u64))) } }))) | ({ {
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
(((((((*(cluster)).cluster_id) as u64)) << (((8 as i32)) as u32))) & ((3840 as u64))) } }))) | ({ {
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
(((((((*(cluster)).context_id) as u64)) << (((4 as i32)) as u32))) & ((48 as u64))) } })))) as isize); ptr = __nv; __nv };
                    if !((*(cluster)).sel).is_null() {
                        { let __old = ptr; let __nv = __old.wrapping_offset((CD_WRITE(ptr, (*((*(cluster)).sel)).cd_reg, (((*((*(cluster)).sel)).val) as u64))) as isize); ptr = __nv; __nv };
                    }
                    {
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = regs; let __nv = __old.wrapping_offset(((2 as i32)) as isize); regs = __nv; __nv }; }
                            if !((((*(regs).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_5; }
                            count = (((((*(regs).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(regs).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
                            { let __old = ptr; let __nv = __old.wrapping_offset((CD_READ(ptr, (*(regs).wrapping_offset(((0 as i32)) as isize)), count, (((*(gen8_crashdump_registers)).gpuaddr).wrapping_add(offset)))) as isize); ptr = __nv; __nv };
                            { let __old = offset; let __nv = __old.wrapping_add(((((count) as u64)).wrapping_mul((4u64)))); offset = __nv; __nv };
                        }
                    }
                    CD_FINISH(ptr, ((offset) as u32));
                    if (!(_gen8_do_crashdump(device))) {
                        return ((0 as i32)) != 0;
                    }
                    kgsl_snapshot_add_section(device, (((5379 as i32)) as u16), snapshot, Some(gen8_snapshot_mvc), (((((&raw mut (info))) as *mut gen8_cluster_registers_info)) as *mut core::ffi::c_void));
                }
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1166
unsafe extern "C" fn gen8_dbgc_debug_bus_read(mut device: *mut kgsl_device, mut block_id: u32, mut index: u32, mut val: *mut u32) {
    let mut reg: u32 = 0 as u32;
    reg = (((({ {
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
((((index) as u64)) & ((255 as u64))) } }) | ({ {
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
((((((block_id) as u64)) << (((16 as i32)) as u32))) & ((33488896 as u64))) } }))) as u32);
    kgsl_regwrite(device, (((1536 as i32)) as u32), reg);
    kgsl_regwrite(device, (((1537 as i32)) as u32), reg);
    kgsl_regwrite(device, (((1538 as i32)) as u32), reg);
    kgsl_regwrite(device, (((1539 as i32)) as u32), reg);
    udelay((((1 as i32)) as u64));
    kgsl_regread(device, (((1584 as i32)) as u32), val);
    { let __old = val; let __nv = (__old).wrapping_offset(1); val = __nv; __old };
    kgsl_regread(device, (((1583 as i32)) as u32), val);
}

// source line 1191
unsafe extern "C" fn gen8_snapshot_dbgc_debugbus_block(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_debugbus = ((buf) as *mut kgsl_snapshot_debugbus);
    let mut block: *const u32 = ((r#priv) as *const u32);
    let mut i: u32 = 0 as u32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    if ((remain) < ((2056 as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_dbgc_debugbus_block\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"DEBUGBUS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (((*(block))) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, (512 as i32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((256 as i32)) as u32)))) { break '__kf_loop_1; }
            gen8_dbgc_debug_bus_read(device, (*(block)), i, ((((data).wrapping_offset((((i).wrapping_mul((((2 as i32)) as u32)))) as isize))) as *mut u32));
        }
    }
    return (2056 as u64);
}

// source line 1214
unsafe extern "C" fn gen8_dbgc_side_debug_bus_read(mut device: *mut kgsl_device, mut block_id: u32, mut index: u32, mut val: *mut u32) {
    let mut reg: u32 = (((({ {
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
((((index) as u64)) & ((255 as u64))) } }) | ({ {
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
((((((block_id) as u64)) << (((16 as i32)) as u32))) & ((33488896 as u64))) } }))) as u32);
    kgsl_regwrite(device, (((1536 as i32)) as u32), reg);
    kgsl_regwrite(device, (((1537 as i32)) as u32), reg);
    kgsl_regwrite(device, (((1538 as i32)) as u32), reg);
    kgsl_regwrite(device, (((1539 as i32)) as u32), reg);
    udelay((((1 as i32)) as u64));
    reg = kgsl_regmap_read((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((1574 as i32)) as u32));
    (*(val)) = (({ {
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
((((((reg) as u64)) & ((251658240 as u64)))) >> (((24 as i32)) as u32)) } }) as u32);
}

// source line 1236
unsafe extern "C" fn gen8_snapshot_dbgc_side_debugbus_block(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_side_debugbus = ((buf) as *mut kgsl_snapshot_side_debugbus);
    let mut block: *const u32 = ((r#priv) as *const u32);
    let mut i: i32 = 0 as i32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((12u64)) as isize)) as *mut u32);
    let mut size: u64 = (1036 as u64);
    if ((remain) < (size)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_dbgc_side_debugbus_block\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"DEBUGBUS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (((*(block))) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, (256 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).valid_data)) as *mut i32, (4 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            gen8_dbgc_side_debug_bus_read(device, (*(block)), ((i) as u32), ((((data).wrapping_offset((i) as isize))) as *mut u32));
        }
    }
    return size;
}

// source line 1262
unsafe extern "C" fn gen8_cx_debug_bus_read(mut device: *mut kgsl_device, mut block_id: u32, mut index: u32, mut val: *mut u32) {
    let mut reg: u32 = (((({ {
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
((((index) as u64)) & ((255 as u64))) } }) | ({ {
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
((((((block_id) as u64)) << (((16 as i32)) as u32))) & ((33488896 as u64))) } }))) as u32);
    kgsl_regwrite(device, (((99328 as i32)) as u32), reg);
    kgsl_regwrite(device, (((99329 as i32)) as u32), reg);
    kgsl_regwrite(device, (((99330 as i32)) as u32), reg);
    kgsl_regwrite(device, (((99331 as i32)) as u32), reg);
    udelay((((1 as i32)) as u64));
    kgsl_regread(device, (((99376 as i32)) as u32), val);
    { let __old = val; let __nv = (__old).wrapping_offset(1); val = __nv; __old };
    kgsl_regread(device, (((99375 as i32)) as u32), val);
}

// source line 1288
unsafe extern "C" fn gen8_snapshot_cx_dbgc_debugbus_block(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_debugbus = ((buf) as *mut kgsl_snapshot_debugbus);
    let mut block: *const u32 = ((r#priv) as *const u32);
    let mut i: i32 = 0 as i32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    if ((remain) < ((2056 as u64))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_cx_dbgc_debugbus_block\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"DEBUGBUS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (((*(block))) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, (512 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            gen8_cx_debug_bus_read(device, (*(block)), ((i) as u32), ((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as *mut u32));
        }
    }
    return (2056 as u64);
}

// source line 1312
unsafe extern "C" fn gen8_cx_side_debug_bus_read(mut device: *mut kgsl_device, mut block_id: u32, mut index: u32, mut val: *mut u32) {
    let mut reg: u32 = (((({ {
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
((((index) as u64)) & ((255 as u64))) } }) | ({ {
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
((((((block_id) as u64)) << (((16 as i32)) as u32))) & ((33488896 as u64))) } }))) as u32);
    kgsl_regwrite(device, (((99328 as i32)) as u32), reg);
    kgsl_regwrite(device, (((99329 as i32)) as u32), reg);
    kgsl_regwrite(device, (((99330 as i32)) as u32), reg);
    kgsl_regwrite(device, (((99331 as i32)) as u32), reg);
    udelay((((1 as i32)) as u64));
    kgsl_regread(device, (((99366 as i32)) as u32), (((&raw mut (reg))) as *mut u32));
    (*(val)) = (({ {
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
((((((reg) as u64)) & ((251658240 as u64)))) >> (((24 as i32)) as u32)) } }) as u32);
}

// source line 1337
unsafe extern "C" fn gen8_snapshot_cx_side_dbgc_debugbus_block(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_side_debugbus = ((buf) as *mut kgsl_snapshot_side_debugbus);
    let mut block: *const u32 = ((r#priv) as *const u32);
    let mut i: i32 = 0 as i32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((12u64)) as isize)) as *mut u32);
    let mut size: u64 = (1036 as u64);
    if ((remain) < (size)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_cx_side_dbgc_debugbus_block\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"DEBUGBUS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (((*(block))) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, (256 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).valid_data)) as *mut i32, (4 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            gen8_cx_side_debug_bus_read(device, (*(block)), ((i) as u32), ((((data).wrapping_offset((i) as isize))) as *mut u32));
        }
    }
    return size;
}

// source line 1362
unsafe extern "C" fn gen8_snapshot_cx_debugbus(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: u32 = 0 as u32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_regwrite(device, (((99332 as i32)) as u32), (((4026531840 as u64)) as u32));
    kgsl_regwrite(device, (((99333 as i32)) as u32), (((251658240 as u64)) as u32));
    kgsl_regwrite(device, (((99336 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99337 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99338 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99339 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99344 as i32)) as u32), (((1985229328 as u64)) as u32));
    kgsl_regwrite(device, (((99345 as i32)) as u32), (((4275878552 as u64)) as u32));
    kgsl_regwrite(device, (((99340 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99341 as i32)) as u32), (0 as u32));
    if (!(kgsl_regmap_valid_offset((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((99328 as i32)) as u32)))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((*(gen8_snapshot_block_list)).cx_debugbus_blocks_len))) { break '__kf_loop_1; }
            kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(gen8_snapshot_cx_dbgc_debugbus_block), (((((((*(gen8_snapshot_block_list)).cx_debugbus_blocks).wrapping_offset((i) as isize))) as *const u32)) as *mut core::ffi::c_void));
            kgsl_snapshot_add_section(device, (((6145 as i32)) as u16), snapshot, Some(gen8_snapshot_cx_side_dbgc_debugbus_block), (((((((*(gen8_snapshot_block_list)).cx_debugbus_blocks).wrapping_offset((i) as isize))) as *const u32)) as *mut core::ffi::c_void));
        }
    }
}

// source line 1418
unsafe extern "C" fn gen8_snapshot_debugbus(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: u32 = 0 as u32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_regwrite(device, (((1540 as i32)) as u32), (((4026531840 as u64)) as u32));
    kgsl_regwrite(device, (((1541 as i32)) as u32), (((251658240 as u64)) as u32));
    kgsl_regwrite(device, (((1544 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1545 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1546 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1547 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1552 as i32)) as u32), (((1985229328 as u64)) as u32));
    kgsl_regwrite(device, (((1553 as i32)) as u32), (((4275878552 as u64)) as u32));
    kgsl_regwrite(device, (((1548 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1549 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1550 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1551 as i32)) as u32), (0 as u32));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((*(gen8_snapshot_block_list)).debugbus_blocks_len))) { break '__kf_loop_1; }
            kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(gen8_snapshot_dbgc_debugbus_block), (((((((*(gen8_snapshot_block_list)).debugbus_blocks).wrapping_offset((i) as isize))) as *const u32)) as *mut core::ffi::c_void));
            kgsl_snapshot_add_section(device, (((6145 as i32)) as u16), snapshot, Some(gen8_snapshot_dbgc_side_debugbus_block), (((((((*(gen8_snapshot_block_list)).debugbus_blocks).wrapping_offset((i) as isize))) as *const u32)) as *mut core::ffi::c_void));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((*(gen8_snapshot_block_list)).gbif_debugbus_blocks_len))) { break '__kf_loop_2; }
            kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(gen8_snapshot_dbgc_debugbus_block), (((((((*(gen8_snapshot_block_list)).gbif_debugbus_blocks).wrapping_offset((i) as isize))) as *const u32)) as *mut core::ffi::c_void));
            kgsl_snapshot_add_section(device, (((6145 as i32)) as u16), snapshot, Some(gen8_snapshot_dbgc_side_debugbus_block), (((((((*(gen8_snapshot_block_list)).gbif_debugbus_blocks).wrapping_offset((i) as isize))) as *const u32)) as *mut core::ffi::c_void));
        }
    }
}

// source line 1482
unsafe extern "C" fn gen8_reglist_snapshot(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) -> bool {
    let mut ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut offset: u64 = (0 as u64);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut r: u32 = 0 as u32;
    let mut slices: u32 = 0 as u32;
    let mut reg_list: *mut gen8_reg_list = (*(gen8_snapshot_block_list)).reg_list;
    let mut info: gen8_reg_list_info = { let mut __init: gen8_reg_list_info = core::mem::zeroed();
__init.regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_reg_list);
__init };
    if CD_SCRIPT_CHECK(device) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(!(((*(reg_list).wrapping_offset((i) as isize))).regs).is_null()) { break '__kf_loop_1; }
                let mut regs: *mut gen8_reg_list = ((((reg_list).wrapping_offset((i) as isize))) as *mut gen8_reg_list);
                slices = (if (((*(regs)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) } else { (((1 as i32)) as u32) });
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (slices))) { break '__kf_loop_2; }
                        (info).regs = regs;
                        (info).slice_id = (if (((*(regs)).slice_region) == ((((1 as i32)) as u32))) { j } else { (0 as u32) });
                        kgsl_snapshot_add_section(device, (((5379 as i32)) as u16), snapshot, Some(gen8_legacy_snapshot_registers), (((((&raw mut (info))) as *mut gen8_reg_list_info)) as *mut core::ffi::c_void));
                    }
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(!(((*(reg_list).wrapping_offset((i) as isize))).regs).is_null()) { break '__kf_loop_3; }
            let mut regs: *mut gen8_reg_list = ((((reg_list).wrapping_offset((i) as isize))) as *mut gen8_reg_list);
            slices = (if (((*(regs)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) } else { (((1 as i32)) as u32) });
            (*(regs)).offset = offset;
            {
                j = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (slices))) { break '__kf_loop_4; }
                    let mut regs_ptr: *const u32 = (*(regs)).regs;
                    ptr = (((*(gen8_capturescript)).hostptr) as *mut u64);
                    { let __old = ptr; let __nv = __old.wrapping_offset((CD_WRITE(ptr, (((2078 as i32)) as u32), (((8388608 as u64)) | ({ {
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
((((((j) as u64)) << (((16 as i32)) as u32))) & ((458752 as u64))) } })))) as isize); ptr = __nv; __nv };
                    if !((*(regs)).sel).is_null() {
                        { let __old = ptr; let __nv = __old.wrapping_offset((CD_WRITE(ptr, (*((*(regs)).sel)).cd_reg, (((*((*(regs)).sel)).val) as u64))) as isize); ptr = __nv; __nv };
                    }
                    (info).regs = regs;
                    (info).slice_id = (if (((*(regs)).slice_region) == ((((1 as i32)) as u32))) { j } else { (0 as u32) });
                    (info).offset = offset;
                    {
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = regs_ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); regs_ptr = __nv; __nv }; }
                            if !((((*(regs_ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_5; }
                            r = (((((*(regs_ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(regs_ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
                            { let __old = ptr; let __nv = __old.wrapping_offset((CD_READ(ptr, (*(regs_ptr).wrapping_offset(((0 as i32)) as isize)), r, (((*(gen8_crashdump_registers)).gpuaddr).wrapping_add(offset)))) as isize); ptr = __nv; __nv };
                            { let __old = offset; let __nv = __old.wrapping_add(((((r) as u64)).wrapping_mul((4u64)))); offset = __nv; __nv };
                        }
                    }
                    CD_FINISH(ptr, ((offset) as u32));
                    if (!(_gen8_do_crashdump(device))) {
                        return ((0 as i32)) != 0;
                    }
                    kgsl_snapshot_add_section(device, (((5379 as i32)) as u16), snapshot, Some(gen8_snapshot_registers), (((((&raw mut (info))) as *mut gen8_reg_list_info)) as *mut core::ffi::c_void));
                }
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1548
unsafe extern "C" fn gen8_snapshot_cx_misc_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut ptr: *const u32 = ((((r#priv) as *mut u32)) as *const u32);
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut data: *mut u32 = ((buf) as *mut u32);
    let mut size: u64 = ((((adreno_snapshot_regs_count(ptr)) as u64)).wrapping_mul((4u64)));
    if ((remain) < (size)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_snapshot_cx_misc_registers\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"CX_MISC REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    src = (((*(gen8_crashdump_registers)).hostptr) as *mut u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); ptr = __nv; __nv }; }
            if !((((*(ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
            let mut cnt: u32 = (((((*(ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
            if ((cnt) == ((((1 as i32)) as u32))) {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (((((2147483648 as u64)) | ((((*(ptr).wrapping_offset(((0 as i32)) as isize))) as u64)))) as u32);
            } else {
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*(ptr).wrapping_offset(((0 as i32)) as isize));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = cnt;
            }
            memcpy(((data) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), ((((cnt) << (((2 as i32)) as u32))) as u64));
            { let __old = data; let __nv = __old.wrapping_offset((cnt) as isize); data = __nv; __nv };
            { let __old = src; let __nv = __old.wrapping_offset((cnt) as isize); src = __nv; __nv };
        }
    }
    return size;
}

// source line 1580
unsafe extern "C" fn gen8_cx_misc_regs_snapshot(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) -> bool {
    let mut ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut offset: u64 = 0 as u64;
    let mut regs_ptr: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut r: u32 = 0 as u32;
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_legacy_snapshot: {
        offset = (0 as u64);
        regs_ptr = (*(gen8_snapshot_block_list)).cx_misc_regs;
        if (((((((CD_SCRIPT_CHECK(device)) as i32)) != 0) || ((!(gen8_gmu_rpmh_pwr_state_is_active(device)))))) || ((!(gen8_gmu_gx_is_on({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }))))) {
            break '__lbl_legacy_snapshot;
        }
        ptr = (((*(gen8_capturescript)).hostptr) as *mut u64);
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = regs_ptr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); regs_ptr = __nv; __nv }; }
                if !((((*(regs_ptr).wrapping_offset(((0 as i32)) as isize))) != ((!((0 as u32)))))) { break '__kf_loop_1; }
                r = (((((*(regs_ptr).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*(regs_ptr).wrapping_offset(((0 as i32)) as isize))))).wrapping_add((((1 as i32)) as u32)));
                { let __old = ptr; let __nv = __old.wrapping_offset((CD_READ(ptr, (*(regs_ptr).wrapping_offset(((0 as i32)) as isize)), r, (((*(gen8_crashdump_registers)).gpuaddr).wrapping_add(offset)))) as isize); ptr = __nv; __nv };
                { let __old = offset; let __nv = __old.wrapping_add(((((r) as u64)).wrapping_mul((4u64)))); offset = __nv; __nv };
            }
        }
        CD_FINISH(ptr, ((offset) as u32));
        if _gen8_do_crashdump(device) {
            kgsl_snapshot_add_section(device, (((514 as i32)) as u16), snapshot, Some(gen8_snapshot_cx_misc_registers), (((*(gen8_snapshot_block_list)).cx_misc_regs) as *mut core::ffi::c_void));
            return ((1 as i32)) != 0;
        } else {
            return ((0 as i32)) != 0;
        }
    } // label: legacy_snapshot
    regs_ptr = (*(gen8_snapshot_block_list)).cx_misc_regs;
    if (!(kgsl_regmap_valid_offset((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*(regs_ptr).wrapping_offset(((0 as i32)) as isize))))) {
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
    __warn_printk(((b"cx_misc registers are not defined in device tree\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_gen8_snapshot_153();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
        return ((1 as i32)) != 0;
    }
    kgsl_snapshot_add_section(device, (((514 as i32)) as u16), snapshot, Some(adreno_snapshot_registers_v2), ((regs_ptr) as *mut core::ffi::c_void));
    return ((1 as i32)) != 0;
    false
}

// source line 1627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_snapshot_external_core_regs(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut external_core_regs: *mut *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u32);
    let mut i: u32 = 0 as u32;
    let mut num_external_core_regs: u32 = 0 as u32;
    let mut gpucore: *const adreno_gen8_core = to_gen8_core({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    gen8_snapshot_block_list = (*(gpucore)).gen8_snapshot_block_list;
    external_core_regs = (*(gen8_snapshot_block_list)).external_core_regs;
    num_external_core_regs = (((*(gen8_snapshot_block_list)).num_external_core_regs) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_external_core_regs))) { break '__kf_loop_1; }
            kgsl_snapshot_add_section(device, (((514 as i32)) as u16), snapshot, Some(adreno_snapshot_registers_v2), (((*(external_core_regs).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
        }
    }
}

// source line 1652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_snapshot(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut i: u32 = 0 as u32;
    let mut slice_mask: u32 = 0 as u32;
    let mut gpucore: *const adreno_gen8_core = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_gen8_core);
    let mut is_current_rt: i32 = 0 as i32;
    let mut regs: *mut gen8_reg_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_reg_list);
    let mut info: gen8_reg_list_info = core::mem::zeroed::<gen8_reg_list_info>();
    let mut j: u32 = 0 as u32;
    let mut slices: u32 = 0 as u32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gpucore = to_gen8_core({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
        gen8_crashdump_timedout = ((0 as i32)) != 0;
        gen8_snapshot_block_list = (*(gpucore)).gen8_snapshot_block_list;
        if (!(gmu_core_isenabled(device))) {
            gen8_snapshot_external_core_regs(device, snapshot);
            if (!(gen8_cx_misc_regs_snapshot(device, snapshot))) {
                return;
            }
        }
        gen8_snapshot_cx_debugbus(adreno_dev, snapshot);
        if (((!(gen8_gmu_rpmh_pwr_state_is_active(device)))) || ((!(gen8_gmu_gx_is_on(adreno_dev))))) {
            return;
        }
        gen8_snapshot_trace_buffer(device, snapshot);
        gen8_snapshot_debugbus(adreno_dev, snapshot);
        is_current_rt = ((rt_task(get_current())) as i32);
        if (is_current_rt) != 0 {
            sched_set_normal(get_current(), (0 as i32));
        }
        gen8_regread64_aperture(device, (((2304 as i32)) as u32), (((2305 as i32)) as u32), (((&raw mut (*(snapshot)).ib1base)) as *mut u64), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread64_aperture(device, (((2308 as i32)) as u32), (((2309 as i32)) as u32), (((&raw mut (*(snapshot)).ib2base)) as *mut u64), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread64_aperture(device, (((2312 as i32)) as u32), (((2313 as i32)) as u32), (((&raw mut (*(snapshot)).ib3base)) as *mut u64), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2306 as i32)) as u32), (((&raw mut (*(snapshot)).ib1size)) as *mut u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2310 as i32)) as u32), (((&raw mut (*(snapshot)).ib2size)) as *mut u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        gen8_regread_aperture(device, (((2314 as i32)) as u32), (((&raw mut (*(snapshot)).ib3size)) as *mut u32), (((1 as i32)) as u32), (0 as u32), (0 as u32));
        if ((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0 {
            gen8_regread64_aperture(device, (((2304 as i32)) as u32), (((2305 as i32)) as u32), (((&raw mut (*(snapshot)).ib1base_lpac)) as *mut u64), (((3 as i32)) as u32), (0 as u32), (0 as u32));
            gen8_regread64_aperture(device, (((2308 as i32)) as u32), (((2309 as i32)) as u32), (((&raw mut (*(snapshot)).ib2base_lpac)) as *mut u64), (((3 as i32)) as u32), (0 as u32), (0 as u32));
            gen8_regread_aperture(device, (((2306 as i32)) as u32), (((&raw mut (*(snapshot)).ib1size_lpac)) as *mut u32), (((3 as i32)) as u32), (0 as u32), (0 as u32));
            gen8_regread_aperture(device, (((2310 as i32)) as u32), (((&raw mut (*(snapshot)).ib2size_lpac)) as *mut u32), (((3 as i32)) as u32), (0 as u32), (0 as u32));
        }
        gen8_host_aperture_set(adreno_dev, (0 as u32), (0 as u32), (0 as u32));
        slice_mask = (((((((((1 as i32)) << ((gen8_get_num_slices(adreno_dev)) as u32))).wrapping_sub((1 as i32)))) << (((4 as i32)) as u32))) as u32);
        kgsl_regwrite(device, (((46 as i32)) as u32), (((((3 as u64)) | (((slice_mask) as u64)))) as u32));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((*(gen8_snapshot_block_list)).num_pre_crashdumper_regs))) { break '__kf_loop_1; }
                regs = (((((*(gen8_snapshot_block_list)).pre_crashdumper_regs).wrapping_offset((i) as isize))) as *mut gen8_reg_list);
                info = { let mut __init: gen8_reg_list_info = core::mem::zeroed();
__init.regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_reg_list);
__init };
                slices = (if (((*(regs)).slice_region) == ((((1 as i32)) as u32))) { gen8_get_num_slices(adreno_dev) } else { (((1 as i32)) as u32) });
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (slices))) { break '__kf_loop_2; }
                        (info).regs = regs;
                        (info).slice_id = (if (((*(regs)).slice_region) == ((((1 as i32)) as u32))) { j } else { (0 as u32) });
                        kgsl_snapshot_add_section(device, (((5379 as i32)) as u16), snapshot, Some(gen8_legacy_snapshot_registers), (((((&raw mut (info))) as *mut gen8_reg_list_info)) as *mut core::ffi::c_void));
                    }
                }
            }
        }
        if (!(gen8_reglist_snapshot(device, snapshot))) {
            break '__lbl_err;
        }
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((*(gen8_snapshot_block_list)).index_registers_len))) { break '__kf_loop_3; }
                kgsl_regwrite(device, (((2076 as i32)) as u32), (((((8388608 as u64)) | ({ {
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
((((((((*((*(gen8_snapshot_block_list)).index_registers).wrapping_offset((i) as isize))).pipe_id) as u64)) << (((12 as i32)) as u32))) & ((61440 as u64))) } }))) as u32));
                kgsl_snapshot_indexed_registers_v2(device, snapshot, ((*((*(gen8_snapshot_block_list)).index_registers).wrapping_offset((i) as isize))).addr, ((*((*(gen8_snapshot_block_list)).index_registers).wrapping_offset((i) as isize))).data, (0 as u32), ((*((*(gen8_snapshot_block_list)).index_registers).wrapping_offset((i) as isize))).size, ((*((*(gen8_snapshot_block_list)).index_registers).wrapping_offset((i) as isize))).pipe_id, (!((0 as u32))));
            }
        }
        gen8_snapshot_mempool(device, snapshot);
        if (!(gen8_snapshot_mvc_regs(device, snapshot, (*(gen8_snapshot_block_list)).cp_clusters, (*(gen8_snapshot_block_list)).num_cp_clusters))) {
            break '__lbl_err;
        }
        if (!(gen8_snapshot_mvc_regs(device, snapshot, (*(gen8_snapshot_block_list)).clusters, (*(gen8_snapshot_block_list)).num_clusters))) {
            break '__lbl_err;
        }
        if (!(gen8_snapshot_dbgahb_regs(device, snapshot))) {
            break '__lbl_err;
        }
        if (!(gen8_snapshot_shader(device, snapshot))) {
            break '__lbl_err;
        }
        kgsl_regwrite(device, (((46 as i32)) as u32), (0 as u32));
    } // label: err
    adreno_snapshot_preemption_record(device, snapshot);
    if (is_current_rt) != 0 {
        sched_set_fifo(get_current());
    }
}

// source line 1799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_crashdump_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = adreno_allocate_global(device, (((&raw mut (gen8_capturescript))) as *mut *mut kgsl_memdesc), (204800 as u64), (0 as u32), (16777216 as u64), (((64 as u64)) as u32), ((b"capturescript\0".as_ptr()) as *const u8));
    if (!((ret) != 0)) {
        ret = adreno_allocate_global(device, (((&raw mut (gen8_crashdump_registers))) as *mut *mut kgsl_memdesc), (819200 as u64), (0 as u32), (0 as u64), (((64 as u64)) as u32), ((b"capturescript_regs\0".as_ptr()) as *const u8));
    }
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to init crashdumper err = %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
}

