// ===========================================================================
// LAYER 1: Module Core Logic — sde_hw_interrupts
// Source: qcom/opensource/display-drivers/msm/sde/sde_hw_interrupts.c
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
    pub static mut sde_irq_intr_map: [sde_irq_type; 36] = unsafe { { let mut __init: [sde_irq_type; 36] = core::mem::zeroed();
__init[0].intr_type = (((1 as i32)) as u32);
__init[0].instance_idx = (((1 as i32)) as u32);
__init[0].irq_mask = (((1 as u64)) as u32);
__init[0].reg_idx = ((1 as i32)).wrapping_neg();
__init[1].intr_type = (((1 as i32)) as u32);
__init[1].instance_idx = (((2 as i32)) as u32);
__init[1].irq_mask = (((2 as u64)) as u32);
__init[1].reg_idx = ((1 as i32)).wrapping_neg();
__init[2].intr_type = (((15 as i32)) as u32);
__init[2].instance_idx = (((1 as i32)) as u32);
__init[2].irq_mask = (((4 as u64)) as u32);
__init[2].reg_idx = ((1 as i32)).wrapping_neg();
__init[3].intr_type = (((15 as i32)) as u32);
__init[3].instance_idx = (((2 as i32)) as u32);
__init[3].irq_mask = (((8 as u64)) as u32);
__init[3].reg_idx = ((1 as i32)).wrapping_neg();
__init[4].intr_type = (((1 as i32)) as u32);
__init[4].instance_idx = (((3 as i32)) as u32);
__init[4].irq_mask = (((16 as u64)) as u32);
__init[4].reg_idx = ((1 as i32)).wrapping_neg();
__init[5].intr_type = (((15 as i32)) as u32);
__init[5].instance_idx = (((3 as i32)) as u32);
__init[5].irq_mask = (((32 as u64)) as u32);
__init[5].reg_idx = ((1 as i32)).wrapping_neg();
__init[6].intr_type = (((15 as i32)) as u32);
__init[6].instance_idx = (((4 as i32)) as u32);
__init[6].irq_mask = (((64 as u64)) as u32);
__init[6].reg_idx = ((1 as i32)).wrapping_neg();
__init[7].intr_type = (((15 as i32)) as u32);
__init[7].instance_idx = (((5 as i32)) as u32);
__init[7].irq_mask = (((128 as u64)) as u32);
__init[7].reg_idx = ((1 as i32)).wrapping_neg();
__init[8].intr_type = (((2 as i32)) as u32);
__init[8].instance_idx = (((1 as i32)) as u32);
__init[8].irq_mask = (((256 as u64)) as u32);
__init[8].reg_idx = ((1 as i32)).wrapping_neg();
__init[9].intr_type = (((2 as i32)) as u32);
__init[9].instance_idx = (((2 as i32)) as u32);
__init[9].irq_mask = (((512 as u64)) as u32);
__init[9].reg_idx = ((1 as i32)).wrapping_neg();
__init[10].intr_type = (((2 as i32)) as u32);
__init[10].instance_idx = (((3 as i32)) as u32);
__init[10].irq_mask = (((1024 as u64)) as u32);
__init[10].reg_idx = ((1 as i32)).wrapping_neg();
__init[11].intr_type = (((2 as i32)) as u32);
__init[11].instance_idx = (((4 as i32)) as u32);
__init[11].irq_mask = (((2048 as u64)) as u32);
__init[11].reg_idx = ((1 as i32)).wrapping_neg();
__init[12].intr_type = (((8 as i32)) as u32);
__init[12].instance_idx = (((1 as i32)) as u32);
__init[12].irq_mask = (((16777216 as u64)) as u32);
__init[12].reg_idx = ((1 as i32)).wrapping_neg();
__init[13].intr_type = (((9 as i32)) as u32);
__init[13].instance_idx = (((1 as i32)) as u32);
__init[13].irq_mask = (((33554432 as u64)) as u32);
__init[13].reg_idx = ((1 as i32)).wrapping_neg();
__init[14].intr_type = (((8 as i32)) as u32);
__init[14].instance_idx = (((2 as i32)) as u32);
__init[14].irq_mask = (((67108864 as u64)) as u32);
__init[14].reg_idx = ((1 as i32)).wrapping_neg();
__init[15].intr_type = (((9 as i32)) as u32);
__init[15].instance_idx = (((2 as i32)) as u32);
__init[15].irq_mask = (((134217728 as u64)) as u32);
__init[15].reg_idx = ((1 as i32)).wrapping_neg();
__init[16].intr_type = (((8 as i32)) as u32);
__init[16].instance_idx = (((3 as i32)) as u32);
__init[16].irq_mask = (((268435456 as u64)) as u32);
__init[16].reg_idx = ((1 as i32)).wrapping_neg();
__init[17].intr_type = (((9 as i32)) as u32);
__init[17].instance_idx = (((3 as i32)) as u32);
__init[17].irq_mask = (((536870912 as u64)) as u32);
__init[17].reg_idx = ((1 as i32)).wrapping_neg();
__init[18].intr_type = (((8 as i32)) as u32);
__init[18].instance_idx = (((4 as i32)) as u32);
__init[18].irq_mask = (((1073741824 as u64)) as u32);
__init[18].reg_idx = ((1 as i32)).wrapping_neg();
__init[19].intr_type = (((9 as i32)) as u32);
__init[19].instance_idx = (((4 as i32)) as u32);
__init[19].irq_mask = (((2147483648 as u64)) as u32);
__init[19].reg_idx = ((1 as i32)).wrapping_neg();
__init[20].intr_type = (((8 as i32)) as u32);
__init[20].instance_idx = (((5 as i32)) as u32);
__init[20].irq_mask = (((1048576 as u64)) as u32);
__init[20].reg_idx = ((1 as i32)).wrapping_neg();
__init[21].intr_type = (((9 as i32)) as u32);
__init[21].instance_idx = (((5 as i32)) as u32);
__init[21].irq_mask = (((2097152 as u64)) as u32);
__init[21].reg_idx = ((1 as i32)).wrapping_neg();
__init[22].intr_type = (((8 as i32)) as u32);
__init[22].instance_idx = (((6 as i32)) as u32);
__init[22].irq_mask = (((4194304 as u64)) as u32);
__init[22].reg_idx = ((1 as i32)).wrapping_neg();
__init[23].intr_type = (((9 as i32)) as u32);
__init[23].instance_idx = (((6 as i32)) as u32);
__init[23].irq_mask = (((8388608 as u64)) as u32);
__init[23].reg_idx = ((1 as i32)).wrapping_neg();
__init[24].intr_type = (((8 as i32)) as u32);
__init[24].instance_idx = (((7 as i32)) as u32);
__init[24].irq_mask = (((65536 as u64)) as u32);
__init[24].reg_idx = ((1 as i32)).wrapping_neg();
__init[25].intr_type = (((9 as i32)) as u32);
__init[25].instance_idx = (((7 as i32)) as u32);
__init[25].irq_mask = (((131072 as u64)) as u32);
__init[25].reg_idx = ((1 as i32)).wrapping_neg();
__init[26].intr_type = (((8 as i32)) as u32);
__init[26].instance_idx = (((8 as i32)) as u32);
__init[26].irq_mask = (((262144 as u64)) as u32);
__init[26].reg_idx = ((1 as i32)).wrapping_neg();
__init[27].intr_type = (((9 as i32)) as u32);
__init[27].instance_idx = (((8 as i32)) as u32);
__init[27].irq_mask = (((524288 as u64)) as u32);
__init[27].reg_idx = ((1 as i32)).wrapping_neg();
__init[28].intr_type = (((8 as i32)) as u32);
__init[28].instance_idx = (((9 as i32)) as u32);
__init[28].irq_mask = (((4096 as u64)) as u32);
__init[28].reg_idx = ((1 as i32)).wrapping_neg();
__init[29].intr_type = (((9 as i32)) as u32);
__init[29].instance_idx = (((9 as i32)) as u32);
__init[29].irq_mask = (((8192 as u64)) as u32);
__init[29].reg_idx = ((1 as i32)).wrapping_neg();
__init[30].intr_type = (((8 as i32)) as u32);
__init[30].instance_idx = (((10 as i32)) as u32);
__init[30].irq_mask = (((32 as u64)) as u32);
__init[30].reg_idx = ((1 as i32)).wrapping_neg();
__init[31].intr_type = (((9 as i32)) as u32);
__init[31].instance_idx = (((10 as i32)) as u32);
__init[31].irq_mask = (((64 as u64)) as u32);
__init[31].reg_idx = ((1 as i32)).wrapping_neg();
__init[32].intr_type = (((8 as i32)) as u32);
__init[32].instance_idx = (((11 as i32)) as u32);
__init[32].irq_mask = (((4 as u64)) as u32);
__init[32].reg_idx = ((1 as i32)).wrapping_neg();
__init[33].intr_type = (((9 as i32)) as u32);
__init[33].instance_idx = (((11 as i32)) as u32);
__init[33].irq_mask = (((8 as u64)) as u32);
__init[33].reg_idx = ((1 as i32)).wrapping_neg();
__init[34].intr_type = (((8 as i32)) as u32);
__init[34].instance_idx = (((12 as i32)) as u32);
__init[34].irq_mask = (((16384 as u64)) as u32);
__init[34].reg_idx = ((1 as i32)).wrapping_neg();
__init[35].intr_type = (((9 as i32)) as u32);
__init[35].instance_idx = (((12 as i32)) as u32);
__init[35].irq_mask = (((32768 as u64)) as u32);
__init[35].reg_idx = ((1 as i32)).wrapping_neg();
__init } };
    pub static mut sde_irq_intr2_map: [sde_irq_type; 16] = unsafe { { let mut __init: [sde_irq_type; 16] = core::mem::zeroed();
__init[0].intr_type = (((27 as i32)) as u32);
__init[0].instance_idx = (((1 as i32)) as u32);
__init[0].irq_mask = (((512 as u64)) as u32);
__init[0].reg_idx = ((1 as i32)).wrapping_neg();
__init[1].intr_type = (((27 as i32)) as u32);
__init[1].instance_idx = (((2 as i32)) as u32);
__init[1].irq_mask = (((1024 as u64)) as u32);
__init[1].reg_idx = ((1 as i32)).wrapping_neg();
__init[2].intr_type = (((27 as i32)) as u32);
__init[2].instance_idx = (((3 as i32)) as u32);
__init[2].irq_mask = (((2048 as u64)) as u32);
__init[2].reg_idx = ((1 as i32)).wrapping_neg();
__init[3].intr_type = (((27 as i32)) as u32);
__init[3].instance_idx = (((4 as i32)) as u32);
__init[3].irq_mask = (((4096 as u64)) as u32);
__init[3].reg_idx = ((1 as i32)).wrapping_neg();
__init[4].intr_type = (((27 as i32)) as u32);
__init[4].instance_idx = (((5 as i32)) as u32);
__init[4].irq_mask = (((8192 as u64)) as u32);
__init[4].reg_idx = ((1 as i32)).wrapping_neg();
__init[5].intr_type = (((27 as i32)) as u32);
__init[5].instance_idx = (((6 as i32)) as u32);
__init[5].irq_mask = (((8388608 as u64)) as u32);
__init[5].reg_idx = ((1 as i32)).wrapping_neg();
__init[6].intr_type = (((28 as i32)) as u32);
__init[6].instance_idx = (((1 as i32)) as u32);
__init[6].irq_mask = (((1 as u64)) as u32);
__init[6].reg_idx = ((1 as i32)).wrapping_neg();
__init[7].intr_type = (((28 as i32)) as u32);
__init[7].instance_idx = (((2 as i32)) as u32);
__init[7].irq_mask = (((2 as u64)) as u32);
__init[7].reg_idx = ((1 as i32)).wrapping_neg();
__init[8].intr_type = (((28 as i32)) as u32);
__init[8].instance_idx = (((3 as i32)) as u32);
__init[8].irq_mask = (((4 as u64)) as u32);
__init[8].reg_idx = ((1 as i32)).wrapping_neg();
__init[9].intr_type = (((28 as i32)) as u32);
__init[9].instance_idx = (((4 as i32)) as u32);
__init[9].irq_mask = (((8 as u64)) as u32);
__init[9].reg_idx = ((1 as i32)).wrapping_neg();
__init[10].intr_type = (((28 as i32)) as u32);
__init[10].instance_idx = (((5 as i32)) as u32);
__init[10].irq_mask = (((16 as u64)) as u32);
__init[10].reg_idx = ((1 as i32)).wrapping_neg();
__init[11].intr_type = (((28 as i32)) as u32);
__init[11].instance_idx = (((6 as i32)) as u32);
__init[11].irq_mask = (((32 as u64)) as u32);
__init[11].reg_idx = ((1 as i32)).wrapping_neg();
__init[12].intr_type = (((10 as i32)) as u32);
__init[12].instance_idx = (((9 as i32)) as u32);
__init[12].irq_mask = (((536870912 as u64)) as u32);
__init[12].reg_idx = ((1 as i32)).wrapping_neg();
__init[13].intr_type = (((10 as i32)) as u32);
__init[13].instance_idx = (((11 as i32)) as u32);
__init[13].irq_mask = (((268435456 as u64)) as u32);
__init[13].reg_idx = ((1 as i32)).wrapping_neg();
__init[14].intr_type = (((2 as i32)) as u32);
__init[14].instance_idx = (((5 as i32)) as u32);
__init[14].irq_mask = (((1073741824 as u64)) as u32);
__init[14].reg_idx = ((1 as i32)).wrapping_neg();
__init[15].intr_type = (((2 as i32)) as u32);
__init[15].instance_idx = (((6 as i32)) as u32);
__init[15].irq_mask = (((2147483648 as u64)) as u32);
__init[15].reg_idx = ((1 as i32)).wrapping_neg();
__init } };
    pub static mut sde_irq_hist_map: [sde_irq_type; 16] = unsafe { { let mut __init: [sde_irq_type; 16] = core::mem::zeroed();
__init[0].intr_type = (((11 as i32)) as u32);
__init[0].instance_idx = (((1 as i32)) as u32);
__init[0].irq_mask = (((1 as u64)) as u32);
__init[0].reg_idx = ((1 as i32)).wrapping_neg();
__init[1].intr_type = (((12 as i32)) as u32);
__init[1].instance_idx = (((1 as i32)) as u32);
__init[1].irq_mask = (((2 as u64)) as u32);
__init[1].reg_idx = ((1 as i32)).wrapping_neg();
__init[2].intr_type = (((11 as i32)) as u32);
__init[2].instance_idx = (((2 as i32)) as u32);
__init[2].irq_mask = (((16 as u64)) as u32);
__init[2].reg_idx = ((1 as i32)).wrapping_neg();
__init[3].intr_type = (((12 as i32)) as u32);
__init[3].instance_idx = (((2 as i32)) as u32);
__init[3].irq_mask = (((32 as u64)) as u32);
__init[3].reg_idx = ((1 as i32)).wrapping_neg();
__init[4].intr_type = (((11 as i32)) as u32);
__init[4].instance_idx = (((3 as i32)) as u32);
__init[4].irq_mask = (((256 as u64)) as u32);
__init[4].reg_idx = ((1 as i32)).wrapping_neg();
__init[5].intr_type = (((12 as i32)) as u32);
__init[5].instance_idx = (((3 as i32)) as u32);
__init[5].irq_mask = (((512 as u64)) as u32);
__init[5].reg_idx = ((1 as i32)).wrapping_neg();
__init[6].intr_type = (((11 as i32)) as u32);
__init[6].instance_idx = (((4 as i32)) as u32);
__init[6].irq_mask = (((1024 as u64)) as u32);
__init[6].reg_idx = ((1 as i32)).wrapping_neg();
__init[7].intr_type = (((12 as i32)) as u32);
__init[7].instance_idx = (((4 as i32)) as u32);
__init[7].irq_mask = (((2048 as u64)) as u32);
__init[7].reg_idx = ((1 as i32)).wrapping_neg();
__init[8].intr_type = (((13 as i32)) as u32);
__init[8].instance_idx = (((1 as i32)) as u32);
__init[8].irq_mask = (((4096 as u64)) as u32);
__init[8].reg_idx = ((1 as i32)).wrapping_neg();
__init[9].intr_type = (((14 as i32)) as u32);
__init[9].instance_idx = (((1 as i32)) as u32);
__init[9].irq_mask = (((8192 as u64)) as u32);
__init[9].reg_idx = ((1 as i32)).wrapping_neg();
__init[10].intr_type = (((13 as i32)) as u32);
__init[10].instance_idx = (((2 as i32)) as u32);
__init[10].irq_mask = (((65536 as u64)) as u32);
__init[10].reg_idx = ((1 as i32)).wrapping_neg();
__init[11].intr_type = (((14 as i32)) as u32);
__init[11].instance_idx = (((2 as i32)) as u32);
__init[11].irq_mask = (((131072 as u64)) as u32);
__init[11].reg_idx = ((1 as i32)).wrapping_neg();
__init[12].intr_type = (((13 as i32)) as u32);
__init[12].instance_idx = (((3 as i32)) as u32);
__init[12].irq_mask = (((1048576 as u64)) as u32);
__init[12].reg_idx = ((1 as i32)).wrapping_neg();
__init[13].intr_type = (((14 as i32)) as u32);
__init[13].instance_idx = (((3 as i32)) as u32);
__init[13].irq_mask = (((2097152 as u64)) as u32);
__init[13].reg_idx = ((1 as i32)).wrapping_neg();
__init[14].intr_type = (((13 as i32)) as u32);
__init[14].instance_idx = (((4 as i32)) as u32);
__init[14].irq_mask = (((4194304 as u64)) as u32);
__init[14].reg_idx = ((1 as i32)).wrapping_neg();
__init[15].intr_type = (((14 as i32)) as u32);
__init[15].instance_idx = (((4 as i32)) as u32);
__init[15].irq_mask = (((8388608 as u64)) as u32);
__init[15].reg_idx = ((1 as i32)).wrapping_neg();
__init } };
    pub static mut sde_irq_intf_map: [sde_irq_type; 14] = unsafe { { let mut __init: [sde_irq_type; 14] = core::mem::zeroed();
__init[0].intr_type = (((17 as i32)) as u32);
__init[0].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[0].irq_mask = (((1 as u64)) as u32);
__init[0].reg_idx = ((1 as i32)).wrapping_neg();
__init[1].intr_type = (((18 as i32)) as u32);
__init[1].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[1].irq_mask = (((2 as u64)) as u32);
__init[1].reg_idx = ((1 as i32)).wrapping_neg();
__init[2].intr_type = (((19 as i32)) as u32);
__init[2].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[2].irq_mask = (((4 as u64)) as u32);
__init[2].reg_idx = ((1 as i32)).wrapping_neg();
__init[3].intr_type = (((20 as i32)) as u32);
__init[3].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[3].irq_mask = (((8 as u64)) as u32);
__init[3].reg_idx = ((1 as i32)).wrapping_neg();
__init[4].intr_type = (((21 as i32)) as u32);
__init[4].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[4].irq_mask = (((16 as u64)) as u32);
__init[4].reg_idx = ((1 as i32)).wrapping_neg();
__init[5].intr_type = (((22 as i32)) as u32);
__init[5].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[5].irq_mask = (((32 as u64)) as u32);
__init[5].reg_idx = ((1 as i32)).wrapping_neg();
__init[6].intr_type = (((23 as i32)) as u32);
__init[6].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[6].irq_mask = (((64 as u64)) as u32);
__init[6].reg_idx = ((1 as i32)).wrapping_neg();
__init[7].intr_type = (((24 as i32)) as u32);
__init[7].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[7].irq_mask = (((128 as u64)) as u32);
__init[7].reg_idx = ((1 as i32)).wrapping_neg();
__init[8].intr_type = (((25 as i32)) as u32);
__init[8].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[8].irq_mask = (((256 as u64)) as u32);
__init[8].reg_idx = ((1 as i32)).wrapping_neg();
__init[9].intr_type = (((16 as i32)) as u32);
__init[9].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[9].irq_mask = (((8192 as u64)) as u32);
__init[9].reg_idx = ((1 as i32)).wrapping_neg();
__init[10].intr_type = (((39 as i32)) as u32);
__init[10].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[10].irq_mask = (((65536 as u64)) as u32);
__init[10].reg_idx = ((1 as i32)).wrapping_neg();
__init[11].intr_type = (((40 as i32)) as u32);
__init[11].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[11].irq_mask = (((131072 as u64)) as u32);
__init[11].reg_idx = ((1 as i32)).wrapping_neg();
__init[12].intr_type = (((41 as i32)) as u32);
__init[12].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[12].irq_mask = (((512 as u64)) as u32);
__init[12].reg_idx = ((1 as i32)).wrapping_neg();
__init[13].intr_type = (((42 as i32)) as u32);
__init[13].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[13].irq_mask = (((262144 as u64)) as u32);
__init[13].reg_idx = ((1 as i32)).wrapping_neg();
__init } };
    pub static mut sde_irq_ad4_map: [sde_irq_type; 1] = unsafe { { let mut __init: [sde_irq_type; 1] = core::mem::zeroed();
__init[0].intr_type = (((26 as i32)) as u32);
__init[0].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[0].irq_mask = (((1 as u64)) as u32);
__init[0].reg_idx = ((1 as i32)).wrapping_neg();
__init } };
    pub static mut sde_irq_intf_te_map: [sde_irq_type; 6] = unsafe { { let mut __init: [sde_irq_type; 6] = core::mem::zeroed();
__init[0].intr_type = (((31 as i32)) as u32);
__init[0].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[0].irq_mask = (((1 as u64)) as u32);
__init[0].reg_idx = ((1 as i32)).wrapping_neg();
__init[1].intr_type = (((30 as i32)) as u32);
__init[1].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[1].irq_mask = (((2 as u64)) as u32);
__init[1].reg_idx = ((1 as i32)).wrapping_neg();
__init[2].intr_type = (((29 as i32)) as u32);
__init[2].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[2].irq_mask = (((4 as u64)) as u32);
__init[2].reg_idx = ((1 as i32)).wrapping_neg();
__init[3].intr_type = (((32 as i32)) as u32);
__init[3].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[3].irq_mask = (((16 as u64)) as u32);
__init[3].reg_idx = ((1 as i32)).wrapping_neg();
__init[4].intr_type = (((33 as i32)) as u32);
__init[4].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[4].irq_mask = (((8 as u64)) as u32);
__init[4].reg_idx = ((1 as i32)).wrapping_neg();
__init[5].intr_type = (((34 as i32)) as u32);
__init[5].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[5].irq_mask = (((64 as u64)) as u32);
__init[5].reg_idx = ((1 as i32)).wrapping_neg();
__init } };
    pub static mut sde_irq_ltm_map: [sde_irq_type; 2] = unsafe { { let mut __init: [sde_irq_type; 2] = core::mem::zeroed();
__init[0].intr_type = (((35 as i32)) as u32);
__init[0].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[0].irq_mask = (((1 as u64)) as u32);
__init[0].reg_idx = ((1 as i32)).wrapping_neg();
__init[1].intr_type = (((36 as i32)) as u32);
__init[1].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[1].irq_mask = (((32 as u64)) as u32);
__init[1].reg_idx = ((1 as i32)).wrapping_neg();
__init } };
    pub static mut sde_irq_wb_map: [sde_irq_type; 1] = unsafe { { let mut __init: [sde_irq_type; 1] = core::mem::zeroed();
__init[0].intr_type = (((37 as i32)) as u32);
__init[0].instance_idx = ((((1 as i32)).wrapping_neg()) as u32);
__init[0].irq_mask = (((1 as u64)) as u32);
__init[0].reg_idx = ((1 as i32)).wrapping_neg();
__init } };
}
use __globals::sde_irq_intr_map;
use __globals::sde_irq_intr2_map;
use __globals::sde_irq_hist_map;
use __globals::sde_irq_intf_map;
use __globals::sde_irq_ad4_map;
use __globals::sde_irq_intf_te_map;
use __globals::sde_irq_ltm_map;
use __globals::sde_irq_wb_map;

// source line 443
unsafe extern "C" fn sde_hw_intr_irqidx_lookup(mut intr: *mut sde_hw_intr, mut intr_type: u32, mut instance_idx: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(intr)).sde_irq_map_size))) { break '__kf_loop_1; }
            if ((((intr_type) == (((*((*(intr)).sde_irq_map).wrapping_offset((i) as isize))).intr_type))) && (((instance_idx) == (((*((*(intr)).sde_irq_map).wrapping_offset((i) as isize))).instance_idx)))) {
                return i;
            }
        }
    }
    (0 as i32);
    return ((22 as i32)).wrapping_neg();
}

// source line 459
unsafe extern "C" fn sde_hw_intr_dispatch_irq(mut intr: *mut sde_hw_intr, mut cbfunc: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i32)>, mut arg: *mut core::ffi::c_void) {
    let mut reg_idx: i32 = 0 as i32;
    let mut irq_idx: i32 = 0 as i32;
    let mut start_idx: i32 = 0 as i32;
    let mut end_idx: i32 = 0 as i32;
    let mut irq_status: u32 = 0 as u32;
    let mut enable_mask: u32 = 0 as u32;
    let mut irq_flags: u64 = 0 as u64;
    if (!(!(intr).is_null())) {
        return;
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(intr)).irq_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        reg_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = reg_idx; let __nv = (__old).wrapping_add(1); reg_idx = __nv; __old }; }
            if !(((((reg_idx) as u32)) < ((*(intr)).sde_irq_size))) { break '__kf_loop_1; }
            start_idx = ((((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).map_idx_start) as i32);
            end_idx = ((((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).map_idx_end) as i32);
            if ((((((start_idx) as u32)) >= ((*(intr)).sde_irq_map_size))) || (((((end_idx) as u32)) > ((*(intr)).sde_irq_map_size)))) {
                continue '__kf_loop_1;
            }
            if (!(((*((*(intr)).cache_irq_mask).wrapping_offset((reg_idx) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            irq_status = ((sde_reg_read((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).status_off)) as u32);
            enable_mask = ((sde_reg_read((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).en_off)) as u32);
            if (irq_status) != 0 {
                sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).clr_off, irq_status, ((b"intr->sde_irq_tbl[reg_idx].clr_off\0".as_ptr()) as *const u8));
            }
            { let __old = irq_status; let __nv = (__old & (enable_mask)); irq_status = __nv; __nv };
            {
                irq_idx = start_idx;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = irq_idx; let __nv = (__old).wrapping_add(1); irq_idx = __nv; __old }; }
                    if !(((((irq_idx) < (end_idx))) && ((irq_status) != 0))) { break '__kf_loop_2; }
                    if (((((irq_status) & (((*((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))).irq_mask))) != 0) && (((((*((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))).reg_idx) == (reg_idx)))) {
                        if (cbfunc).is_some() {
                            ((cbfunc).unwrap_unchecked())(arg, irq_idx);
                        } else {
                            ((((*(intr)).ops).clear_intr_status_nolock).unwrap_unchecked())(intr, irq_idx);
                        }
                        { let __old = irq_status; let __nv = (__old & ((!(((*((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))).irq_mask)))); irq_status = __nv; __nv };
                    }
                }
            }
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    spin_unlock_irqrestore((((&raw mut (*(intr)).irq_lock)) as *mut spinlock), irq_flags);
}

// source line 551
unsafe extern "C" fn sde_hw_intr_enable_irq_nolock(mut intr: *mut sde_hw_intr, mut irq_idx: i32) -> i32 {
    let mut reg_idx: i32 = 0 as i32;
    let mut reg: *const sde_intr_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_intr_reg);
    let mut irq: *const sde_irq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_irq_type);
    let mut dbgstr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cache_irq_mask: u32 = 0 as u32;
    if (!(!(intr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((irq_idx) < ((0 as i32)))) || (((((irq_idx) as u32)) >= ((*(intr)).sde_irq_map_size)))) {
        { {
}
_printk(((b"\x013invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), irq_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    irq = (((((((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))) as *mut sde_irq_type)) as *const sde_irq_type);
    reg_idx = (*(irq)).reg_idx;
    if ((((reg_idx) < ((0 as i32)))) || (((((reg_idx) as u32)) > ((*(intr)).sde_irq_size)))) {
        { {
}
_printk(((b"\x013invalid irq reg:%d irq:%d\n\0".as_ptr()) as *const u8), reg_idx, irq_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    reg = (((((((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))) as *mut sde_intr_reg)) as *const sde_intr_reg);
    cache_irq_mask = (*((*(intr)).cache_irq_mask).wrapping_offset((reg_idx) as isize));
    if (((cache_irq_mask) & ((*(irq)).irq_mask))) != 0 {
        dbgstr = ((b"SDE IRQ already set:\0".as_ptr()) as *const u8);
    } else {
        dbgstr = ((b"SDE IRQ enabled:\0".as_ptr()) as *const u8);
        { let __old = cache_irq_mask; let __nv = (__old | ((*(irq)).irq_mask)); cache_irq_mask = __nv; __nv };
        sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), (*(reg)).clr_off, (*(irq)).irq_mask, ((b"reg->clr_off\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), (*(reg)).en_off, cache_irq_mask, ((b"reg->en_off\0".as_ptr()) as *const u8));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        (*((*(intr)).cache_irq_mask).wrapping_offset((reg_idx) as isize)) = cache_irq_mask;
    }
    (0 as i32);
    return (0 as i32);
}

// source line 600
unsafe extern "C" fn sde_hw_intr_disable_irq_nolock(mut intr: *mut sde_hw_intr, mut irq_idx: i32) -> i32 {
    let mut reg_idx: i32 = 0 as i32;
    let mut reg: *const sde_intr_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_intr_reg);
    let mut irq: *const sde_irq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_irq_type);
    let mut dbgstr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cache_irq_mask: u32 = 0 as u32;
    if (!(!(intr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((irq_idx) < ((0 as i32)))) || (((((irq_idx) as u32)) >= ((*(intr)).sde_irq_map_size)))) {
        { {
}
_printk(((b"\x013invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), irq_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    irq = (((((((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))) as *mut sde_irq_type)) as *const sde_irq_type);
    reg_idx = (*(irq)).reg_idx;
    if ((((reg_idx) < ((0 as i32)))) || (((((reg_idx) as u32)) > ((*(intr)).sde_irq_size)))) {
        { {
}
_printk(((b"\x013invalid irq reg:%d irq:%d\n\0".as_ptr()) as *const u8), reg_idx, irq_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    reg = (((((((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))) as *mut sde_intr_reg)) as *const sde_intr_reg);
    cache_irq_mask = (*((*(intr)).cache_irq_mask).wrapping_offset((reg_idx) as isize));
    if ((((cache_irq_mask) & ((*(irq)).irq_mask))) == ((0 as u32))) {
        dbgstr = ((b"SDE IRQ is already cleared:\0".as_ptr()) as *const u8);
    } else {
        dbgstr = ((b"SDE IRQ mask disable:\0".as_ptr()) as *const u8);
        { let __old = cache_irq_mask; let __nv = (__old & ((!((*(irq)).irq_mask)))); cache_irq_mask = __nv; __nv };
        sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), (*(reg)).en_off, cache_irq_mask, ((b"reg->en_off\0".as_ptr()) as *const u8));
        sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), (*(reg)).clr_off, (*(irq)).irq_mask, ((b"reg->clr_off\0".as_ptr()) as *const u8));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        (*((*(intr)).cache_irq_mask).wrapping_offset((reg_idx) as isize)) = cache_irq_mask;
    }
    (0 as i32);
    return (0 as i32);
}

// source line 649
unsafe extern "C" fn sde_hw_intr_clear_irqs(mut intr: *mut sde_hw_intr) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!(intr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(intr)).sde_irq_size))) { break '__kf_loop_1; }
            sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((i) as isize))).clr_off, (4294967295 as u32), ((b"intr->sde_irq_tbl[i].clr_off\0".as_ptr()) as *const u8));
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 666
unsafe extern "C" fn sde_hw_intr_disable_irqs(mut intr: *mut sde_hw_intr) -> i32 {
    let mut i: i32 = 0 as i32;
    if (!(!(intr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(intr)).sde_irq_size))) { break '__kf_loop_1; }
            sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((i) as isize))).en_off, (0 as u32), ((b"intr->sde_irq_tbl[i].en_off\0".as_ptr()) as *const u8));
        }
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 683
unsafe extern "C" fn sde_hw_intr_get_interrupt_sources(mut intr: *mut sde_hw_intr, mut sources: *mut u32) -> i32 {
    if (((!(!(intr).is_null()))) || ((!(!(sources).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(sources)) = ((sde_reg_read((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), (((16 as i32)) as u32))) as u32);
    return (0 as i32);
}

// source line 694
unsafe extern "C" fn sde_hw_intr_clear_intr_status_nolock(mut intr: *mut sde_hw_intr, mut irq_idx: i32) {
    let mut reg_idx: i32 = 0 as i32;
    if (!(!(intr).is_null())) {
        return;
    }
    if ((((((irq_idx) as u32)) >= ((*(intr)).sde_irq_map_size))) || (((irq_idx) < ((0 as i32))))) {
        { {
}
_printk(((b"\x013invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), irq_idx) };
        return;
    }
    reg_idx = ((*((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))).reg_idx;
    if ((((reg_idx) < ((0 as i32)))) || (((((reg_idx) as u32)) > ((*(intr)).sde_irq_size)))) {
        { {
}
_printk(((b"\x013invalid irq reg:%d irq:%d\n\0".as_ptr()) as *const u8), reg_idx, irq_idx) };
        return;
    }
    sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).clr_off, ((*((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))).irq_mask, ((b"intr->sde_irq_tbl[reg_idx].clr_off\0".as_ptr()) as *const u8));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 720
unsafe extern "C" fn sde_hw_intr_clear_interrupt_status(mut intr: *mut sde_hw_intr, mut irq_idx: i32) {
    let mut irq_flags: u64 = 0 as u64;
    if (!(!(intr).is_null())) {
        return;
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(intr)).irq_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    sde_hw_intr_clear_intr_status_nolock(intr, irq_idx);
    spin_unlock_irqrestore((((&raw mut (*(intr)).irq_lock)) as *mut spinlock), irq_flags);
}

// source line 733
unsafe extern "C" fn sde_hw_intr_get_intr_status_nolock(mut intr: *mut sde_hw_intr, mut irq_idx: i32, mut clear: bool) -> u32 {
    let mut reg_idx: i32 = 0 as i32;
    let mut intr_status: u32 = 0 as u32;
    if (!(!(intr).is_null())) {
        return (0 as u32);
    }
    if ((((((irq_idx) as u32)) >= ((*(intr)).sde_irq_map_size))) || (((irq_idx) < ((0 as i32))))) {
        { {
}
_printk(((b"\x013invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), irq_idx) };
        return (0 as u32);
    }
    reg_idx = ((*((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))).reg_idx;
    if ((((reg_idx) < ((0 as i32)))) || (((((reg_idx) as u32)) > ((*(intr)).sde_irq_size)))) {
        { {
}
_printk(((b"\x013invalid irq reg:%d irq:%d\n\0".as_ptr()) as *const u8), reg_idx, irq_idx) };
        return (0 as u32);
    }
    intr_status = ((((sde_reg_read((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).status_off)) as u32)) & (((*((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))).irq_mask));
    if (((intr_status) != 0) && ((((clear) as i32)) != 0)) {
        sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).clr_off, intr_status, ((b"intr->sde_irq_tbl[reg_idx].clr_off\0".as_ptr()) as *const u8));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return intr_status;
}

// source line 766
unsafe extern "C" fn sde_hw_intr_get_interrupt_status(mut intr: *mut sde_hw_intr, mut irq_idx: i32, mut clear: bool) -> u32 {
    let mut reg_idx: i32 = 0 as i32;
    let mut irq_flags: u64 = 0 as u64;
    let mut intr_status: u32 = 0 as u32;
    if (!(!(intr).is_null())) {
        return (0 as u32);
    }
    if ((((((irq_idx) as u32)) >= ((*(intr)).sde_irq_map_size))) || (((irq_idx) < ((0 as i32))))) {
        { {
}
_printk(((b"\x013invalid IRQ index: [%d]\n\0".as_ptr()) as *const u8), irq_idx) };
        return (0 as u32);
    }
    reg_idx = ((*((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))).reg_idx;
    if ((((reg_idx) < ((0 as i32)))) || (((((reg_idx) as u32)) > ((*(intr)).sde_irq_size)))) {
        { {
}
_printk(((b"\x013invalid irq reg:%d irq:%d\n\0".as_ptr()) as *const u8), reg_idx, irq_idx) };
        return (0 as u32);
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(intr)).irq_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    intr_status = ((((sde_reg_read((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).status_off)) as u32)) & (((*((*(intr)).sde_irq_map).wrapping_offset((irq_idx) as isize))).irq_mask));
    if (((intr_status) != 0) && ((((clear) as i32)) != 0)) {
        sde_reg_write((((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map), ((*((*(intr)).sde_irq_tbl).wrapping_offset((reg_idx) as isize))).clr_off, intr_status, ((b"intr->sde_irq_tbl[reg_idx].clr_off\0".as_ptr()) as *const u8));
    }
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    spin_unlock_irqrestore((((&raw mut (*(intr)).irq_lock)) as *mut spinlock), irq_flags);
    return intr_status;
}

// source line 804
unsafe extern "C" fn _set_sde_irq_tbl_offset_top(mut sde_irq: *mut sde_intr_reg, mut item: *mut sde_intr_irq_offsets) -> i32 {
    let mut base_offset: u32 = 0 as u32;
    if (((!(!(sde_irq).is_null()))) || ((!(!(item).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    base_offset = (*(item)).base_offset;
    match (((*(item)).instance_idx) as i128) {
        1 => '__kf_sw_1: {
            (*(sde_irq)).clr_off = ((base_offset).wrapping_add((((24 as i32)) as u32)));
            (*(sde_irq)).en_off = ((base_offset).wrapping_add((((16 as i32)) as u32)));
            (*(sde_irq)).status_off = ((base_offset).wrapping_add((((20 as i32)) as u32)));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(sde_irq)).clr_off = ((base_offset).wrapping_add((((44 as i32)) as u32)));
            (*(sde_irq)).en_off = ((base_offset).wrapping_add((((8 as i32)) as u32)));
            (*(sde_irq)).status_off = ((base_offset).wrapping_add((((12 as i32)) as u32)));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(sde_irq)).clr_off = ((base_offset).wrapping_add((((36 as i32)) as u32)));
            (*(sde_irq)).en_off = ((base_offset).wrapping_add((((28 as i32)) as u32)));
            (*(sde_irq)).status_off = ((base_offset).wrapping_add((((32 as i32)) as u32)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013invalid TOP intr for instance %d\n\0".as_ptr()) as *const u8), (*(item)).instance_idx) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 838
unsafe extern "C" fn _set_sde_irq_tbl_offset(mut sde_irq: *mut sde_intr_reg, mut item: *mut sde_intr_irq_offsets) -> i32 {
    let mut base_offset: u32 = 0 as u32;
    let mut rc: u32 = (0 as u32);
    if (((!(!(sde_irq).is_null()))) || ((!(!(item).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    base_offset = (*(item)).base_offset;
    match (((*(item)).r#type) as i128) {
        0 => '__kf_sw_1: {
            rc = ((_set_sde_irq_tbl_offset_top(sde_irq, item)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(sde_irq)).clr_off = ((base_offset).wrapping_add((((456 as i32)) as u32)));
            (*(sde_irq)).en_off = ((base_offset).wrapping_add((((448 as i32)) as u32)));
            (*(sde_irq)).status_off = ((base_offset).wrapping_add((((452 as i32)) as u32)));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(sde_irq)).clr_off = ((base_offset).wrapping_add((((1060 as i32)) as u32)));
            (*(sde_irq)).en_off = ((base_offset).wrapping_add((((1052 as i32)) as u32)));
            (*(sde_irq)).status_off = ((base_offset).wrapping_add((((1056 as i32)) as u32)));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(sde_irq)).clr_off = ((base_offset).wrapping_add((((8 as i32)) as u32)));
            (*(sde_irq)).en_off = base_offset;
            (*(sde_irq)).status_off = ((base_offset).wrapping_add((((4 as i32)) as u32)));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(sde_irq)).clr_off = ((base_offset).wrapping_add((((88 as i32)) as u32)));
            (*(sde_irq)).en_off = ((base_offset).wrapping_add((((80 as i32)) as u32)));
            (*(sde_irq)).status_off = ((base_offset).wrapping_add((((84 as i32)) as u32)));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(sde_irq)).clr_off = ((base_offset).wrapping_add((((404 as i32)) as u32)));
            (*(sde_irq)).en_off = ((base_offset).wrapping_add((((396 as i32)) as u32)));
            (*(sde_irq)).status_off = ((base_offset).wrapping_add((((400 as i32)) as u32)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013unrecognized intr blk type %d\n\0".as_ptr()) as *const u8), (*(item)).r#type) };
            rc = ((((22 as i32)).wrapping_neg()) as u32);
        },
    }
    return ((rc) as i32);
}

// source line 887
unsafe extern "C" fn __setup_intr_ops(mut ops: *mut sde_hw_intr_ops) {
    (*(ops)).irq_idx_lookup = Some(sde_hw_intr_irqidx_lookup);
    (*(ops)).enable_irq_nolock = Some(sde_hw_intr_enable_irq_nolock);
    (*(ops)).disable_irq_nolock = Some(sde_hw_intr_disable_irq_nolock);
    (*(ops)).dispatch_irqs = Some(sde_hw_intr_dispatch_irq);
    (*(ops)).clear_all_irqs = Some(sde_hw_intr_clear_irqs);
    (*(ops)).disable_all_irqs = Some(sde_hw_intr_disable_irqs);
    (*(ops)).get_interrupt_sources = Some(sde_hw_intr_get_interrupt_sources);
    (*(ops)).clear_interrupt_status = Some(sde_hw_intr_clear_interrupt_status);
    (*(ops)).clear_intr_status_nolock = Some(sde_hw_intr_clear_intr_status_nolock);
    (*(ops)).get_interrupt_status = Some(sde_hw_intr_get_interrupt_status);
    (*(ops)).get_intr_status_nolock = Some(sde_hw_intr_get_intr_status_nolock);
}

// source line 902
unsafe extern "C" fn __intr_offset(mut m: *mut sde_mdss_cfg, mut addr: *mut core::ffi::c_void, mut hw: *mut sde_hw_blk_reg_map) -> *mut sde_mdss_base_cfg {
    if (((((((!(!(m).is_null()))) || ((!(!(addr).is_null()))))) || ((!(!(hw).is_null()))))) || ((((*(m)).mdp_count) == ((0 as u32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_base_cfg);
    }
    (*(hw)).base_off = addr;
    (*(hw)).blk_off = ((*((((&raw mut (*(m)).mdss)) as *mut sde_mdss_base_cfg)).wrapping_offset(((0 as i32)) as isize))).base;
    (*(hw)).hw_rev = (*(m)).hw_rev;
    return (((((((&raw mut (*(m)).mdss)) as *mut sde_mdss_base_cfg)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_mdss_base_cfg);
}

// source line 914
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_intr_destroy(mut intr: *mut sde_hw_intr) {
    if !(intr).is_null() {
        kfree((((*(intr)).sde_irq_tbl) as *const core::ffi::c_void));
        kfree((((*(intr)).sde_irq_map) as *const core::ffi::c_void));
        kfree((((*(intr)).cache_irq_mask) as *const core::ffi::c_void));
        kfree(((intr) as *const core::ffi::c_void));
    }
}

// source line 924
#[inline(always)]
unsafe extern "C" fn _get_irq_map_size_top(mut inst: u32) -> u32 {
    let mut ret: u32 = (0 as u32);
    match ((inst) as i128) {
        1 => '__kf_sw_1: {
            ret = (((36 as u64)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = (((16 as u64)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = (((16 as u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013invalid top inst:%d\n\0".as_ptr()) as *const u8), inst) };
        },
    }
    return ret;
}

// source line 945
#[inline(always)]
unsafe extern "C" fn _get_irq_map_size(mut item: *mut sde_intr_irq_offsets) -> u32 {
    let mut ret: u32 = (0 as u32);
    match (((*(item)).r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = _get_irq_map_size_top((*(item)).instance_idx);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = (((14 as u64)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = (((1 as u64)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = (((6 as u64)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = (((2 as u64)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret = (((1 as u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013invalid type: %d\n\0".as_ptr()) as *const u8), (*(item)).r#type) };
        },
    }
    return ret;
}

// source line 975
#[inline(always)]
unsafe extern "C" fn _get_irq_map_addr_top(mut inst: u32) -> *mut sde_irq_type {
    let mut ret: *mut sde_irq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_irq_type);
    match ((inst) as i128) {
        1 => '__kf_sw_1: {
            ret = (((&raw mut (sde_irq_intr_map))) as *mut sde_irq_type);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = (((&raw mut (sde_irq_intr2_map))) as *mut sde_irq_type);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = (((&raw mut (sde_irq_hist_map))) as *mut sde_irq_type);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013invalid top inst:%d\n\0".as_ptr()) as *const u8), inst) };
        },
    }
    return ret;
}

// source line 997
#[inline(always)]
unsafe extern "C" fn _get_irq_map_addr(mut item: *mut sde_intr_irq_offsets) -> *mut sde_irq_type {
    let mut ret: *mut sde_irq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_irq_type);
    match (((*(item)).r#type) as i128) {
        0 => '__kf_sw_1: {
            ret = _get_irq_map_addr_top((*(item)).instance_idx);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ret = (((&raw mut (sde_irq_intf_map))) as *mut sde_irq_type);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = (((&raw mut (sde_irq_ad4_map))) as *mut sde_irq_type);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = (((&raw mut (sde_irq_intf_te_map))) as *mut sde_irq_type);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = (((&raw mut (sde_irq_ltm_map))) as *mut sde_irq_type);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret = (((&raw mut (sde_irq_wb_map))) as *mut sde_irq_type);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013invalid type: %d\n\0".as_ptr()) as *const u8), (*(item)).r#type) };
        },
    }
    return ret;
}

// source line 1028
unsafe extern "C" fn _sde_copy_regs(mut sde_irq_map: *mut sde_irq_type, mut size: u32, mut item: *mut sde_intr_irq_offsets, mut low_idx: u32, mut high_idx: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut src: *mut sde_irq_type = _get_irq_map_addr(item);
    let mut src_size: u32 = _get_irq_map_size(item);
    if (!(!(src).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((low_idx) >= (size))) || (((high_idx) > (size))))) || (((((high_idx).wrapping_sub(low_idx))) > (src_size)))) {
        { {
}
_printk(((b"\x013invalid size l:%d h:%d dst:%d src:%d\n\0".as_ptr()) as *const u8), low_idx, high_idx, size, src_size) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = ((low_idx) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (high_idx))) { break '__kf_loop_1; }
            (*(sde_irq_map).wrapping_offset((i) as isize)) = (*(src).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize));
        }
    }
    return (0 as i32);
}

// source line 1051
unsafe extern "C" fn _sde_hw_intr_init_irq_tables(mut intr: *mut sde_hw_intr, mut m: *mut sde_mdss_cfg) -> i32 {
    let mut item: *mut sde_intr_irq_offsets = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_intr_irq_offsets);
    let mut i: i32 = 0 as i32;
    let mut sde_irq_tbl_idx: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut low_idx: u32 = 0 as u32;
    let mut high_idx: u32 = 0 as u32;
    let mut sde_irq_map_idx: u32 = 0 as u32;
    '__lbl_exit: {
        sde_irq_tbl_idx = (0 as i32);
        ret = (0 as i32);
        sde_irq_map_idx = (0 as u32);
        {
            item = { {
}
((((((((*((((&raw mut (*(m)).irq_offset_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_intr_irq_offsets) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_intr_irq_offsets = { {
}
(((((((((*(item)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_intr_irq_offsets) }; item = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(item)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(m)).irq_offset_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                low_idx = sde_irq_map_idx;
                high_idx = ((low_idx).wrapping_add(_get_irq_map_size(item)));
                if ((((((sde_irq_tbl_idx) as u32)) >= ((*(intr)).sde_irq_size))) || (((sde_irq_tbl_idx) < ((0 as i32))))) {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                if (_sde_copy_regs((*(intr)).sde_irq_map, (*(intr)).sde_irq_map_size, item, low_idx, high_idx)) != 0 {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                {
                    i = ((low_idx) as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (high_idx))) { break '__kf_loop_2; }
                        ((*((*(intr)).sde_irq_map).wrapping_offset((i) as isize))).reg_idx = sde_irq_tbl_idx;
                        if (((*(item)).r#type) != ((0 as u32))) {
                            ((*((*(intr)).sde_irq_map).wrapping_offset((i) as isize))).instance_idx = (*(item)).instance_idx;
                        }
                        (0 as i32);
                    }
                }
                ((*((*(intr)).sde_irq_tbl).wrapping_offset((sde_irq_tbl_idx) as isize))).map_idx_start = low_idx;
                ((*((*(intr)).sde_irq_tbl).wrapping_offset((sde_irq_tbl_idx) as isize))).map_idx_end = high_idx;
                ret = _set_sde_irq_tbl_offset((((((*(intr)).sde_irq_tbl).wrapping_offset((sde_irq_tbl_idx) as isize))) as *mut sde_intr_reg), item);
                if (ret) != 0 {
                    break '__lbl_exit;
                }
                { let __old = sde_irq_tbl_idx; let __nv = (__old).wrapping_add(1); sde_irq_tbl_idx = __nv; __old };
                sde_irq_map_idx = high_idx;
            }
        }
    } // label: exit
    sde_hw_catalog_irq_offset_list_delete((((&raw mut (*(m)).irq_offset_list)) as *mut list_head));
    return ret;
    0 as i32
}

// source line 1108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_intr_init(mut addr: *mut core::ffi::c_void, mut m: *mut sde_mdss_cfg) -> *mut sde_hw_intr {
    let mut intr: *mut sde_hw_intr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intr);
    let mut cfg: *mut sde_mdss_base_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_base_cfg);
    let mut item: *mut sde_intr_irq_offsets = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_intr_irq_offsets);
    let mut irq_regs_count: u32 = 0 as u32;
    let mut irq_map_count: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        intr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intr);
        irq_regs_count = (0 as u32);
        irq_map_count = (0 as u32);
        ret = (0 as i32);
        if (((!(!(addr).is_null()))) || ((!(!(m).is_null())))) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        intr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((176u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((176u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_hw_intr);
        if (!(!(intr).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        cfg = __intr_offset(m, addr, (((&raw mut (*(intr)).hw)) as *mut sde_hw_blk_reg_map));
        if (!(!(cfg).is_null())) {
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        __setup_intr_ops((((&raw mut (*(intr)).ops)) as *mut sde_hw_intr_ops));
        {
            item = { {
}
((((((((*((((&raw mut (*(m)).irq_offset_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_intr_irq_offsets) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_intr_irq_offsets = { {
}
(((((((((*(item)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_intr_irq_offsets) }; item = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(item)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(m)).irq_offset_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                size = _get_irq_map_size(item);
                if (((!((size) != 0))) || (((irq_map_count) >= ((((!((0 as u32)))).wrapping_sub(size)))))) {
                    { {
}
_printk(((b"\x013wrong map cnt idx:%d blk:%d/%d sz:%d cnt:%d\n\0".as_ptr()) as *const u8), irq_regs_count, (*(item)).r#type, (*(item)).instance_idx, size, irq_map_count) };
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                { let __old = irq_regs_count; let __nv = (__old).wrapping_add(1); irq_regs_count = __nv; __old };
                { let __old = irq_map_count; let __nv = __old.wrapping_add(size); irq_map_count = __nv; __nv };
            }
        }
        if ((((irq_regs_count) == ((0 as u32)))) || (((irq_map_count) == ((0 as u32))))) {
            { {
}
_printk(((b"\x013invalid irq map: %d %d\n\0".as_ptr()) as *const u8), irq_regs_count, irq_map_count) };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(intr)).sde_irq_size = irq_regs_count;
        (*(intr)).sde_irq_tbl = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((irq_regs_count) as u64), (20u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((irq_regs_count) as u64), (20u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sde_intr_reg);
        if (((*(intr)).sde_irq_tbl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_intr_reg))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(intr)).sde_irq_map_size = irq_map_count;
        (*(intr)).sde_irq_map = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof(((irq_map_count) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof(((irq_map_count) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut sde_irq_type);
        if (((*(intr)).sde_irq_map) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_irq_type))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        ret = _sde_hw_intr_init_irq_tables(intr, m);
        if (ret) != 0 {
            break '__lbl_exit;
        }
        (*(intr)).cache_irq_mask = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kmalloc_array_noprof((((*(intr)).sde_irq_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kmalloc_array_noprof((((*(intr)).sde_irq_size) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut u32);
        if (((*(intr)).cache_irq_mask) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        {
            spinlock_check((((&raw mut (*(intr)).irq_lock)) as *mut spinlock));
            (*((((&raw mut (*(intr)).irq_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
    } // label: exit
    if (ret) != 0 {
        sde_hw_intr_destroy(intr);
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut sde_hw_intr);
    }
    return intr;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intr)
}

