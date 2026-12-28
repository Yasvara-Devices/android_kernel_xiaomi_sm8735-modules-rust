// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a6xx_gmu_snapshot
// Source: qcom/opensource/graphics-kernel/adreno_a6xx_gmu_snapshot.c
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
    pub static a6xx_gmu_gx_registers: [u32; 36] = unsafe { { let mut __init: [u32; 36] = core::mem::zeroed();
__init[0] = (((108544 as i32)) as u32);
__init[1] = (((108544 as i32)) as u32);
__init[2] = (((108560 as i32)) as u32);
__init[3] = (((108563 as i32)) as u32);
__init[4] = (((108566 as i32)) as u32);
__init[5] = (((108566 as i32)) as u32);
__init[6] = (((108568 as i32)) as u32);
__init[7] = (((108571 as i32)) as u32);
__init[8] = (((108574 as i32)) as u32);
__init[9] = (((108574 as i32)) as u32);
__init[10] = (((108576 as i32)) as u32);
__init[11] = (((108579 as i32)) as u32);
__init[12] = (((108582 as i32)) as u32);
__init[13] = (((108582 as i32)) as u32);
__init[14] = (((108584 as i32)) as u32);
__init[15] = (((108587 as i32)) as u32);
__init[16] = (((108590 as i32)) as u32);
__init[17] = (((108590 as i32)) as u32);
__init[18] = (((108592 as i32)) as u32);
__init[19] = (((108595 as i32)) as u32);
__init[20] = (((108598 as i32)) as u32);
__init[21] = (((108598 as i32)) as u32);
__init[22] = (((108600 as i32)) as u32);
__init[23] = (((108603 as i32)) as u32);
__init[24] = (((108606 as i32)) as u32);
__init[25] = (((108606 as i32)) as u32);
__init[26] = (((108608 as i32)) as u32);
__init[27] = (((108611 as i32)) as u32);
__init[28] = (((108614 as i32)) as u32);
__init[29] = (((108614 as i32)) as u32);
__init[30] = (((108672 as i32)) as u32);
__init[31] = (((108676 as i32)) as u32);
__init[32] = (((108800 as i32)) as u32);
__init[33] = (((108843 as i32)) as u32);
__init[34] = (((108864 as i32)) as u32);
__init[35] = (((108864 as i32)) as u32);
__init } };
    pub static a6xx_gmu_tcm_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((111616 as i32)) as u32);
__init[1] = (((115711 as i32)) as u32);
__init[2] = (((115712 as i32)) as u32);
__init[3] = (((119807 as i32)) as u32);
__init } };
    pub static a6xx_gmu_registers: [u32; 72] = unsafe { { let mut __init: [u32; 72] = core::mem::zeroed();
__init[0] = (((128000 as i32)) as u32);
__init[1] = (((128007 as i32)) as u32);
__init[2] = (((128016 as i32)) as u32);
__init[3] = (((128018 as i32)) as u32);
__init[4] = (((128256 as i32)) as u32);
__init[5] = (((128256 as i32)) as u32);
__init[6] = (((128263 as i32)) as u32);
__init[7] = (((128266 as i32)) as u32);
__init[8] = (((129024 as i32)) as u32);
__init[9] = (((129028 as i32)) as u32);
__init[10] = (((129031 as i32)) as u32);
__init[11] = (((129032 as i32)) as u32);
__init[12] = (((129035 as i32)) as u32);
__init[13] = (((129036 as i32)) as u32);
__init[14] = (((129039 as i32)) as u32);
__init[15] = (((129052 as i32)) as u32);
__init[16] = (((129060 as i32)) as u32);
__init[17] = (((129066 as i32)) as u32);
__init[18] = (((129069 as i32)) as u32);
__init[19] = (((129072 as i32)) as u32);
__init[20] = (((129088 as i32)) as u32);
__init[21] = (((129107 as i32)) as u32);
__init[22] = (((129159 as i32)) as u32);
__init[23] = (((129161 as i32)) as u32);
__init[24] = (((129184 as i32)) as u32);
__init[25] = (((129186 as i32)) as u32);
__init[26] = (((129188 as i32)) as u32);
__init[27] = (((129199 as i32)) as u32);
__init[28] = (((129216 as i32)) as u32);
__init[29] = (((129219 as i32)) as u32);
__init[30] = (((129232 as i32)) as u32);
__init[31] = (((129232 as i32)) as u32);
__init[32] = (((129252 as i32)) as u32);
__init[33] = (((129252 as i32)) as u32);
__init[34] = (((129256 as i32)) as u32);
__init[35] = (((129260 as i32)) as u32);
__init[36] = (((129280 as i32)) as u32);
__init[37] = (((129283 as i32)) as u32);
__init[38] = (((129344 as i32)) as u32);
__init[39] = (((129344 as i32)) as u32);
__init[40] = (((129346 as i32)) as u32);
__init[41] = (((129348 as i32)) as u32);
__init[42] = (((129356 as i32)) as u32);
__init[43] = (((129357 as i32)) as u32);
__init[44] = (((129359 as i32)) as u32);
__init[45] = (((129361 as i32)) as u32);
__init[46] = (((129364 as i32)) as u32);
__init[47] = (((129364 as i32)) as u32);
__init[48] = (((129367 as i32)) as u32);
__init[49] = (((129368 as i32)) as u32);
__init[50] = (((129373 as i32)) as u32);
__init[51] = (((129373 as i32)) as u32);
__init[52] = (((129378 as i32)) as u32);
__init[53] = (((129378 as i32)) as u32);
__init[54] = (((129380 as i32)) as u32);
__init[55] = (((129381 as i32)) as u32);
__init[56] = (((129408 as i32)) as u32);
__init[57] = (((129414 as i32)) as u32);
__init[58] = (((129424 as i32)) as u32);
__init[59] = (((129438 as i32)) as u32);
__init[60] = (((129472 as i32)) as u32);
__init[61] = (((129472 as i32)) as u32);
__init[62] = (((129477 as i32)) as u32);
__init[63] = (((129484 as i32)) as u32);
__init[64] = (((129504 as i32)) as u32);
__init[65] = (((129506 as i32)) as u32);
__init[66] = (((129520 as i32)) as u32);
__init[67] = (((129520 as i32)) as u32);
__init[68] = (((129536 as i32)) as u32);
__init[69] = (((129537 as i32)) as u32);
__init[70] = (((146176 as i32)) as u32);
__init[71] = (((146198 as i32)) as u32);
__init } };
    pub static a660_gmu_registers: [u32; 36] = unsafe { { let mut __init: [u32; 36] = core::mem::zeroed();
__init[0] = (((128008 as i32)) as u32);
__init[1] = (((128013 as i32)) as u32);
__init[2] = (((128015 as i32)) as u32);
__init[3] = (((128015 as i32)) as u32);
__init[4] = (((128267 as i32)) as u32);
__init[5] = (((128267 as i32)) as u32);
__init[6] = (((129120 as i32)) as u32);
__init[7] = (((129120 as i32)) as u32);
__init[8] = (((129136 as i32)) as u32);
__init[9] = (((129143 as i32)) as u32);
__init[10] = (((129220 as i32)) as u32);
__init[11] = (((129220 as i32)) as u32);
__init[12] = (((129264 as i32)) as u32);
__init[13] = (((129265 as i32)) as u32);
__init[14] = (((129352 as i32)) as u32);
__init[15] = (((129354 as i32)) as u32);
__init[16] = (((129382 as i32)) as u32);
__init[17] = (((129387 as i32)) as u32);
__init[18] = (((129392 as i32)) as u32);
__init[19] = (((129392 as i32)) as u32);
__init[20] = (((129394 as i32)) as u32);
__init[21] = (((129401 as i32)) as u32);
__init[22] = (((129485 as i32)) as u32);
__init[23] = (((129492 as i32)) as u32);
__init[24] = (((129538 as i32)) as u32);
__init[25] = (((129539 as i32)) as u32);
__init[26] = (((131072 as i32)) as u32);
__init[27] = (((131073 as i32)) as u32);
__init[28] = (((131076 as i32)) as u32);
__init[29] = (((131076 as i32)) as u32);
__init[30] = (((131080 as i32)) as u32);
__init[31] = (((131090 as i32)) as u32);
__init[32] = (((131096 as i32)) as u32);
__init[33] = (((131096 as i32)) as u32);
__init[34] = (((146224 as i32)) as u32);
__init[35] = (((146224 as i32)) as u32);
__init } };
    pub static a6xx_gmu_gpucc_registers: [u32; 38] = unsafe { { let mut __init: [u32; 38] = core::mem::zeroed();
__init[0] = (((147456 as i32)) as u32);
__init[1] = (((147474 as i32)) as u32);
__init[2] = (((147520 as i32)) as u32);
__init[3] = (((147538 as i32)) as u32);
__init[4] = (((148480 as i32)) as u32);
__init[5] = (((148484 as i32)) as u32);
__init[6] = (((148487 as i32)) as u32);
__init[7] = (((148491 as i32)) as u32);
__init[8] = (((148501 as i32)) as u32);
__init[9] = (((148508 as i32)) as u32);
__init[10] = (((148510 as i32)) as u32);
__init[11] = (((148525 as i32)) as u32);
__init[12] = (((148540 as i32)) as u32);
__init[13] = (((148541 as i32)) as u32);
__init[14] = (((148543 as i32)) as u32);
__init[15] = (((148544 as i32)) as u32);
__init[16] = (((148546 as i32)) as u32);
__init[17] = (((148553 as i32)) as u32);
__init[18] = (((148568 as i32)) as u32);
__init[19] = (((148570 as i32)) as u32);
__init[20] = (((148800 as i32)) as u32);
__init[21] = (((148830 as i32)) as u32);
__init[22] = (((149504 as i32)) as u32);
__init[23] = (((149506 as i32)) as u32);
__init[24] = (((150528 as i32)) as u32);
__init[25] = (((150530 as i32)) as u32);
__init[26] = (((152576 as i32)) as u32);
__init[27] = (((152578 as i32)) as u32);
__init[28] = (((153600 as i32)) as u32);
__init[29] = (((153602 as i32)) as u32);
__init[30] = (((154624 as i32)) as u32);
__init[31] = (((154626 as i32)) as u32);
__init[32] = (((155648 as i32)) as u32);
__init[33] = (((155650 as i32)) as u32);
__init[34] = (((156672 as i32)) as u32);
__init[35] = (((156694 as i32)) as u32);
__init[36] = (((156704 as i32)) as u32);
__init[37] = (((156711 as i32)) as u32);
__init } };
    pub static a662_gmu_gpucc_registers: [u32; 54] = unsafe { { let mut __init: [u32; 54] = core::mem::zeroed();
__init[0] = (((147456 as i32)) as u32);
__init[1] = (((147470 as i32)) as u32);
__init[2] = (((148480 as i32)) as u32);
__init[3] = (((148494 as i32)) as u32);
__init[4] = (((149504 as i32)) as u32);
__init[5] = (((149509 as i32)) as u32);
__init[6] = (((150528 as i32)) as u32);
__init[7] = (((150783 as i32)) as u32);
__init[8] = (((153600 as i32)) as u32);
__init[9] = (((153604 as i32)) as u32);
__init[10] = (((154624 as i32)) as u32);
__init[11] = (((154628 as i32)) as u32);
__init[12] = (((155648 as i32)) as u32);
__init[13] = (((155652 as i32)) as u32);
__init[14] = (((156672 as i32)) as u32);
__init[15] = (((156677 as i32)) as u32);
__init[16] = (((156692 as i32)) as u32);
__init[17] = (((156701 as i32)) as u32);
__init[18] = (((156714 as i32)) as u32);
__init[19] = (((156720 as i32)) as u32);
__init[20] = (((156722 as i32)) as u32);
__init[21] = (((156722 as i32)) as u32);
__init[22] = (((156737 as i32)) as u32);
__init[23] = (((156757 as i32)) as u32);
__init[24] = (((156774 as i32)) as u32);
__init[25] = (((156776 as i32)) as u32);
__init[26] = (((156792 as i32)) as u32);
__init[27] = (((156794 as i32)) as u32);
__init[28] = (((156809 as i32)) as u32);
__init[29] = (((156810 as i32)) as u32);
__init[30] = (((156828 as i32)) as u32);
__init[31] = (((156830 as i32)) as u32);
__init[32] = (((156832 as i32)) as u32);
__init[33] = (((156835 as i32)) as u32);
__init[34] = (((156851 as i32)) as u32);
__init[35] = (((156853 as i32)) as u32);
__init[36] = (((156869 as i32)) as u32);
__init[37] = (((156871 as i32)) as u32);
__init[38] = (((156886 as i32)) as u32);
__init[39] = (((156888 as i32)) as u32);
__init[40] = (((156904 as i32)) as u32);
__init[41] = (((156905 as i32)) as u32);
__init[42] = (((156921 as i32)) as u32);
__init[43] = (((156924 as i32)) as u32);
__init[44] = (((156939 as i32)) as u32);
__init[45] = (((156940 as i32)) as u32);
__init[46] = (((156956 as i32)) as u32);
__init[47] = (((156958 as i32)) as u32);
__init[48] = (((156992 as i32)) as u32);
__init[49] = (((157040 as i32)) as u32);
__init[50] = (((157184 as i32)) as u32);
__init[51] = (((157206 as i32)) as u32);
__init[52] = (((157216 as i32)) as u32);
__init[53] = (((157229 as i32)) as u32);
__init } };
    pub static a663_gmu_gpucc_registers: [u32; 50] = unsafe { { let mut __init: [u32; 50] = core::mem::zeroed();
__init[0] = (((147456 as i32)) as u32);
__init[1] = (((147470 as i32)) as u32);
__init[2] = (((148480 as i32)) as u32);
__init[3] = (((148494 as i32)) as u32);
__init[4] = (((153600 as i32)) as u32);
__init[5] = (((153604 as i32)) as u32);
__init[6] = (((154624 as i32)) as u32);
__init[7] = (((154628 as i32)) as u32);
__init[8] = (((155648 as i32)) as u32);
__init[9] = (((155652 as i32)) as u32);
__init[10] = (((156672 as i32)) as u32);
__init[11] = (((156677 as i32)) as u32);
__init[12] = (((156692 as i32)) as u32);
__init[13] = (((156701 as i32)) as u32);
__init[14] = (((156714 as i32)) as u32);
__init[15] = (((156720 as i32)) as u32);
__init[16] = (((156722 as i32)) as u32);
__init[17] = (((156722 as i32)) as u32);
__init[18] = (((156737 as i32)) as u32);
__init[19] = (((156757 as i32)) as u32);
__init[20] = (((156774 as i32)) as u32);
__init[21] = (((156776 as i32)) as u32);
__init[22] = (((156792 as i32)) as u32);
__init[23] = (((156794 as i32)) as u32);
__init[24] = (((156809 as i32)) as u32);
__init[25] = (((156810 as i32)) as u32);
__init[26] = (((156828 as i32)) as u32);
__init[27] = (((156830 as i32)) as u32);
__init[28] = (((156832 as i32)) as u32);
__init[29] = (((156835 as i32)) as u32);
__init[30] = (((156851 as i32)) as u32);
__init[31] = (((156853 as i32)) as u32);
__init[32] = (((156869 as i32)) as u32);
__init[33] = (((156871 as i32)) as u32);
__init[34] = (((156886 as i32)) as u32);
__init[35] = (((156888 as i32)) as u32);
__init[36] = (((156904 as i32)) as u32);
__init[37] = (((156905 as i32)) as u32);
__init[38] = (((156921 as i32)) as u32);
__init[39] = (((156924 as i32)) as u32);
__init[40] = (((156939 as i32)) as u32);
__init[41] = (((156940 as i32)) as u32);
__init[42] = (((156956 as i32)) as u32);
__init[43] = (((156958 as i32)) as u32);
__init[44] = (((156992 as i32)) as u32);
__init[45] = (((157040 as i32)) as u32);
__init[46] = (((157184 as i32)) as u32);
__init[47] = (((157206 as i32)) as u32);
__init[48] = (((157216 as i32)) as u32);
__init[49] = (((157229 as i32)) as u32);
__init } };
    pub static a630_rscc_snapshot_registers: [u32; 44] = unsafe { { let mut __init: [u32; 44] = core::mem::zeroed();
__init[0] = (((144384 as i32)) as u32);
__init[1] = (((144436 as i32)) as u32);
__init[2] = (((144438 as i32)) as u32);
__init[3] = (((144438 as i32)) as u32);
__init[4] = (((144512 as i32)) as u32);
__init[5] = (((144516 as i32)) as u32);
__init[6] = (((144521 as i32)) as u32);
__init[7] = (((144524 as i32)) as u32);
__init[8] = (((144529 as i32)) as u32);
__init[9] = (((144532 as i32)) as u32);
__init[10] = (((144537 as i32)) as u32);
__init[11] = (((144540 as i32)) as u32);
__init[12] = (((144545 as i32)) as u32);
__init[13] = (((144548 as i32)) as u32);
__init[14] = (((144553 as i32)) as u32);
__init[15] = (((144556 as i32)) as u32);
__init[16] = (((144640 as i32)) as u32);
__init[17] = (((144642 as i32)) as u32);
__init[18] = (((144644 as i32)) as u32);
__init[19] = (((144647 as i32)) as u32);
__init[20] = (((144660 as i32)) as u32);
__init[21] = (((144665 as i32)) as u32);
__init[22] = (((144676 as i32)) as u32);
__init[23] = (((144683 as i32)) as u32);
__init[24] = (((144768 as i32)) as u32);
__init[25] = (((144791 as i32)) as u32);
__init[26] = (((145216 as i32)) as u32);
__init[27] = (((145217 as i32)) as u32);
__init[28] = (((145220 as i32)) as u32);
__init[29] = (((145223 as i32)) as u32);
__init[30] = (((145228 as i32)) as u32);
__init[31] = (((145287 as i32)) as u32);
__init[32] = (((145388 as i32)) as u32);
__init[33] = (((145391 as i32)) as u32);
__init[34] = (((145396 as i32)) as u32);
__init[35] = (((145455 as i32)) as u32);
__init[36] = (((145556 as i32)) as u32);
__init[37] = (((145559 as i32)) as u32);
__init[38] = (((145564 as i32)) as u32);
__init[39] = (((145623 as i32)) as u32);
__init[40] = (((145724 as i32)) as u32);
__init[41] = (((145727 as i32)) as u32);
__init[42] = (((145732 as i32)) as u32);
__init[43] = (((145791 as i32)) as u32);
__init } };
    pub static a6xx_rscc_snapshot_registers: [u32; 46] = unsafe { { let mut __init: [u32; 46] = core::mem::zeroed();
__init[0] = (((144384 as i32)) as u32);
__init[1] = (((144436 as i32)) as u32);
__init[2] = (((144438 as i32)) as u32);
__init[3] = (((144438 as i32)) as u32);
__init[4] = (((144448 as i32)) as u32);
__init[5] = (((144448 as i32)) as u32);
__init[6] = (((144512 as i32)) as u32);
__init[7] = (((144516 as i32)) as u32);
__init[8] = (((144521 as i32)) as u32);
__init[9] = (((144524 as i32)) as u32);
__init[10] = (((144529 as i32)) as u32);
__init[11] = (((144532 as i32)) as u32);
__init[12] = (((144537 as i32)) as u32);
__init[13] = (((144540 as i32)) as u32);
__init[14] = (((144545 as i32)) as u32);
__init[15] = (((144548 as i32)) as u32);
__init[16] = (((144553 as i32)) as u32);
__init[17] = (((144556 as i32)) as u32);
__init[18] = (((144640 as i32)) as u32);
__init[19] = (((144642 as i32)) as u32);
__init[20] = (((144644 as i32)) as u32);
__init[21] = (((144647 as i32)) as u32);
__init[22] = (((144660 as i32)) as u32);
__init[23] = (((144665 as i32)) as u32);
__init[24] = (((144676 as i32)) as u32);
__init[25] = (((144683 as i32)) as u32);
__init[26] = (((144768 as i32)) as u32);
__init[27] = (((144791 as i32)) as u32);
__init[28] = (((145216 as i32)) as u32);
__init[29] = (((145217 as i32)) as u32);
__init[30] = (((145220 as i32)) as u32);
__init[31] = (((145223 as i32)) as u32);
__init[32] = (((145228 as i32)) as u32);
__init[33] = (((145287 as i32)) as u32);
__init[34] = (((145388 as i32)) as u32);
__init[35] = (((145391 as i32)) as u32);
__init[36] = (((145396 as i32)) as u32);
__init[37] = (((145455 as i32)) as u32);
__init[38] = (((145556 as i32)) as u32);
__init[39] = (((145559 as i32)) as u32);
__init[40] = (((145564 as i32)) as u32);
__init[41] = (((145623 as i32)) as u32);
__init[42] = (((145724 as i32)) as u32);
__init[43] = (((145727 as i32)) as u32);
__init[44] = (((145732 as i32)) as u32);
__init[45] = (((145791 as i32)) as u32);
__init } };
    pub static a650_rscc_registers: [u32; 370] = unsafe { { let mut __init: [u32; 370] = core::mem::zeroed();
__init[0] = (((229376 as i32)) as u32);
__init[1] = (((229428 as i32)) as u32);
__init[2] = (((229430 as i32)) as u32);
__init[3] = (((229430 as i32)) as u32);
__init[4] = (((229440 as i32)) as u32);
__init[5] = (((229442 as i32)) as u32);
__init[6] = (((229504 as i32)) as u32);
__init[7] = (((229508 as i32)) as u32);
__init[8] = (((229513 as i32)) as u32);
__init[9] = (((229516 as i32)) as u32);
__init[10] = (((229521 as i32)) as u32);
__init[11] = (((229524 as i32)) as u32);
__init[12] = (((229529 as i32)) as u32);
__init[13] = (((229532 as i32)) as u32);
__init[14] = (((229537 as i32)) as u32);
__init[15] = (((229540 as i32)) as u32);
__init[16] = (((229545 as i32)) as u32);
__init[17] = (((229548 as i32)) as u32);
__init[18] = (((229632 as i32)) as u32);
__init[19] = (((229634 as i32)) as u32);
__init[20] = (((229636 as i32)) as u32);
__init[21] = (((229639 as i32)) as u32);
__init[22] = (((229652 as i32)) as u32);
__init[23] = (((229657 as i32)) as u32);
__init[24] = (((229668 as i32)) as u32);
__init[25] = (((229678 as i32)) as u32);
__init[26] = (((229760 as i32)) as u32);
__init[27] = (((229783 as i32)) as u32);
__init[28] = (((230208 as i32)) as u32);
__init[29] = (((230209 as i32)) as u32);
__init[30] = (((230212 as i32)) as u32);
__init[31] = (((230215 as i32)) as u32);
__init[32] = (((230220 as i32)) as u32);
__init[33] = (((230223 as i32)) as u32);
__init[34] = (((230225 as i32)) as u32);
__init[35] = (((230228 as i32)) as u32);
__init[36] = (((230230 as i32)) as u32);
__init[37] = (((230233 as i32)) as u32);
__init[38] = (((230235 as i32)) as u32);
__init[39] = (((230238 as i32)) as u32);
__init[40] = (((230240 as i32)) as u32);
__init[41] = (((230243 as i32)) as u32);
__init[42] = (((230245 as i32)) as u32);
__init[43] = (((230248 as i32)) as u32);
__init[44] = (((230250 as i32)) as u32);
__init[45] = (((230253 as i32)) as u32);
__init[46] = (((230255 as i32)) as u32);
__init[47] = (((230258 as i32)) as u32);
__init[48] = (((230380 as i32)) as u32);
__init[49] = (((230383 as i32)) as u32);
__init[50] = (((230388 as i32)) as u32);
__init[51] = (((230391 as i32)) as u32);
__init[52] = (((230393 as i32)) as u32);
__init[53] = (((230396 as i32)) as u32);
__init[54] = (((230398 as i32)) as u32);
__init[55] = (((230401 as i32)) as u32);
__init[56] = (((230403 as i32)) as u32);
__init[57] = (((230406 as i32)) as u32);
__init[58] = (((230408 as i32)) as u32);
__init[59] = (((230411 as i32)) as u32);
__init[60] = (((230413 as i32)) as u32);
__init[61] = (((230416 as i32)) as u32);
__init[62] = (((230418 as i32)) as u32);
__init[63] = (((230421 as i32)) as u32);
__init[64] = (((230423 as i32)) as u32);
__init[65] = (((230426 as i32)) as u32);
__init[66] = (((230548 as i32)) as u32);
__init[67] = (((230551 as i32)) as u32);
__init[68] = (((230556 as i32)) as u32);
__init[69] = (((230559 as i32)) as u32);
__init[70] = (((230561 as i32)) as u32);
__init[71] = (((230564 as i32)) as u32);
__init[72] = (((230566 as i32)) as u32);
__init[73] = (((230569 as i32)) as u32);
__init[74] = (((230571 as i32)) as u32);
__init[75] = (((230574 as i32)) as u32);
__init[76] = (((230576 as i32)) as u32);
__init[77] = (((230579 as i32)) as u32);
__init[78] = (((230581 as i32)) as u32);
__init[79] = (((230584 as i32)) as u32);
__init[80] = (((230586 as i32)) as u32);
__init[81] = (((230589 as i32)) as u32);
__init[82] = (((230591 as i32)) as u32);
__init[83] = (((230594 as i32)) as u32);
__init[84] = (((230716 as i32)) as u32);
__init[85] = (((230719 as i32)) as u32);
__init[86] = (((230724 as i32)) as u32);
__init[87] = (((230727 as i32)) as u32);
__init[88] = (((230729 as i32)) as u32);
__init[89] = (((230732 as i32)) as u32);
__init[90] = (((230734 as i32)) as u32);
__init[91] = (((230737 as i32)) as u32);
__init[92] = (((230739 as i32)) as u32);
__init[93] = (((230742 as i32)) as u32);
__init[94] = (((230744 as i32)) as u32);
__init[95] = (((230747 as i32)) as u32);
__init[96] = (((230749 as i32)) as u32);
__init[97] = (((230752 as i32)) as u32);
__init[98] = (((230754 as i32)) as u32);
__init[99] = (((230757 as i32)) as u32);
__init[100] = (((230759 as i32)) as u32);
__init[101] = (((230762 as i32)) as u32);
__init[102] = (((230884 as i32)) as u32);
__init[103] = (((230887 as i32)) as u32);
__init[104] = (((230892 as i32)) as u32);
__init[105] = (((230895 as i32)) as u32);
__init[106] = (((230897 as i32)) as u32);
__init[107] = (((230900 as i32)) as u32);
__init[108] = (((230902 as i32)) as u32);
__init[109] = (((230905 as i32)) as u32);
__init[110] = (((230907 as i32)) as u32);
__init[111] = (((230910 as i32)) as u32);
__init[112] = (((230912 as i32)) as u32);
__init[113] = (((230915 as i32)) as u32);
__init[114] = (((230917 as i32)) as u32);
__init[115] = (((230920 as i32)) as u32);
__init[116] = (((230922 as i32)) as u32);
__init[117] = (((230925 as i32)) as u32);
__init[118] = (((230927 as i32)) as u32);
__init[119] = (((230930 as i32)) as u32);
__init[120] = (((231052 as i32)) as u32);
__init[121] = (((231055 as i32)) as u32);
__init[122] = (((231060 as i32)) as u32);
__init[123] = (((231063 as i32)) as u32);
__init[124] = (((231065 as i32)) as u32);
__init[125] = (((231068 as i32)) as u32);
__init[126] = (((231070 as i32)) as u32);
__init[127] = (((231073 as i32)) as u32);
__init[128] = (((231075 as i32)) as u32);
__init[129] = (((231078 as i32)) as u32);
__init[130] = (((231080 as i32)) as u32);
__init[131] = (((231083 as i32)) as u32);
__init[132] = (((231085 as i32)) as u32);
__init[133] = (((231088 as i32)) as u32);
__init[134] = (((231090 as i32)) as u32);
__init[135] = (((231093 as i32)) as u32);
__init[136] = (((231095 as i32)) as u32);
__init[137] = (((231098 as i32)) as u32);
__init[138] = (((231220 as i32)) as u32);
__init[139] = (((231223 as i32)) as u32);
__init[140] = (((231228 as i32)) as u32);
__init[141] = (((231231 as i32)) as u32);
__init[142] = (((231233 as i32)) as u32);
__init[143] = (((231236 as i32)) as u32);
__init[144] = (((231238 as i32)) as u32);
__init[145] = (((231241 as i32)) as u32);
__init[146] = (((231243 as i32)) as u32);
__init[147] = (((231246 as i32)) as u32);
__init[148] = (((231248 as i32)) as u32);
__init[149] = (((231251 as i32)) as u32);
__init[150] = (((231253 as i32)) as u32);
__init[151] = (((231256 as i32)) as u32);
__init[152] = (((231258 as i32)) as u32);
__init[153] = (((231261 as i32)) as u32);
__init[154] = (((231263 as i32)) as u32);
__init[155] = (((231266 as i32)) as u32);
__init[156] = (((231388 as i32)) as u32);
__init[157] = (((231391 as i32)) as u32);
__init[158] = (((231396 as i32)) as u32);
__init[159] = (((231399 as i32)) as u32);
__init[160] = (((231401 as i32)) as u32);
__init[161] = (((231404 as i32)) as u32);
__init[162] = (((231406 as i32)) as u32);
__init[163] = (((231409 as i32)) as u32);
__init[164] = (((231411 as i32)) as u32);
__init[165] = (((231414 as i32)) as u32);
__init[166] = (((231416 as i32)) as u32);
__init[167] = (((231419 as i32)) as u32);
__init[168] = (((231421 as i32)) as u32);
__init[169] = (((231424 as i32)) as u32);
__init[170] = (((231426 as i32)) as u32);
__init[171] = (((231429 as i32)) as u32);
__init[172] = (((231431 as i32)) as u32);
__init[173] = (((231434 as i32)) as u32);
__init[174] = (((231556 as i32)) as u32);
__init[175] = (((231559 as i32)) as u32);
__init[176] = (((231564 as i32)) as u32);
__init[177] = (((231567 as i32)) as u32);
__init[178] = (((231569 as i32)) as u32);
__init[179] = (((231572 as i32)) as u32);
__init[180] = (((231574 as i32)) as u32);
__init[181] = (((231577 as i32)) as u32);
__init[182] = (((231579 as i32)) as u32);
__init[183] = (((231582 as i32)) as u32);
__init[184] = (((231584 as i32)) as u32);
__init[185] = (((231587 as i32)) as u32);
__init[186] = (((231589 as i32)) as u32);
__init[187] = (((231592 as i32)) as u32);
__init[188] = (((231594 as i32)) as u32);
__init[189] = (((231597 as i32)) as u32);
__init[190] = (((231599 as i32)) as u32);
__init[191] = (((231602 as i32)) as u32);
__init[192] = (((231724 as i32)) as u32);
__init[193] = (((231727 as i32)) as u32);
__init[194] = (((231732 as i32)) as u32);
__init[195] = (((231735 as i32)) as u32);
__init[196] = (((231737 as i32)) as u32);
__init[197] = (((231740 as i32)) as u32);
__init[198] = (((231742 as i32)) as u32);
__init[199] = (((231745 as i32)) as u32);
__init[200] = (((231747 as i32)) as u32);
__init[201] = (((231750 as i32)) as u32);
__init[202] = (((231752 as i32)) as u32);
__init[203] = (((231755 as i32)) as u32);
__init[204] = (((231757 as i32)) as u32);
__init[205] = (((231760 as i32)) as u32);
__init[206] = (((231762 as i32)) as u32);
__init[207] = (((231765 as i32)) as u32);
__init[208] = (((231767 as i32)) as u32);
__init[209] = (((231770 as i32)) as u32);
__init[210] = (((232272 as i32)) as u32);
__init[211] = (((232273 as i32)) as u32);
__init[212] = (((232275 as i32)) as u32);
__init[213] = (((232277 as i32)) as u32);
__init[214] = (((232282 as i32)) as u32);
__init[215] = (((232282 as i32)) as u32);
__init[216] = (((232287 as i32)) as u32);
__init[217] = (((232287 as i32)) as u32);
__init[218] = (((232292 as i32)) as u32);
__init[219] = (((232292 as i32)) as u32);
__init[220] = (((232297 as i32)) as u32);
__init[221] = (((232297 as i32)) as u32);
__init[222] = (((232302 as i32)) as u32);
__init[223] = (((232302 as i32)) as u32);
__init[224] = (((232307 as i32)) as u32);
__init[225] = (((232307 as i32)) as u32);
__init[226] = (((232440 as i32)) as u32);
__init[227] = (((232440 as i32)) as u32);
__init[228] = (((232445 as i32)) as u32);
__init[229] = (((232445 as i32)) as u32);
__init[230] = (((232450 as i32)) as u32);
__init[231] = (((232450 as i32)) as u32);
__init[232] = (((232455 as i32)) as u32);
__init[233] = (((232455 as i32)) as u32);
__init[234] = (((232460 as i32)) as u32);
__init[235] = (((232460 as i32)) as u32);
__init[236] = (((232465 as i32)) as u32);
__init[237] = (((232465 as i32)) as u32);
__init[238] = (((232470 as i32)) as u32);
__init[239] = (((232470 as i32)) as u32);
__init[240] = (((232475 as i32)) as u32);
__init[241] = (((232475 as i32)) as u32);
__init[242] = (((232608 as i32)) as u32);
__init[243] = (((232608 as i32)) as u32);
__init[244] = (((232613 as i32)) as u32);
__init[245] = (((232613 as i32)) as u32);
__init[246] = (((232618 as i32)) as u32);
__init[247] = (((232618 as i32)) as u32);
__init[248] = (((232623 as i32)) as u32);
__init[249] = (((232623 as i32)) as u32);
__init[250] = (((232628 as i32)) as u32);
__init[251] = (((232628 as i32)) as u32);
__init[252] = (((232633 as i32)) as u32);
__init[253] = (((232633 as i32)) as u32);
__init[254] = (((232638 as i32)) as u32);
__init[255] = (((232638 as i32)) as u32);
__init[256] = (((232643 as i32)) as u32);
__init[257] = (((232643 as i32)) as u32);
__init[258] = (((232776 as i32)) as u32);
__init[259] = (((232776 as i32)) as u32);
__init[260] = (((232781 as i32)) as u32);
__init[261] = (((232781 as i32)) as u32);
__init[262] = (((232786 as i32)) as u32);
__init[263] = (((232786 as i32)) as u32);
__init[264] = (((232791 as i32)) as u32);
__init[265] = (((232791 as i32)) as u32);
__init[266] = (((232796 as i32)) as u32);
__init[267] = (((232796 as i32)) as u32);
__init[268] = (((232801 as i32)) as u32);
__init[269] = (((232801 as i32)) as u32);
__init[270] = (((232806 as i32)) as u32);
__init[271] = (((232806 as i32)) as u32);
__init[272] = (((232811 as i32)) as u32);
__init[273] = (((232811 as i32)) as u32);
__init[274] = (((232944 as i32)) as u32);
__init[275] = (((232944 as i32)) as u32);
__init[276] = (((232949 as i32)) as u32);
__init[277] = (((232949 as i32)) as u32);
__init[278] = (((232954 as i32)) as u32);
__init[279] = (((232954 as i32)) as u32);
__init[280] = (((232959 as i32)) as u32);
__init[281] = (((232959 as i32)) as u32);
__init[282] = (((232964 as i32)) as u32);
__init[283] = (((232964 as i32)) as u32);
__init[284] = (((232969 as i32)) as u32);
__init[285] = (((232969 as i32)) as u32);
__init[286] = (((232974 as i32)) as u32);
__init[287] = (((232974 as i32)) as u32);
__init[288] = (((232979 as i32)) as u32);
__init[289] = (((232979 as i32)) as u32);
__init[290] = (((233112 as i32)) as u32);
__init[291] = (((233112 as i32)) as u32);
__init[292] = (((233117 as i32)) as u32);
__init[293] = (((233117 as i32)) as u32);
__init[294] = (((233122 as i32)) as u32);
__init[295] = (((233122 as i32)) as u32);
__init[296] = (((233127 as i32)) as u32);
__init[297] = (((233127 as i32)) as u32);
__init[298] = (((233132 as i32)) as u32);
__init[299] = (((233132 as i32)) as u32);
__init[300] = (((233137 as i32)) as u32);
__init[301] = (((233137 as i32)) as u32);
__init[302] = (((233142 as i32)) as u32);
__init[303] = (((233142 as i32)) as u32);
__init[304] = (((233147 as i32)) as u32);
__init[305] = (((233147 as i32)) as u32);
__init[306] = (((233280 as i32)) as u32);
__init[307] = (((233280 as i32)) as u32);
__init[308] = (((233285 as i32)) as u32);
__init[309] = (((233285 as i32)) as u32);
__init[310] = (((233290 as i32)) as u32);
__init[311] = (((233290 as i32)) as u32);
__init[312] = (((233295 as i32)) as u32);
__init[313] = (((233295 as i32)) as u32);
__init[314] = (((233300 as i32)) as u32);
__init[315] = (((233300 as i32)) as u32);
__init[316] = (((233305 as i32)) as u32);
__init[317] = (((233305 as i32)) as u32);
__init[318] = (((233310 as i32)) as u32);
__init[319] = (((233310 as i32)) as u32);
__init[320] = (((233315 as i32)) as u32);
__init[321] = (((233315 as i32)) as u32);
__init[322] = (((233448 as i32)) as u32);
__init[323] = (((233448 as i32)) as u32);
__init[324] = (((233453 as i32)) as u32);
__init[325] = (((233453 as i32)) as u32);
__init[326] = (((233458 as i32)) as u32);
__init[327] = (((233458 as i32)) as u32);
__init[328] = (((233463 as i32)) as u32);
__init[329] = (((233463 as i32)) as u32);
__init[330] = (((233468 as i32)) as u32);
__init[331] = (((233468 as i32)) as u32);
__init[332] = (((233473 as i32)) as u32);
__init[333] = (((233473 as i32)) as u32);
__init[334] = (((233478 as i32)) as u32);
__init[335] = (((233478 as i32)) as u32);
__init[336] = (((233483 as i32)) as u32);
__init[337] = (((233483 as i32)) as u32);
__init[338] = (((233616 as i32)) as u32);
__init[339] = (((233616 as i32)) as u32);
__init[340] = (((233621 as i32)) as u32);
__init[341] = (((233621 as i32)) as u32);
__init[342] = (((233626 as i32)) as u32);
__init[343] = (((233626 as i32)) as u32);
__init[344] = (((233631 as i32)) as u32);
__init[345] = (((233631 as i32)) as u32);
__init[346] = (((233636 as i32)) as u32);
__init[347] = (((233636 as i32)) as u32);
__init[348] = (((233641 as i32)) as u32);
__init[349] = (((233641 as i32)) as u32);
__init[350] = (((233646 as i32)) as u32);
__init[351] = (((233646 as i32)) as u32);
__init[352] = (((233651 as i32)) as u32);
__init[353] = (((233651 as i32)) as u32);
__init[354] = (((233784 as i32)) as u32);
__init[355] = (((233784 as i32)) as u32);
__init[356] = (((233789 as i32)) as u32);
__init[357] = (((233789 as i32)) as u32);
__init[358] = (((233794 as i32)) as u32);
__init[359] = (((233794 as i32)) as u32);
__init[360] = (((233799 as i32)) as u32);
__init[361] = (((233799 as i32)) as u32);
__init[362] = (((233804 as i32)) as u32);
__init[363] = (((233804 as i32)) as u32);
__init[364] = (((233809 as i32)) as u32);
__init[365] = (((233809 as i32)) as u32);
__init[366] = (((233814 as i32)) as u32);
__init[367] = (((233814 as i32)) as u32);
__init[368] = (((233819 as i32)) as u32);
__init[369] = (((233819 as i32)) as u32);
__init } };
}
use __globals::a6xx_gmu_gx_registers;
use __globals::a6xx_gmu_tcm_registers;
use __globals::a6xx_gmu_registers;
use __globals::a660_gmu_registers;
use __globals::a6xx_gmu_gpucc_registers;
use __globals::a662_gmu_gpucc_registers;
use __globals::a663_gmu_gpucc_registers;
use __globals::a630_rscc_snapshot_registers;
use __globals::a6xx_rscc_snapshot_registers;
use __globals::a650_rscc_registers;

// source line 157
unsafe extern "C" fn a6xx_gmu_snapshot_dtcm(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut mem_hdr: *mut kgsl_snapshot_gmu_mem = ((buf) as *mut kgsl_snapshot_gmu_mem);
    let mut gmu: *mut a6xx_gmu_device = ((r#priv) as *mut a6xx_gmu_device);
    let mut data: *mut u32 = (((buf).wrapping_offset(((28u64)) as isize)) as *mut u32);
    let mut i: u32 = 0 as u32;
    if ((remain) < (((((((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).size) as u64)).wrapping_add((28u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_gmu_snapshot_dtcm\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"GMU DTCM Memory\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).r#type)) as *mut i32, (5 as i32));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).hostaddr)) as *mut u64, (0 as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gmuaddr)) as *mut u64, ((((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).start) as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gpuaddr)) as *mut u64, (0 as u64));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).size) >> (((2 as i32)) as u32))))) { break '__kf_loop_1; }
            gmu_core_regread(device, (((((115712 as i32)) as u32)).wrapping_add(i)), { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old });
        }
    }
    return ((((((*((*(gmu)).vma).wrapping_offset(((2 as i32)) as isize))).size) as u64)).wrapping_add((28u64)));
}

// source line 183
unsafe extern "C" fn a6xx_gmu_snapshot_itcm(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut mem_hdr: *mut kgsl_snapshot_gmu_mem = ((buf) as *mut kgsl_snapshot_gmu_mem);
    let mut dest: *mut core::ffi::c_void = (((buf).wrapping_offset(((28u64)) as isize)) as *mut core::ffi::c_void);
    let mut gmu: *mut a6xx_gmu_device = ((r#priv) as *mut a6xx_gmu_device);
    if (!(!((*(gmu)).itcm_shadow).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"ITCM not captured\n\0".as_ptr()) as *const u8));
 };
        return (0 as u64);
    }
    if ((remain) < (((((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).size) as u64)).wrapping_add((28u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_gmu_snapshot_itcm\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"GMU ITCM Memory\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).r#type)) as *mut i32, (5 as i32));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).hostaddr)) as *mut u64, (0 as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gmuaddr)) as *mut u64, ((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).start) as u64));
    core::ptr::write_unaligned(((&raw mut (*(mem_hdr)).gpuaddr)) as *mut u64, (0 as u64));
    memcpy(dest, (((*(gmu)).itcm_shadow) as *const core::ffi::c_void), ((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).size) as u64));
    return ((((((*((*(gmu)).vma).wrapping_offset(((0 as i32)) as isize))).size) as u64)).wrapping_add((28u64)));
}

// source line 211
unsafe extern "C" fn a6xx_gmu_snapshot_memories(mut device: *mut kgsl_device, mut gmu: *mut a6xx_gmu_device, mut snapshot: *mut kgsl_snapshot) {
    let mut desc: gmu_mem_type_desc = core::mem::zeroed::<gmu_mem_type_desc>();
    let mut md: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((16 as u64)))) { break '__kf_loop_1; }
            md = (((((((&raw mut (*(gmu)).gmu_globals)) as *mut kgsl_memdesc)).wrapping_offset((i) as isize))) as *mut kgsl_memdesc);
            if (!(((*(md)).size) != 0)) {
                continue '__kf_loop_1;
            }
            (desc).memdesc = md;
            if ((md) == (((*(gmu)).hfi).hfi_mem)) {
                (desc).r#type = (((1 as i32)) as u32);
            } else {
                if ((md) == ((*(gmu)).gmu_log)) {
                    (desc).r#type = (((2 as i32)) as u32);
                } else {
                    if ((md) == ((*(gmu)).dump_mem)) {
                        (desc).r#type = (((4 as i32)) as u32);
                    } else {
                        if ((md) == ((*(gmu)).vrb)) {
                            (desc).r#type = (((9 as i32)) as u32);
                        } else {
                            if ((md) == (((*(gmu)).trace).md)) {
                                (desc).r#type = (((10 as i32)) as u32);
                            } else {
                                (desc).r#type = (((5 as i32)) as u32);
                            }
                        }
                    }
                }
            }
            kgsl_snapshot_add_section(device, (((5889 as i32)) as u16), snapshot, Some(adreno_snapshot_gmu_mem), (((((&raw mut (desc))) as *mut gmu_mem_type_desc)) as *mut core::ffi::c_void));
        }
    }
}

// source line 244
unsafe extern "C" fn a6xx_gmu_snapshot_versions(mut device: *mut kgsl_device, mut gmu: *mut a6xx_gmu_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: i32 = 0 as i32;
    let mut gmu_vers: [kgsl_snapshot_gmu_version; 5] = { let mut __init: [kgsl_snapshot_gmu_version; 5] = core::mem::zeroed();
__init[0].r#type = (((15 as i32)) as u32);
__init[0].value = ((*(gmu)).ver).core;
__init[1].r#type = (((16 as i32)) as u32);
__init[1].value = ((*(gmu)).ver).core_dev;
__init[2].r#type = (((17 as i32)) as u32);
__init[2].value = ((*(gmu)).ver).pwr;
__init[3].r#type = (((18 as i32)) as u32);
__init[3].value = ((*(gmu)).ver).pwr_dev;
__init[4].r#type = (((19 as i32)) as u32);
__init[4].value = ((*(gmu)).ver).hfi;
__init };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(adreno_snapshot_gmu_version), (((((((((&raw mut (gmu_vers))) as *mut kgsl_snapshot_gmu_version)).wrapping_offset((i) as isize))) as *mut kgsl_snapshot_gmu_version)) as *mut core::ffi::c_void));
        }
    }
}

// source line 271
unsafe extern "C" fn a6xx_snapshot_rscc_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_regs = ((buf) as *mut kgsl_snapshot_regs);
    let mut regs: *mut kgsl_snapshot_registers = ((r#priv) as *mut kgsl_snapshot_registers);
    let mut data: *mut u32 = (((buf).wrapping_offset(((4u64)) as isize)) as *mut u32);
    let mut count: i32 = (0 as i32);
    let mut j: i32 = 0 as i32;
    let mut k: i32 = 0 as i32;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gmu: *mut a6xx_gmu_device = to_a6xx_gmu(adreno_dev);
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(regs)).count))) { break '__kf_loop_1; }
            let mut start: i32 = (((*((*(regs)).regs).wrapping_offset((((j).wrapping_mul((2 as i32)))) as isize))) as i32);
            let mut end: i32 = (((*((*(regs)).regs).wrapping_offset((((((j).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as i32);
            { let __old = count; let __nv = __old.wrapping_add(((((end).wrapping_sub(start))).wrapping_add((1 as i32)))); count = __nv; __nv };
        }
    }
    if ((remain) < (((((((count).wrapping_mul((8 as i32)))) as u64)).wrapping_add((4u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_rscc_registers\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"RSCC REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u32)) < ((*(regs)).count))) { break '__kf_loop_2; }
            let mut start: u32 = (*((*(regs)).regs).wrapping_offset((((j).wrapping_mul((2 as i32)))) as isize));
            let mut end: u32 = (*((*(regs)).regs).wrapping_offset((((((j).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize));
            {
                k = ((start) as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((((k) as u32)) <= (end))) { break '__kf_loop_3; }
                    let mut val: u32 = __raw_readl(((((((*(gmu)).rscc_virt) as *mut u8).wrapping_offset((((((k).wrapping_sub((229376 as i32)))) << (((2 as i32)) as u32))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
                    (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = ((k) as u32);
                    (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = val;
                }
            }
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut u32, ((count) as u32));
    return ((((((count).wrapping_mul((8 as i32)))) as u64)).wrapping_add((4u64)));
}

// source line 314
unsafe extern "C" fn snapshot_rscc_registers(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    if (adreno_is_a650_family(adreno_dev)) != 0 {
        let mut r: kgsl_snapshot_registers = core::mem::zeroed::<kgsl_snapshot_registers>();
        (r).regs = (((&raw const (a650_rscc_registers))) as *const u32);
        (r).count = (((185 as u64)) as u32);
        kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(a6xx_snapshot_rscc_registers), (((((&raw mut (r))) as *mut kgsl_snapshot_registers)) as *mut core::ffi::c_void));
    } else {
        if (((adreno_is_a615_family(adreno_dev)) != 0) || ((adreno_is_a630(adreno_dev)) != 0)) {
            adreno_snapshot_registers(device, snapshot, (((&raw const (a630_rscc_snapshot_registers))) as *const u32), (((22 as u64)) as u32));
        } else {
            if (((adreno_is_a640(adreno_dev)) != 0) || ((adreno_is_a680(adreno_dev)) != 0)) {
                adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_rscc_snapshot_registers))) as *const u32), (((23 as u64)) as u32));
            }
        }
    }
}

// source line 348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_gmu_device_snapshot(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut gmu: *mut a6xx_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_gmu_device);
    '__lbl_dtcm: {
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        gmu = to_a6xx_gmu(adreno_dev);
        kgsl_snapshot_add_section(device, (((5889 as i32)) as u16), snapshot, Some(a6xx_gmu_snapshot_itcm), ((gmu) as *mut core::ffi::c_void));
        a6xx_gmu_snapshot_versions(device, gmu, snapshot);
        a6xx_gmu_snapshot_memories(device, gmu, snapshot);
        if (((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0)) {
            adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_gmu_tcm_registers))) as *const u32), (((2 as u64)) as u32));
        }
        adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_gmu_registers))) as *const u32), (((36 as u64)) as u32));
        if (((adreno_is_a662(adreno_dev)) != 0) || ((adreno_is_a621(adreno_dev)) != 0)) {
            adreno_snapshot_registers(device, snapshot, (((&raw const (a662_gmu_gpucc_registers))) as *const u32), (((27 as u64)) as u32));
        } else {
            if (adreno_is_a663(adreno_dev)) != 0 {
                adreno_snapshot_registers(device, snapshot, (((&raw const (a663_gmu_gpucc_registers))) as *const u32), (((25 as u64)) as u32));
            } else {
                adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_gmu_gpucc_registers))) as *const u32), (((19 as u64)) as u32));
            }
        }
        if (adreno_is_a660(adreno_dev)) != 0 {
            adreno_snapshot_registers(device, snapshot, (((&raw const (a660_gmu_registers))) as *const u32), (((18 as u64)) as u32));
        }
        snapshot_rscc_registers(adreno_dev, snapshot);
        if (!(a6xx_gmu_gx_is_on(adreno_dev))) {
            break '__lbl_dtcm;
        }
        kgsl_regwrite(device, (((146192 as i32)) as u32), (0 as u32));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_gmu_gx_registers))) as *const u32), (((18 as u64)) as u32));
        if adreno_smmu_is_stalled(adreno_dev) {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Not dumping dtcm because SMMU is stalled\n\0".as_ptr()) as *const u8));
 };
            return;
        }
    } // label: dtcm
    kgsl_snapshot_add_section(device, (((5889 as i32)) as u16), snapshot, Some(a6xx_gmu_snapshot_dtcm), ((gmu) as *mut core::ffi::c_void));
}

