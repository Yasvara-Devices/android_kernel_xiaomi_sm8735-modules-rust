// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a6xx_snapshot
// Source: qcom/opensource/graphics-kernel/adreno_a6xx_snapshot.c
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
    pub static a6xx_gras_cluster: [u32; 18] = unsafe { { let mut __init: [u32; 18] = core::mem::zeroed();
__init[0] = (((32768 as i32)) as u32);
__init[1] = (((32774 as i32)) as u32);
__init[2] = (((32784 as i32)) as u32);
__init[3] = (((32914 as i32)) as u32);
__init[4] = (((32916 as i32)) as u32);
__init[5] = (((32925 as i32)) as u32);
__init[6] = (((32928 as i32)) as u32);
__init[7] = (((32934 as i32)) as u32);
__init[8] = (((32943 as i32)) as u32);
__init[9] = (((33009 as i32)) as u32);
__init[10] = (((33024 as i32)) as u32);
__init[11] = (((33031 as i32)) as u32);
__init[12] = (((33033 as i32)) as u32);
__init[13] = (((33033 as i32)) as u32);
__init[14] = (((33040 as i32)) as u32);
__init[15] = (((33040 as i32)) as u32);
__init[16] = (((33792 as i32)) as u32);
__init[17] = (((33803 as i32)) as u32);
__init } };
    pub static a6xx_ps_cluster_rac: [u32; 32] = unsafe { { let mut __init: [u32; 32] = core::mem::zeroed();
__init[0] = (((34816 as i32)) as u32);
__init[1] = (((34822 as i32)) as u32);
__init[2] = (((34825 as i32)) as u32);
__init[3] = (((34833 as i32)) as u32);
__init[4] = (((34840 as i32)) as u32);
__init[5] = (((34846 as i32)) as u32);
__init[6] = (((34848 as i32)) as u32);
__init[7] = (((34917 as i32)) as u32);
__init[8] = (((34928 as i32)) as u32);
__init[9] = (((34937 as i32)) as u32);
__init[10] = (((34944 as i32)) as u32);
__init[11] = (((34953 as i32)) as u32);
__init[12] = (((34960 as i32)) as u32);
__init[13] = (((34961 as i32)) as u32);
__init[14] = (((34968 as i32)) as u32);
__init[15] = (((34968 as i32)) as u32);
__init[16] = (((35008 as i32)) as u32);
__init[17] = (((35009 as i32)) as u32);
__init[18] = (((35024 as i32)) as u32);
__init[19] = (((35043 as i32)) as u32);
__init[20] = (((35072 as i32)) as u32);
__init[21] = (((35084 as i32)) as u32);
__init[22] = (((35087 as i32)) as u32);
__init[23] = (((35098 as i32)) as u32);
__init[24] = (((35840 as i32)) as u32);
__init[25] = (((35841 as i32)) as u32);
__init[26] = (((35848 as i32)) as u32);
__init[27] = (((35856 as i32)) as u32);
__init[28] = (((35863 as i32)) as u32);
__init[29] = (((35871 as i32)) as u32);
__init[30] = (((35878 as i32)) as u32);
__init[31] = (((35891 as i32)) as u32);
__init } };
    pub static a6xx_ps_cluster_rbp: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((35056 as i32)) as u32);
__init[1] = (((35059 as i32)) as u32);
__init[2] = (((35085 as i32)) as u32);
__init[3] = (((35086 as i32)) as u32);
__init[4] = (((35111 as i32)) as u32);
__init[5] = (((35112 as i32)) as u32);
__init[6] = (((35824 as i32)) as u32);
__init[7] = (((35825 as i32)) as u32);
__init[8] = (((35842 as i32)) as u32);
__init[9] = (((35847 as i32)) as u32);
__init[10] = (((35857 as i32)) as u32);
__init[11] = (((35862 as i32)) as u32);
__init[12] = (((35872 as i32)) as u32);
__init[13] = (((35877 as i32)) as u32);
__init } };
    pub static a6xx_vpc_ps_cluster: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((37376 as i32)) as u32);
__init[1] = (((37398 as i32)) as u32);
__init[2] = (((37400 as i32)) as u32);
__init[3] = (((37430 as i32)) as u32);
__init[4] = (((37632 as i32)) as u32);
__init[5] = (((37638 as i32)) as u32);
__init } };
    pub static a6xx_fe_cluster: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((37632 as i32)) as u32);
__init[1] = (((37638 as i32)) as u32);
__init[2] = (((38912 as i32)) as u32);
__init[3] = (((38918 as i32)) as u32);
__init[4] = (((39680 as i32)) as u32);
__init[5] = (((39687 as i32)) as u32);
__init[6] = (((40960 as i32)) as u32);
__init[7] = (((40969 as i32)) as u32);
__init[8] = (((40974 as i32)) as u32);
__init[9] = (((41199 as i32)) as u32);
__init[10] = (((41208 as i32)) as u32);
__init[11] = (((41208 as i32)) as u32);
__init } };
    pub static a660_fe_cluster: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((38919 as i32)) as u32);
__init[1] = (((38919 as i32)) as u32);
__init } };
    pub static a6xx_pc_vs_cluster: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((37120 as i32)) as u32);
__init[1] = (((37128 as i32)) as u32);
__init[2] = (((37632 as i32)) as u32);
__init[3] = (((37638 as i32)) as u32);
__init[4] = (((39296 as i32)) as u32);
__init[5] = (((39297 as i32)) as u32);
__init[6] = (((39680 as i32)) as u32);
__init[7] = (((39687 as i32)) as u32);
__init } };
    pub static a650_isense_registers: [u32; 62] = unsafe { { let mut __init: [u32; 62] = core::mem::zeroed();
__init[0] = (((142336 as i32)) as u32);
__init[1] = (((142361 as i32)) as u32);
__init[2] = (((142374 as i32)) as u32);
__init[3] = (((142381 as i32)) as u32);
__init[4] = (((142383 as i32)) as u32);
__init[5] = (((142390 as i32)) as u32);
__init[6] = (((142400 as i32)) as u32);
__init[7] = (((142404 as i32)) as u32);
__init[8] = (((142416 as i32)) as u32);
__init[9] = (((142423 as i32)) as u32);
__init[10] = (((142432 as i32)) as u32);
__init[11] = (((142439 as i32)) as u32);
__init[12] = (((142464 as i32)) as u32);
__init[13] = (((142471 as i32)) as u32);
__init[14] = (((142629 as i32)) as u32);
__init[15] = (((142634 as i32)) as u32);
__init[16] = (((142636 as i32)) as u32);
__init[17] = (((142642 as i32)) as u32);
__init[18] = (((142654 as i32)) as u32);
__init[19] = (((142655 as i32)) as u32);
__init[20] = (((142670 as i32)) as u32);
__init[21] = (((142677 as i32)) as u32);
__init[22] = (((142680 as i32)) as u32);
__init[23] = (((142688 as i32)) as u32);
__init[24] = (((142692 as i32)) as u32);
__init[25] = (((142692 as i32)) as u32);
__init[26] = (((142694 as i32)) as u32);
__init[27] = (((142694 as i32)) as u32);
__init[28] = (((142696 as i32)) as u32);
__init[29] = (((142699 as i32)) as u32);
__init[30] = (((142702 as i32)) as u32);
__init[31] = (((142710 as i32)) as u32);
__init[32] = (((142712 as i32)) as u32);
__init[33] = (((142712 as i32)) as u32);
__init[34] = (((142720 as i32)) as u32);
__init[35] = (((142727 as i32)) as u32);
__init[36] = (((142736 as i32)) as u32);
__init[37] = (((142743 as i32)) as u32);
__init[38] = (((142752 as i32)) as u32);
__init[39] = (((142752 as i32)) as u32);
__init[40] = (((142768 as i32)) as u32);
__init[41] = (((142775 as i32)) as u32);
__init[42] = (((142784 as i32)) as u32);
__init[43] = (((142786 as i32)) as u32);
__init[44] = (((142788 as i32)) as u32);
__init[45] = (((142819 as i32)) as u32);
__init[46] = (((143386 as i32)) as u32);
__init[47] = (((143386 as i32)) as u32);
__init[48] = (((143389 as i32)) as u32);
__init[49] = (((143402 as i32)) as u32);
__init[50] = (((143648 as i32)) as u32);
__init[51] = (((143649 as i32)) as u32);
__init[52] = (((143667 as i32)) as u32);
__init[53] = (((143667 as i32)) as u32);
__init[54] = (((143702 as i32)) as u32);
__init[55] = (((143703 as i32)) as u32);
__init[56] = (((143717 as i32)) as u32);
__init[57] = (((143717 as i32)) as u32);
__init[58] = (((143725 as i32)) as u32);
__init[59] = (((143725 as i32)) as u32);
__init[60] = (((143744 as i32)) as u32);
__init[61] = (((143761 as i32)) as u32);
__init } };
    pub static _a6xx_rb_rac_aperture: sel_reg = unsafe { { let mut __init: sel_reg = core::mem::zeroed();
__init.host_reg = (((36411 as i32)) as u32);
__init.cd_reg = (((36413 as i32)) as u32);
__init.val = (0 as u32);
__init } };
    pub static _a6xx_rb_rbp_aperture: sel_reg = unsafe { { let mut __init: sel_reg = core::mem::zeroed();
__init.host_reg = (((36411 as i32)) as u32);
__init.cd_reg = (((36413 as i32)) as u32);
__init.val = (((9 as i32)) as u32);
__init } };
    pub static mut a6xx_clusters: [a6xx_cluster_registers; 7] = unsafe { { let mut __init: [a6xx_cluster_registers; 7] = core::mem::zeroed();
__init[0].id = (((3 as i32)) as u32);
__init[0].regs = (((&raw const (a6xx_gras_cluster))) as *const u32);
__init[0].num_sets = (((9 as u64)) as u32);
__init[0].sel = (core::ptr::null_mut::<core::ffi::c_void>() as *const sel_reg);
__init[1].id = (((5 as i32)) as u32);
__init[1].regs = (((&raw const (a6xx_ps_cluster_rac))) as *const u32);
__init[1].num_sets = (((16 as u64)) as u32);
__init[1].sel = (((&raw const (_a6xx_rb_rac_aperture))) as *const sel_reg);
__init[2].id = (((5 as i32)) as u32);
__init[2].regs = (((&raw const (a6xx_ps_cluster_rbp))) as *const u32);
__init[2].num_sets = (((7 as u64)) as u32);
__init[2].sel = (((&raw const (_a6xx_rb_rbp_aperture))) as *const sel_reg);
__init[3].id = (((5 as i32)) as u32);
__init[3].regs = (((&raw const (a6xx_vpc_ps_cluster))) as *const u32);
__init[3].num_sets = (((3 as u64)) as u32);
__init[3].sel = (core::ptr::null_mut::<core::ffi::c_void>() as *const sel_reg);
__init[4].id = (0 as u32);
__init[4].regs = (((&raw const (a6xx_fe_cluster))) as *const u32);
__init[4].num_sets = (((6 as u64)) as u32);
__init[4].sel = (core::ptr::null_mut::<core::ffi::c_void>() as *const sel_reg);
__init[5].id = (((2 as i32)) as u32);
__init[5].regs = (((&raw const (a6xx_pc_vs_cluster))) as *const u32);
__init[5].num_sets = (((4 as u64)) as u32);
__init[5].sel = (core::ptr::null_mut::<core::ffi::c_void>() as *const sel_reg);
__init[6].id = (0 as u32);
__init[6].regs = (((&raw const (a660_fe_cluster))) as *const u32);
__init[6].num_sets = (((1 as u64)) as u32);
__init[6].sel = (core::ptr::null_mut::<core::ffi::c_void>() as *const sel_reg);
__init } };
    pub static a6xx_sp_vs_hlsq_cluster: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((47104 as i32)) as u32);
__init[1] = (((47107 as i32)) as u32);
__init[2] = (((47136 as i32)) as u32);
__init[3] = (((47138 as i32)) as u32);
__init } };
    pub static a6xx_sp_vs_sp_cluster: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((43008 as i32)) as u32);
__init[1] = (((43044 as i32)) as u32);
__init[2] = (((43056 as i32)) as u32);
__init[3] = (((43068 as i32)) as u32);
__init[4] = (((43072 as i32)) as u32);
__init[5] = (((43108 as i32)) as u32);
__init[6] = (((43120 as i32)) as u32);
__init[7] = (((43157 as i32)) as u32);
__init[8] = (((43168 as i32)) as u32);
__init[9] = (((43183 as i32)) as u32);
__init[10] = (((43200 as i32)) as u32);
__init[11] = (((43203 as i32)) as u32);
__init } };
    pub static a6xx_hlsq_duplicate_cluster: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((47888 as i32)) as u32);
__init[1] = (((47889 as i32)) as u32);
__init[2] = (((47904 as i32)) as u32);
__init[3] = (((47913 as i32)) as u32);
__init } };
    pub static a6xx_sp_duplicate_cluster: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((43776 as i32)) as u32);
__init[1] = (((43776 as i32)) as u32);
__init[2] = (((43780 as i32)) as u32);
__init[3] = (((43781 as i32)) as u32);
__init[4] = (((43792 as i32)) as u32);
__init[5] = (((43803 as i32)) as u32);
__init[6] = (((43808 as i32)) as u32);
__init[7] = (((43808 as i32)) as u32);
__init } };
    pub static a6xx_tp_duplicate_cluster: [u32; 6] = unsafe { { let mut __init: [u32; 6] = core::mem::zeroed();
__init[0] = (((45824 as i32)) as u32);
__init[1] = (((45831 as i32)) as u32);
__init[2] = (((45833 as i32)) as u32);
__init[3] = (((45833 as i32)) as u32);
__init[4] = (((45952 as i32)) as u32);
__init[5] = (((45954 as i32)) as u32);
__init } };
    pub static a6xx_sp_ps_hlsq_cluster: [u32; 10] = unsafe { { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (((47488 as i32)) as u32);
__init[1] = (((47488 as i32)) as u32);
__init[2] = (((47490 as i32)) as u32);
__init[3] = (((47495 as i32)) as u32);
__init[4] = (((47504 as i32)) as u32);
__init[5] = (((47515 as i32)) as u32);
__init[6] = (((47520 as i32)) as u32);
__init[7] = (((47522 as i32)) as u32);
__init[8] = (((47552 as i32)) as u32);
__init[9] = (((47561 as i32)) as u32);
__init } };
    pub static a6xx_sp_ps_sp_cluster: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((43392 as i32)) as u32);
__init[1] = (((43432 as i32)) as u32);
__init[2] = (((43440 as i32)) as u32);
__init[3] = (((43452 as i32)) as u32);
__init[4] = (((43472 as i32)) as u32);
__init[5] = (((43475 as i32)) as u32);
__init[6] = (((43488 as i32)) as u32);
__init[7] = (((43507 as i32)) as u32);
__init[8] = (((43520 as i32)) as u32);
__init[9] = (((43520 as i32)) as u32);
__init[10] = (((43568 as i32)) as u32);
__init[11] = (((43569 as i32)) as u32);
__init[12] = (((43762 as i32)) as u32);
__init[13] = (((43762 as i32)) as u32);
__init } };
    pub static a6xx_sp_ps_sp_2d_cluster: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((44224 as i32)) as u32);
__init[1] = (((44224 as i32)) as u32);
__init } };
    pub static a6xx_sp_ps_tp_cluster: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((45440 as i32)) as u32);
__init[1] = (((45443 as i32)) as u32);
__init[2] = (((45456 as i32)) as u32);
__init[3] = (((45457 as i32)) as u32);
__init } };
    pub static a6xx_sp_ps_tp_2d_cluster: [u32; 2] = unsafe { { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((46272 as i32)) as u32);
__init[1] = (((46289 as i32)) as u32);
__init } };
    pub static mut a6xx_dbgahb_ctx_clusters: [a6xx_cluster_dbgahb_registers; 13] = unsafe { { let mut __init: [a6xx_cluster_dbgahb_registers; 13] = core::mem::zeroed();
__init[0].id = (((1 as i32)) as u32);
__init[0].regbase = (((188416 as i32)) as u32);
__init[0].statetype = (((65 as i32)) as u32);
__init[0].regs = (((&raw const (a6xx_sp_vs_hlsq_cluster))) as *const u32);
__init[0].num_sets = (((2 as u64)) as u32);
__init[1].id = (((1 as i32)) as u32);
__init[1].regbase = (((172032 as i32)) as u32);
__init[1].statetype = (((33 as i32)) as u32);
__init[1].regs = (((&raw const (a6xx_sp_vs_sp_cluster))) as *const u32);
__init[1].num_sets = (((6 as u64)) as u32);
__init[2].id = (((1 as i32)) as u32);
__init[2].regbase = (((188416 as i32)) as u32);
__init[2].statetype = (((65 as i32)) as u32);
__init[2].regs = (((&raw const (a6xx_hlsq_duplicate_cluster))) as *const u32);
__init[2].num_sets = (((2 as u64)) as u32);
__init[3].id = (((1 as i32)) as u32);
__init[3].regbase = (((172032 as i32)) as u32);
__init[3].statetype = (((33 as i32)) as u32);
__init[3].regs = (((&raw const (a6xx_sp_duplicate_cluster))) as *const u32);
__init[3].num_sets = (((4 as u64)) as u32);
__init[4].id = (((1 as i32)) as u32);
__init[4].regbase = (((180224 as i32)) as u32);
__init[4].statetype = (((1 as i32)) as u32);
__init[4].regs = (((&raw const (a6xx_tp_duplicate_cluster))) as *const u32);
__init[4].num_sets = (((3 as u64)) as u32);
__init[5].id = (((4 as i32)) as u32);
__init[5].regbase = (((188416 as i32)) as u32);
__init[5].statetype = (((66 as i32)) as u32);
__init[5].regs = (((&raw const (a6xx_sp_ps_hlsq_cluster))) as *const u32);
__init[5].num_sets = (((5 as u64)) as u32);
__init[6].id = (((4 as i32)) as u32);
__init[6].regbase = (((172032 as i32)) as u32);
__init[6].statetype = (((34 as i32)) as u32);
__init[6].regs = (((&raw const (a6xx_sp_ps_sp_cluster))) as *const u32);
__init[6].num_sets = (((7 as u64)) as u32);
__init[7].id = (((4 as i32)) as u32);
__init[7].regbase = (((176128 as i32)) as u32);
__init[7].statetype = (((38 as i32)) as u32);
__init[7].regs = (((&raw const (a6xx_sp_ps_sp_2d_cluster))) as *const u32);
__init[7].num_sets = (((1 as u64)) as u32);
__init[8].id = (((4 as i32)) as u32);
__init[8].regbase = (((180224 as i32)) as u32);
__init[8].statetype = (((2 as i32)) as u32);
__init[8].regs = (((&raw const (a6xx_sp_ps_tp_cluster))) as *const u32);
__init[8].num_sets = (((2 as u64)) as u32);
__init[9].id = (((4 as i32)) as u32);
__init[9].regbase = (((184320 as i32)) as u32);
__init[9].statetype = (((6 as i32)) as u32);
__init[9].regs = (((&raw const (a6xx_sp_ps_tp_2d_cluster))) as *const u32);
__init[9].num_sets = (((1 as u64)) as u32);
__init[10].id = (((4 as i32)) as u32);
__init[10].regbase = (((188416 as i32)) as u32);
__init[10].statetype = (((66 as i32)) as u32);
__init[10].regs = (((&raw const (a6xx_hlsq_duplicate_cluster))) as *const u32);
__init[10].num_sets = (((2 as u64)) as u32);
__init[11].id = (((4 as i32)) as u32);
__init[11].regbase = (((172032 as i32)) as u32);
__init[11].statetype = (((34 as i32)) as u32);
__init[11].regs = (((&raw const (a6xx_sp_duplicate_cluster))) as *const u32);
__init[11].num_sets = (((4 as u64)) as u32);
__init[12].id = (((4 as i32)) as u32);
__init[12].regbase = (((180224 as i32)) as u32);
__init[12].statetype = (((2 as i32)) as u32);
__init[12].regs = (((&raw const (a6xx_tp_duplicate_cluster))) as *const u32);
__init[12].num_sets = (((3 as u64)) as u32);
__init } };
    pub static a6xx_hlsq_non_ctx_registers: [u32; 10] = unsafe { { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (((48640 as i32)) as u32);
__init[1] = (((48641 as i32)) as u32);
__init[2] = (((48644 as i32)) as u32);
__init[3] = (((48645 as i32)) as u32);
__init[4] = (((48648 as i32)) as u32);
__init[5] = (((48649 as i32)) as u32);
__init[6] = (((48656 as i32)) as u32);
__init[7] = (((48661 as i32)) as u32);
__init[8] = (((48672 as i32)) as u32);
__init[9] = (((48675 as i32)) as u32);
__init } };
    pub static a6xx_sp_non_ctx_registers: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((44544 as i32)) as u32);
__init[1] = (((44548 as i32)) as u32);
__init[2] = (((44556 as i32)) as u32);
__init[3] = (((44556 as i32)) as u32);
__init[4] = (((44559 as i32)) as u32);
__init[5] = (((44587 as i32)) as u32);
__init[6] = (((44592 as i32)) as u32);
__init[7] = (((44594 as i32)) as u32);
__init[8] = (((44597 as i32)) as u32);
__init[9] = (((44597 as i32)) as u32);
__init[10] = (((44602 as i32)) as u32);
__init[11] = (((44607 as i32)) as u32);
__init[12] = (((44624 as i32)) as u32);
__init[13] = (((44626 as i32)) as u32);
__init } };
    pub static a6xx_tp_non_ctx_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((46592 as i32)) as u32);
__init[1] = (((46593 as i32)) as u32);
__init[2] = (((46596 as i32)) as u32);
__init[3] = (((46597 as i32)) as u32);
__init[4] = (((46608 as i32)) as u32);
__init[5] = (((46619 as i32)) as u32);
__init[6] = (((46624 as i32)) as u32);
__init[7] = (((46627 as i32)) as u32);
__init } };
    pub static mut a6xx_non_ctx_dbgahb: [a6xx_non_ctx_dbgahb_registers; 3] = unsafe { { let mut __init: [a6xx_non_ctx_dbgahb_registers; 3] = core::mem::zeroed();
__init[0].regbase = (((194560 as i32)) as u32);
__init[0].statetype = (((64 as i32)) as u32);
__init[0].regs = (((&raw const (a6xx_hlsq_non_ctx_registers))) as *const u32);
__init[0].num_sets = (((5 as u64)) as u32);
__init[1].regbase = (((178176 as i32)) as u32);
__init[1].statetype = (((32 as i32)) as u32);
__init[1].regs = (((&raw const (a6xx_sp_non_ctx_registers))) as *const u32);
__init[1].num_sets = (((7 as u64)) as u32);
__init[2].regbase = (((186368 as i32)) as u32);
__init[2].statetype = (0 as u32);
__init[2].regs = (((&raw const (a6xx_tp_non_ctx_registers))) as *const u32);
__init[2].num_sets = (((4 as u64)) as u32);
__init } };
    pub static a6xx_vbif_registers: [u32; 84] = unsafe { { let mut __init: [u32; 84] = core::mem::zeroed();
__init[0] = (((12288 as i32)) as u32);
__init[1] = (((12295 as i32)) as u32);
__init[2] = (((12300 as i32)) as u32);
__init[3] = (((12308 as i32)) as u32);
__init[4] = (((12312 as i32)) as u32);
__init[5] = (((12333 as i32)) as u32);
__init[6] = (((12336 as i32)) as u32);
__init[7] = (((12337 as i32)) as u32);
__init[8] = (((12340 as i32)) as u32);
__init[9] = (((12342 as i32)) as u32);
__init[10] = (((12348 as i32)) as u32);
__init[11] = (((12349 as i32)) as u32);
__init[12] = (((12352 as i32)) as u32);
__init[13] = (((12352 as i32)) as u32);
__init[14] = (((12354 as i32)) as u32);
__init[15] = (((12354 as i32)) as u32);
__init[16] = (((12361 as i32)) as u32);
__init[17] = (((12361 as i32)) as u32);
__init[18] = (((12376 as i32)) as u32);
__init[19] = (((12376 as i32)) as u32);
__init[20] = (((12378 as i32)) as u32);
__init[21] = (((12385 as i32)) as u32);
__init[22] = (((12388 as i32)) as u32);
__init[23] = (((12392 as i32)) as u32);
__init[24] = (((12396 as i32)) as u32);
__init[25] = (((12397 as i32)) as u32);
__init[26] = (((12416 as i32)) as u32);
__init[27] = (((12424 as i32)) as u32);
__init[28] = (((12427 as i32)) as u32);
__init[29] = (((12428 as i32)) as u32);
__init[30] = (((12432 as i32)) as u32);
__init[31] = (((12436 as i32)) as u32);
__init[32] = (((12440 as i32)) as u32);
__init[33] = (((12440 as i32)) as u32);
__init[34] = (((12444 as i32)) as u32);
__init[35] = (((12444 as i32)) as u32);
__init[36] = (((12480 as i32)) as u32);
__init[37] = (((12480 as i32)) as u32);
__init[38] = (((12488 as i32)) as u32);
__init[39] = (((12488 as i32)) as u32);
__init[40] = (((12496 as i32)) as u32);
__init[41] = (((12496 as i32)) as u32);
__init[42] = (((12504 as i32)) as u32);
__init[43] = (((12504 as i32)) as u32);
__init[44] = (((12512 as i32)) as u32);
__init[45] = (((12512 as i32)) as u32);
__init[46] = (((12544 as i32)) as u32);
__init[47] = (((12544 as i32)) as u32);
__init[48] = (((12552 as i32)) as u32);
__init[49] = (((12552 as i32)) as u32);
__init[50] = (((12560 as i32)) as u32);
__init[51] = (((12560 as i32)) as u32);
__init[52] = (((12568 as i32)) as u32);
__init[53] = (((12568 as i32)) as u32);
__init[54] = (((12576 as i32)) as u32);
__init[55] = (((12576 as i32)) as u32);
__init[56] = (((12580 as i32)) as u32);
__init[57] = (((12581 as i32)) as u32);
__init[58] = (((12585 as i32)) as u32);
__init[59] = (((12585 as i32)) as u32);
__init[60] = (((12593 as i32)) as u32);
__init[61] = (((12593 as i32)) as u32);
__init[62] = (((12628 as i32)) as u32);
__init[63] = (((12628 as i32)) as u32);
__init[64] = (((12630 as i32)) as u32);
__init[65] = (((12630 as i32)) as u32);
__init[66] = (((12632 as i32)) as u32);
__init[67] = (((12632 as i32)) as u32);
__init[68] = (((12634 as i32)) as u32);
__init[69] = (((12634 as i32)) as u32);
__init[70] = (((12636 as i32)) as u32);
__init[71] = (((12636 as i32)) as u32);
__init[72] = (((12638 as i32)) as u32);
__init[73] = (((12638 as i32)) as u32);
__init[74] = (((12640 as i32)) as u32);
__init[75] = (((12640 as i32)) as u32);
__init[76] = (((12642 as i32)) as u32);
__init[77] = (((12642 as i32)) as u32);
__init[78] = (((13324 as i32)) as u32);
__init[79] = (((13324 as i32)) as u32);
__init[80] = (((13328 as i32)) as u32);
__init[81] = (((13328 as i32)) as u32);
__init[82] = (((14336 as i32)) as u32);
__init[83] = (((14337 as i32)) as u32);
__init } };
    pub static a6xx_gbif_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((15360 as i32)) as u32);
__init[1] = (((15371 as i32)) as u32);
__init[2] = (((15424 as i32)) as u32);
__init[3] = (((15431 as i32)) as u32);
__init[4] = (((15552 as i32)) as u32);
__init[5] = (((15569 as i32)) as u32);
__init[6] = (((3642 as i32)) as u32);
__init[7] = (((3642 as i32)) as u32);
__init } };
    pub static a6xx_gbif_reinit_registers: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((15360 as i32)) as u32);
__init[1] = (((15371 as i32)) as u32);
__init[2] = (((15424 as i32)) as u32);
__init[3] = (((15431 as i32)) as u32);
__init[4] = (((15433 as i32)) as u32);
__init[5] = (((15434 as i32)) as u32);
__init[6] = (((15552 as i32)) as u32);
__init[7] = (((15569 as i32)) as u32);
__init[8] = (((3642 as i32)) as u32);
__init[9] = (((3642 as i32)) as u32);
__init[10] = (((22 as i32)) as u32);
__init[11] = (((23 as i32)) as u32);
__init } };
    pub static a6xx_rb_rac_registers: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((36356 as i32)) as u32);
__init[1] = (((36357 as i32)) as u32);
__init[2] = (((36359 as i32)) as u32);
__init[3] = (((36360 as i32)) as u32);
__init[4] = (((36368 as i32)) as u32);
__init[5] = (((36380 as i32)) as u32);
__init[6] = (((36384 as i32)) as u32);
__init[7] = (((36389 as i32)) as u32);
__init[8] = (((36392 as i32)) as u32);
__init[9] = (((36392 as i32)) as u32);
__init[10] = (((36396 as i32)) as u32);
__init[11] = (((36399 as i32)) as u32);
__init[12] = (((36432 as i32)) as u32);
__init[13] = (((36434 as i32)) as u32);
__init } };
    pub static a6xx_rb_rbp_registers: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((36353 as i32)) as u32);
__init[1] = (((36353 as i32)) as u32);
__init[2] = (((36364 as i32)) as u32);
__init[3] = (((36364 as i32)) as u32);
__init[4] = (((36411 as i32)) as u32);
__init[5] = (((36414 as i32)) as u32);
__init[6] = (((36416 as i32)) as u32);
__init[7] = (((36419 as i32)) as u32);
__init[8] = (((36435 as i32)) as u32);
__init[9] = (((36447 as i32)) as u32);
__init[10] = (((36464 as i32)) as u32);
__init[11] = (((36471 as i32)) as u32);
__init } };
    pub static a6xx_registers: [u32; 160] = unsafe { { let mut __init: [u32; 160] = core::mem::zeroed();
__init[0] = (0 as u32);
__init[1] = (((2 as i32)) as u32);
__init[2] = (((16 as i32)) as u32);
__init[3] = (((16 as i32)) as u32);
__init[4] = (((18 as i32)) as u32);
__init[5] = (((18 as i32)) as u32);
__init[6] = (((24 as i32)) as u32);
__init[7] = (((27 as i32)) as u32);
__init[8] = (((30 as i32)) as u32);
__init[9] = (((50 as i32)) as u32);
__init[10] = (((56 as i32)) as u32);
__init[11] = (((60 as i32)) as u32);
__init[12] = (((66 as i32)) as u32);
__init[13] = (((66 as i32)) as u32);
__init[14] = (((68 as i32)) as u32);
__init[15] = (((68 as i32)) as u32);
__init[16] = (((71 as i32)) as u32);
__init[17] = (((71 as i32)) as u32);
__init[18] = (((86 as i32)) as u32);
__init[19] = (((86 as i32)) as u32);
__init[20] = (((173 as i32)) as u32);
__init[21] = (((174 as i32)) as u32);
__init[22] = (((176 as i32)) as u32);
__init[23] = (((251 as i32)) as u32);
__init[24] = (((256 as i32)) as u32);
__init[25] = (((285 as i32)) as u32);
__init[26] = (((512 as i32)) as u32);
__init[27] = (((525 as i32)) as u32);
__init[28] = (((536 as i32)) as u32);
__init[29] = (((573 as i32)) as u32);
__init[30] = (((1024 as i32)) as u32);
__init[31] = (((1273 as i32)) as u32);
__init[32] = (((1280 as i32)) as u32);
__init[33] = (((1280 as i32)) as u32);
__init[34] = (((1285 as i32)) as u32);
__init[35] = (((1291 as i32)) as u32);
__init[36] = (((1294 as i32)) as u32);
__init[37] = (((1297 as i32)) as u32);
__init[38] = (((1331 as i32)) as u32);
__init[39] = (((1331 as i32)) as u32);
__init[40] = (((1344 as i32)) as u32);
__init[41] = (((1365 as i32)) as u32);
__init[42] = (((2048 as i32)) as u32);
__init[43] = (((2051 as i32)) as u32);
__init[44] = (((2054 as i32)) as u32);
__init[45] = (((2056 as i32)) as u32);
__init[46] = (((2064 as i32)) as u32);
__init[47] = (((2067 as i32)) as u32);
__init[48] = (((2080 as i32)) as u32);
__init[49] = (((2081 as i32)) as u32);
__init[50] = (((2083 as i32)) as u32);
__init[51] = (((2084 as i32)) as u32);
__init[52] = (((2086 as i32)) as u32);
__init[53] = (((2087 as i32)) as u32);
__init[54] = (((2096 as i32)) as u32);
__init[55] = (((2099 as i32)) as u32);
__init[56] = (((2112 as i32)) as u32);
__init[57] = (((2117 as i32)) as u32);
__init[58] = (((2127 as i32)) as u32);
__init[59] = (((2159 as i32)) as u32);
__init[60] = (((2176 as i32)) as u32);
__init[61] = (((2186 as i32)) as u32);
__init[62] = (((2208 as i32)) as u32);
__init[63] = (((2219 as i32)) as u32);
__init[64] = (((2240 as i32)) as u32);
__init[65] = (((2244 as i32)) as u32);
__init[66] = (((2256 as i32)) as u32);
__init[67] = (((2269 as i32)) as u32);
__init[68] = (((2288 as i32)) as u32);
__init[69] = (((2291 as i32)) as u32);
__init[70] = (((2304 as i32)) as u32);
__init[71] = (((2307 as i32)) as u32);
__init[72] = (((2312 as i32)) as u32);
__init[73] = (((2321 as i32)) as u32);
__init[74] = (((2344 as i32)) as u32);
__init[75] = (((2366 as i32)) as u32);
__init[76] = (((2370 as i32)) as u32);
__init[77] = (((2381 as i32)) as u32);
__init[78] = (((2432 as i32)) as u32);
__init[79] = (((2436 as i32)) as u32);
__init[80] = (((2445 as i32)) as u32);
__init[81] = (((2454 as i32)) as u32);
__init[82] = (((2456 as i32)) as u32);
__init[83] = (((2462 as i32)) as u32);
__init[84] = (((2464 as i32)) as u32);
__init[85] = (((2470 as i32)) as u32);
__init[86] = (((2472 as i32)) as u32);
__init[87] = (((2478 as i32)) as u32);
__init[88] = (((2480 as i32)) as u32);
__init[89] = (((2481 as i32)) as u32);
__init[90] = (((2498 as i32)) as u32);
__init[91] = (((2504 as i32)) as u32);
__init[92] = (((2560 as i32)) as u32);
__init[93] = (((2563 as i32)) as u32);
__init[94] = (((3072 as i32)) as u32);
__init[95] = (((3076 as i32)) as u32);
__init[96] = (((3078 as i32)) as u32);
__init[97] = (((3078 as i32)) as u32);
__init[98] = (((3088 as i32)) as u32);
__init[99] = (((3289 as i32)) as u32);
__init[100] = (((3584 as i32)) as u32);
__init[101] = (((3598 as i32)) as u32);
__init[102] = (((3600 as i32)) as u32);
__init[103] = (((3603 as i32)) as u32);
__init[104] = (((3607 as i32)) as u32);
__init[105] = (((3609 as i32)) as u32);
__init[106] = (((3612 as i32)) as u32);
__init[107] = (((3627 as i32)) as u32);
__init[108] = (((3632 as i32)) as u32);
__init[109] = (((3634 as i32)) as u32);
__init[110] = (((3640 as i32)) as u32);
__init[111] = (((3641 as i32)) as u32);
__init[112] = (((34304 as i32)) as u32);
__init[113] = (((34305 as i32)) as u32);
__init[114] = (((34320 as i32)) as u32);
__init[115] = (((34331 as i32)) as u32);
__init[116] = (((34336 as i32)) as u32);
__init[117] = (((34336 as i32)) as u32);
__init[118] = (((34344 as i32)) as u32);
__init[119] = (((34347 as i32)) as u32);
__init[120] = (((34352 as i32)) as u32);
__init[121] = (((34359 as i32)) as u32);
__init[122] = (((38400 as i32)) as u32);
__init[123] = (((38404 as i32)) as u32);
__init[124] = (((38436 as i32)) as u32);
__init[125] = (((38455 as i32)) as u32);
__init[126] = (((40448 as i32)) as u32);
__init[127] = (((40449 as i32)) as u32);
__init[128] = (((40451 as i32)) as u32);
__init[129] = (((40462 as i32)) as u32);
__init[130] = (((40465 as i32)) as u32);
__init[131] = (((40470 as i32)) as u32);
__init[132] = (((40473 as i32)) as u32);
__init[133] = (((40473 as i32)) as u32);
__init[134] = (((40476 as i32)) as u32);
__init[135] = (((40476 as i32)) as u32);
__init[136] = (((40480 as i32)) as u32);
__init[137] = (((40483 as i32)) as u32);
__init[138] = (((40496 as i32)) as u32);
__init[139] = (((40497 as i32)) as u32);
__init[140] = (((40500 as i32)) as u32);
__init[141] = (((40500 as i32)) as u32);
__init[142] = (((40560 as i32)) as u32);
__init[143] = (((40562 as i32)) as u32);
__init[144] = (((40568 as i32)) as u32);
__init[145] = (((40569 as i32)) as u32);
__init[146] = (((40576 as i32)) as u32);
__init[147] = (((40959 as i32)) as u32);
__init[148] = (((42496 as i32)) as u32);
__init[149] = (((42497 as i32)) as u32);
__init[150] = (((42499 as i32)) as u32);
__init[151] = (((42499 as i32)) as u32);
__init[152] = (((42506 as i32)) as u32);
__init[153] = (((42506 as i32)) as u32);
__init[154] = (((42512 as i32)) as u32);
__init[155] = (((42519 as i32)) as u32);
__init[156] = (((42544 as i32)) as u32);
__init[157] = (((42544 as i32)) as u32);
__init[158] = (((53250 as i32)) as u32);
__init[159] = (((53251 as i32)) as u32);
__init } };
    pub static a660_registers: [u32; 8] = unsafe { { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (((3644 as i32)) as u32);
__init[1] = (((3644 as i32)) as u32);
__init[2] = (((1532 as i32)) as u32);
__init[3] = (((1535 as i32)) as u32);
__init[4] = (((2816 as i32)) as u32);
__init[5] = (((2880 as i32)) as u32);
__init[6] = (((2944 as i32)) as u32);
__init[7] = (((2947 as i32)) as u32);
__init } };
    pub static a6xx_pre_crashdumper_registers: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((528 as i32)) as u32);
__init[1] = (((531 as i32)) as u32);
__init[2] = (((2085 as i32)) as u32);
__init[3] = (((2085 as i32)) as u32);
__init } };
    pub static a6xx_gmu_wrapper_registers: [u32; 12] = unsafe { { let mut __init: [u32; 12] = core::mem::zeroed();
__init[0] = (((129088 as i32)) as u32);
__init[1] = (((129088 as i32)) as u32);
__init[2] = (((129092 as i32)) as u32);
__init[3] = (((129093 as i32)) as u32);
__init[4] = (((129159 as i32)) as u32);
__init[5] = (((129161 as i32)) as u32);
__init[6] = (((129232 as i32)) as u32);
__init[7] = (((129232 as i32)) as u32);
__init[8] = (((146188 as i32)) as u32);
__init[9] = (((146190 as i32)) as u32);
__init[10] = (((146197 as i32)) as u32);
__init[11] = (((146197 as i32)) as u32);
__init } };
    pub static a6xx_holi_gmu_wrapper_registers: [u32; 14] = unsafe { { let mut __init: [u32; 14] = core::mem::zeroed();
__init[0] = (((108672 as i32)) as u32);
__init[1] = (((108673 as i32)) as u32);
__init[2] = (((129088 as i32)) as u32);
__init[3] = (((129088 as i32)) as u32);
__init[4] = (((129092 as i32)) as u32);
__init[5] = (((129093 as i32)) as u32);
__init[6] = (((129159 as i32)) as u32);
__init[7] = (((129161 as i32)) as u32);
__init[8] = (((129232 as i32)) as u32);
__init[9] = (((129232 as i32)) as u32);
__init[10] = (((146188 as i32)) as u32);
__init[11] = (((146190 as i32)) as u32);
__init[12] = (((146197 as i32)) as u32);
__init[13] = (((146197 as i32)) as u32);
__init } };
    pub static a6xx_dbgc_debugbus_blocks: [adreno_debugbus_block; 39] = unsafe { { let mut __init: [adreno_debugbus_block; 39] = core::mem::zeroed();
__init[0].block_id = (((1 as i32)) as u32);
__init[0].dwords = (((256 as i32)) as u32);
__init[1].block_id = (((2 as i32)) as u32);
__init[1].dwords = (((256 as i32)) as u32);
__init[2].block_id = (((4 as i32)) as u32);
__init[2].dwords = (((256 as i32)) as u32);
__init[3].block_id = (((5 as i32)) as u32);
__init[3].dwords = (((256 as i32)) as u32);
__init[4].block_id = (((6 as i32)) as u32);
__init[4].dwords = (((256 as i32)) as u32);
__init[5].block_id = (((7 as i32)) as u32);
__init[5].dwords = (((256 as i32)) as u32);
__init[6].block_id = (((8 as i32)) as u32);
__init[6].dwords = (((256 as i32)) as u32);
__init[7].block_id = (((9 as i32)) as u32);
__init[7].dwords = (((256 as i32)) as u32);
__init[8].block_id = (((10 as i32)) as u32);
__init[8].dwords = (((256 as i32)) as u32);
__init[9].block_id = (((11 as i32)) as u32);
__init[9].dwords = (((256 as i32)) as u32);
__init[10].block_id = (((12 as i32)) as u32);
__init[10].dwords = (((256 as i32)) as u32);
__init[11].block_id = (((13 as i32)) as u32);
__init[11].dwords = (((256 as i32)) as u32);
__init[12].block_id = (((14 as i32)) as u32);
__init[12].dwords = (((256 as i32)) as u32);
__init[13].block_id = (((16 as i32)) as u32);
__init[13].dwords = (((256 as i32)) as u32);
__init[14].block_id = (((17 as i32)) as u32);
__init[14].dwords = (((256 as i32)) as u32);
__init[15].block_id = (((18 as i32)) as u32);
__init[15].dwords = (((256 as i32)) as u32);
__init[16].block_id = (((20 as i32)) as u32);
__init[16].dwords = (((256 as i32)) as u32);
__init[17].block_id = (((21 as i32)) as u32);
__init[17].dwords = (((256 as i32)) as u32);
__init[18].block_id = (((22 as i32)) as u32);
__init[18].dwords = (((256 as i32)) as u32);
__init[19].block_id = (((24 as i32)) as u32);
__init[19].dwords = (((256 as i32)) as u32);
__init[20].block_id = (((25 as i32)) as u32);
__init[20].dwords = (((256 as i32)) as u32);
__init[21].block_id = (((29 as i32)) as u32);
__init[21].dwords = (((256 as i32)) as u32);
__init[22].block_id = (((30 as i32)) as u32);
__init[22].dwords = (((256 as i32)) as u32);
__init[23].block_id = (((31 as i32)) as u32);
__init[23].dwords = (((256 as i32)) as u32);
__init[24].block_id = (((32 as i32)) as u32);
__init[24].dwords = (((256 as i32)) as u32);
__init[25].block_id = (((33 as i32)) as u32);
__init[25].dwords = (((256 as i32)) as u32);
__init[26].block_id = (((36 as i32)) as u32);
__init[26].dwords = (((256 as i32)) as u32);
__init[27].block_id = (((40 as i32)) as u32);
__init[27].dwords = (((256 as i32)) as u32);
__init[28].block_id = (((41 as i32)) as u32);
__init[28].dwords = (((256 as i32)) as u32);
__init[29].block_id = (((56 as i32)) as u32);
__init[29].dwords = (((256 as i32)) as u32);
__init[30].block_id = (((57 as i32)) as u32);
__init[30].dwords = (((256 as i32)) as u32);
__init[31].block_id = (((58 as i32)) as u32);
__init[31].dwords = (((256 as i32)) as u32);
__init[32].block_id = (((59 as i32)) as u32);
__init[32].dwords = (((256 as i32)) as u32);
__init[33].block_id = (((64 as i32)) as u32);
__init[33].dwords = (((256 as i32)) as u32);
__init[34].block_id = (((65 as i32)) as u32);
__init[34].dwords = (((256 as i32)) as u32);
__init[35].block_id = (((72 as i32)) as u32);
__init[35].dwords = (((256 as i32)) as u32);
__init[36].block_id = (((73 as i32)) as u32);
__init[36].dwords = (((256 as i32)) as u32);
__init[37].block_id = (((74 as i32)) as u32);
__init[37].dwords = (((256 as i32)) as u32);
__init[38].block_id = (((75 as i32)) as u32);
__init[38].dwords = (((256 as i32)) as u32);
__init } };
    pub static a6xx_vbif_debugbus_blocks: adreno_debugbus_block = unsafe { { let mut __init: adreno_debugbus_block = core::mem::zeroed();
__init.block_id = (((3 as i32)) as u32);
__init.dwords = (((256 as i32)) as u32);
__init } };
    pub static a6xx_cx_dbgc_debugbus_blocks: [adreno_debugbus_block; 2] = unsafe { { let mut __init: [adreno_debugbus_block; 2] = core::mem::zeroed();
__init[0].block_id = (((19 as i32)) as u32);
__init[0].dwords = (((256 as i32)) as u32);
__init[1].block_id = (((23 as i32)) as u32);
__init[1].dwords = (((256 as i32)) as u32);
__init } };
    pub static a650_dbgc_debugbus_blocks: [adreno_debugbus_block; 13] = unsafe { { let mut __init: [adreno_debugbus_block; 13] = core::mem::zeroed();
__init[0].block_id = (((34 as i32)) as u32);
__init[0].dwords = (((256 as i32)) as u32);
__init[1].block_id = (((42 as i32)) as u32);
__init[1].dwords = (((256 as i32)) as u32);
__init[2].block_id = (((60 as i32)) as u32);
__init[2].dwords = (((256 as i32)) as u32);
__init[3].block_id = (((61 as i32)) as u32);
__init[3].dwords = (((256 as i32)) as u32);
__init[4].block_id = (((66 as i32)) as u32);
__init[4].dwords = (((256 as i32)) as u32);
__init[5].block_id = (((76 as i32)) as u32);
__init[5].dwords = (((256 as i32)) as u32);
__init[6].block_id = (((77 as i32)) as u32);
__init[6].dwords = (((256 as i32)) as u32);
__init[7].block_id = (((88 as i32)) as u32);
__init[7].dwords = (((256 as i32)) as u32);
__init[8].block_id = (((89 as i32)) as u32);
__init[8].dwords = (((256 as i32)) as u32);
__init[9].block_id = (((90 as i32)) as u32);
__init[9].dwords = (((256 as i32)) as u32);
__init[10].block_id = (((91 as i32)) as u32);
__init[10].dwords = (((256 as i32)) as u32);
__init[11].block_id = (((92 as i32)) as u32);
__init[11].dwords = (((256 as i32)) as u32);
__init[12].block_id = (((93 as i32)) as u32);
__init[12].dwords = (((256 as i32)) as u32);
__init } };
    pub static mut a6xx_shader_blocks: [a6xx_shader_block; 45] = unsafe { { let mut __init: [a6xx_shader_block; 45] = core::mem::zeroed();
__init[0].statetype = (((9 as i32)) as u32);
__init[0].sz = (((512 as i32)) as u32);
__init[1].statetype = (((10 as i32)) as u32);
__init[1].sz = (((128 as i32)) as u32);
__init[2].statetype = (((11 as i32)) as u32);
__init[2].sz = (((960 as i32)) as u32);
__init[3].statetype = (((25 as i32)) as u32);
__init[3].sz = (((512 as i32)) as u32);
__init[4].statetype = (((26 as i32)) as u32);
__init[4].sz = (((128 as i32)) as u32);
__init[5].statetype = (((27 as i32)) as u32);
__init[5].sz = (((960 as i32)) as u32);
__init[6].statetype = (((41 as i32)) as u32);
__init[6].sz = (((2048 as i32)) as u32);
__init[7].statetype = (((42 as i32)) as u32);
__init[7].sz = (((2048 as i32)) as u32);
__init[8].statetype = (((43 as i32)) as u32);
__init[8].sz = (((2048 as i32)) as u32);
__init[9].statetype = (((44 as i32)) as u32);
__init[9].sz = (((2048 as i32)) as u32);
__init[10].statetype = (((45 as i32)) as u32);
__init[10].sz = (((2048 as i32)) as u32);
__init[11].statetype = (((46 as i32)) as u32);
__init[11].sz = (((2048 as i32)) as u32);
__init[12].statetype = (((47 as i32)) as u32);
__init[12].sz = (((512 as i32)) as u32);
__init[13].statetype = (((48 as i32)) as u32);
__init[13].sz = (((2048 as i32)) as u32);
__init[14].statetype = (((49 as i32)) as u32);
__init[14].sz = (((640 as i32)) as u32);
__init[15].statetype = (((50 as i32)) as u32);
__init[15].sz = (((128 as i32)) as u32);
__init[16].statetype = (((51 as i32)) as u32);
__init[16].sz = (((128 as i32)) as u32);
__init[17].statetype = (((52 as i32)) as u32);
__init[17].sz = (((128 as i32)) as u32);
__init[18].statetype = (((53 as i32)) as u32);
__init[18].sz = (((128 as i32)) as u32);
__init[19].statetype = (((54 as i32)) as u32);
__init[19].sz = (((128 as i32)) as u32);
__init[20].statetype = (((55 as i32)) as u32);
__init[20].sz = (((63 as i32)) as u32);
__init[21].statetype = (((73 as i32)) as u32);
__init[21].sz = (((448 as i32)) as u32);
__init[22].statetype = (((74 as i32)) as u32);
__init[22].sz = (((640 as i32)) as u32);
__init[23].statetype = (((75 as i32)) as u32);
__init[23].sz = (((64 as i32)) as u32);
__init[24].statetype = (((76 as i32)) as u32);
__init[24].sz = (((64 as i32)) as u32);
__init[25].statetype = (((77 as i32)) as u32);
__init[25].sz = (((4 as i32)) as u32);
__init[26].statetype = (((78 as i32)) as u32);
__init[26].sz = (((4 as i32)) as u32);
__init[27].statetype = (((80 as i32)) as u32);
__init[27].sz = (((448 as i32)) as u32);
__init[28].statetype = (((81 as i32)) as u32);
__init[28].sz = (((1408 as i32)) as u32);
__init[29].statetype = (((82 as i32)) as u32);
__init[29].sz = (((2048 as i32)) as u32);
__init[30].statetype = (((83 as i32)) as u32);
__init[30].sz = (((2048 as i32)) as u32);
__init[31].statetype = (((84 as i32)) as u32);
__init[31].sz = (((2048 as i32)) as u32);
__init[32].statetype = (((85 as i32)) as u32);
__init[32].sz = (((8 as i32)) as u32);
__init[33].statetype = (((86 as i32)) as u32);
__init[33].sz = (((4 as i32)) as u32);
__init[34].statetype = (((87 as i32)) as u32);
__init[34].sz = (((128 as i32)) as u32);
__init[35].statetype = (((88 as i32)) as u32);
__init[35].sz = (((12 as i32)) as u32);
__init[36].statetype = (((89 as i32)) as u32);
__init[36].sz = (((16 as i32)) as u32);
__init[37].statetype = (((90 as i32)) as u32);
__init[37].sz = (((40 as i32)) as u32);
__init[38].statetype = (((91 as i32)) as u32);
__init[38].sz = (((20 as i32)) as u32);
__init[39].statetype = (((96 as i32)) as u32);
__init[39].sz = (((64 as i32)) as u32);
__init[40].statetype = (((97 as i32)) as u32);
__init[40].sz = (((64 as i32)) as u32);
__init[41].statetype = (((98 as i32)) as u32);
__init[41].sz = (((64 as i32)) as u32);
__init[42].statetype = (((112 as i32)) as u32);
__init[42].sz = (((512 as i32)) as u32);
__init[43].statetype = (((113 as i32)) as u32);
__init[43].sz = (((512 as i32)) as u32);
__init[44].statetype = (((115 as i32)) as u32);
__init[44].sz = (((512 as i32)) as u32);
__init } };
    pub static mut a6xx_capturescript: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    pub static mut a6xx_crashdump_registers: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
    pub static mut crash_dump_valid: bool = false;
    pub static mut a6xx_cd_reg_end: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    pub static mut a6xx_reg_list: [reg_list; 4] = unsafe { { let mut __init: [reg_list; 4] = core::mem::zeroed();
__init[0].regs = (((&raw const (a6xx_registers))) as *const u32);
__init[0].count = (((80 as u64)) as u32);
__init[0].sel = (core::ptr::null_mut::<core::ffi::c_void>() as *const sel_reg);
__init[1].regs = (((&raw const (a660_registers))) as *const u32);
__init[1].count = (((4 as u64)) as u32);
__init[1].sel = (core::ptr::null_mut::<core::ffi::c_void>() as *const sel_reg);
__init[2].regs = (((&raw const (a6xx_rb_rac_registers))) as *const u32);
__init[2].count = (((7 as u64)) as u32);
__init[2].sel = (((&raw const (_a6xx_rb_rac_aperture))) as *const sel_reg);
__init[3].regs = (((&raw const (a6xx_rb_rbp_registers))) as *const u32);
__init[3].count = (((6 as u64)) as u32);
__init[3].sel = (((&raw const (_a6xx_rb_rbp_aperture))) as *const sel_reg);
__init } };
}
use __globals::a6xx_gras_cluster;
use __globals::a6xx_ps_cluster_rac;
use __globals::a6xx_ps_cluster_rbp;
use __globals::a6xx_vpc_ps_cluster;
use __globals::a6xx_fe_cluster;
use __globals::a660_fe_cluster;
use __globals::a6xx_pc_vs_cluster;
use __globals::a650_isense_registers;
use __globals::_a6xx_rb_rac_aperture;
use __globals::_a6xx_rb_rbp_aperture;
use __globals::a6xx_clusters;
use __globals::a6xx_sp_vs_hlsq_cluster;
use __globals::a6xx_sp_vs_sp_cluster;
use __globals::a6xx_hlsq_duplicate_cluster;
use __globals::a6xx_sp_duplicate_cluster;
use __globals::a6xx_tp_duplicate_cluster;
use __globals::a6xx_sp_ps_hlsq_cluster;
use __globals::a6xx_sp_ps_sp_cluster;
use __globals::a6xx_sp_ps_sp_2d_cluster;
use __globals::a6xx_sp_ps_tp_cluster;
use __globals::a6xx_sp_ps_tp_2d_cluster;
use __globals::a6xx_dbgahb_ctx_clusters;
use __globals::a6xx_hlsq_non_ctx_registers;
use __globals::a6xx_sp_non_ctx_registers;
use __globals::a6xx_tp_non_ctx_registers;
use __globals::a6xx_non_ctx_dbgahb;
use __globals::a6xx_vbif_registers;
use __globals::a6xx_gbif_registers;
use __globals::a6xx_gbif_reinit_registers;
use __globals::a6xx_rb_rac_registers;
use __globals::a6xx_rb_rbp_registers;
use __globals::a6xx_registers;
use __globals::a660_registers;
use __globals::a6xx_pre_crashdumper_registers;
use __globals::a6xx_gmu_wrapper_registers;
use __globals::a6xx_holi_gmu_wrapper_registers;
use __globals::a6xx_dbgc_debugbus_blocks;
use __globals::a6xx_vbif_debugbus_blocks;
use __globals::a6xx_cx_dbgc_debugbus_blocks;
use __globals::a650_dbgc_debugbus_blocks;
use __globals::a6xx_shader_blocks;
use __globals::a6xx_capturescript;
use __globals::a6xx_crashdump_registers;
use __globals::crash_dump_valid;
use __globals::a6xx_cd_reg_end;
use __globals::a6xx_reg_list;

// source line 596
unsafe extern "C" fn a6xx_legacy_snapshot_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut regs: *mut reg_list) -> u64 {
    let mut snapshot_regs: kgsl_snapshot_registers = { let mut __init: kgsl_snapshot_registers = core::mem::zeroed();
__init.regs = (*(regs)).regs;
__init.count = (*(regs)).count;
__init };
    if !((*(regs)).sel).is_null() {
        kgsl_regwrite(device, (*((*(regs)).sel)).host_reg, (*((*(regs)).sel)).val);
    }
    return kgsl_snapshot_dump_registers(device, buf, remain, (((((&raw mut (snapshot_regs))) as *mut kgsl_snapshot_registers)) as *mut core::ffi::c_void));
}

// source line 611
unsafe extern "C" fn a6xx_snapshot_registers(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_regs);
    let mut regs: *mut reg_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_list);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_out: {
        header = ((buf) as *mut kgsl_snapshot_regs);
        regs = ((r#priv) as *mut reg_list);
        data = (((buf).wrapping_offset(((4u64)) as isize)) as *mut u32);
        count = (0 as u32);
        if (!(crash_dump_valid)) {
            return a6xx_legacy_snapshot_registers(device, buf, remain, regs);
        }
        if ((remain) < ((4u64))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_registers\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
                }
            }
            return (0 as u64);
        }
        src = ((((((*(a6xx_crashdump_registers)).hostptr) as *mut u8).wrapping_offset(((*(regs)).offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
        { let __old = remain; let __nv = __old.wrapping_sub((4u64)); remain = __nv; __nv };
        {
            j = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((*(regs)).count))) { break '__kf_loop_1; }
                start = (*((*(regs)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize));
                end = (*((*(regs)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(j))).wrapping_add((((1 as i32)) as u32)))) as isize));
                if ((remain) < (((((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u64))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"a6xx_snapshot_registers\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
                        }
                    }
                    break '__lbl_out;
                }
                { let __old = remain; let __nv = __old.wrapping_sub(((((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u64)); remain = __nv; __nv };
                {
                    k = start;
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old } }; }
                        if !(((k) <= (end))) { break '__kf_loop_2; }
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = k;
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*({ let __old = src; let __nv = (__old).wrapping_offset(1); src = __nv; __old }));
                    }
                }
            }
        }
    } // label: out
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut u32, count);
    return ((((((count).wrapping_mul((((8 as i32)) as u32)))) as u64)).wrapping_add((4u64)));
    0 as u64
}

// source line 657
unsafe extern "C" fn a6xx_snapshot_pre_crashdump_regs(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut pre_cdregs: kgsl_snapshot_registers = { let mut __init: kgsl_snapshot_registers = core::mem::zeroed();
__init.regs = (((&raw const (a6xx_pre_crashdumper_registers))) as *const u32);
__init.count = (((2 as u64)) as u32);
__init };
    return kgsl_snapshot_dump_registers(device, buf, remain, (((((&raw mut (pre_cdregs))) as *mut kgsl_snapshot_registers)) as *mut core::ffi::c_void));
}

// source line 668
unsafe extern "C" fn a6xx_legacy_snapshot_shader(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_shader = ((buf) as *mut kgsl_snapshot_shader);
    let mut info: *mut a6xx_shader_block_info = ((r#priv) as *mut a6xx_shader_block_info);
    let mut block: *mut a6xx_shader_block = (*(info)).block;
    let mut data: *mut u32 = (((buf).wrapping_offset(((12u64)) as isize)) as *mut u32);
    let mut read_sel: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!((*(device)).snapshot_legacy)) {
        return (0 as u64);
    }
    if ((remain) < ((((((((*(block)).sz) as u64)).wrapping_mul((4u64)))).wrapping_add((12u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_legacy_snapshot_shader\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"SHADER MEMORY\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    if (((adreno_is_a660({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })) != 0) && ((((((*(block)).statetype) == ((((51 as i32)) as u32)))) || ((((*(block)).statetype) == ((((41 as i32)) as u32))))))) {
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (((*(block)).statetype) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).index)) as *mut i32, (((*(info)).bank) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, (((*(block)).sz) as i32));
    read_sel = (((((*(block)).statetype) << (((8 as i32)) as u32))) | ((*(info)).bank));
    kgsl_regwrite(device, (((53248 as i32)) as u32), read_sel);
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(block)).sz))) { break '__kf_loop_1; }
            kgsl_regread(device, (((((51200 as i32)).wrapping_add(i))) as u32), (((&raw mut (val))) as *mut u32));
            (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = val;
        }
    }
    return (((((((*(block)).sz) as u64)).wrapping_mul((4u64)))).wrapping_add((12u64)));
}

// source line 721
unsafe extern "C" fn a6xx_snapshot_shader_memory(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_shader = ((buf) as *mut kgsl_snapshot_shader);
    let mut info: *mut a6xx_shader_block_info = ((r#priv) as *mut a6xx_shader_block_info);
    let mut block: *mut a6xx_shader_block = (*(info)).block;
    let mut data: *mut u32 = (((buf).wrapping_offset(((12u64)) as isize)) as *mut u32);
    if (!(crash_dump_valid)) {
        return a6xx_legacy_snapshot_shader(device, buf, remain, r#priv);
    }
    if ((remain) < ((((((((*(block)).sz) as u64)).wrapping_mul((4u64)))).wrapping_add((12u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_shader_memory\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"SHADER MEMORY\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (((*(block)).statetype) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).index)) as *mut i32, (((*(info)).bank) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, (((*(block)).sz) as i32));
    memcpy(((data) as *mut core::ffi::c_void), ((((((*(a6xx_crashdump_registers)).hostptr) as *mut u8).wrapping_offset(((*(info)).offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((((*(block)).sz) as u64)).wrapping_mul((4u64))));
    return (((((((*(block)).sz) as u64)).wrapping_mul((4u64)))).wrapping_add((12u64)));
}

// source line 749
unsafe extern "C" fn a6xx_snapshot_shader(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut info: a6xx_shader_block_info = core::mem::zeroed::<a6xx_shader_block_info>();
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((45 as u64)))) { break '__kf_loop_1; }
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((3 as i32)) as u32)))) { break '__kf_loop_2; }
                    (info).block = (((((((&raw mut (a6xx_shader_blocks))) as *mut a6xx_shader_block)).wrapping_offset((i) as isize))) as *mut a6xx_shader_block);
                    (info).bank = j;
                    (info).offset = ((((*((((&raw mut (a6xx_shader_blocks))) as *mut a6xx_shader_block)).wrapping_offset((i) as isize))).offset).wrapping_add(((((j).wrapping_mul(((*((((&raw mut (a6xx_shader_blocks))) as *mut a6xx_shader_block)).wrapping_offset((i) as isize))).sz))) as u64)));
                    kgsl_snapshot_add_section(device, (((4609 as i32)) as u16), snapshot, Some(a6xx_snapshot_shader_memory), (((((&raw mut (info))) as *mut a6xx_shader_block_info)) as *mut core::ffi::c_void));
                }
            }
        }
    }
}

// source line 770
unsafe extern "C" fn a650_snapshot_mempool(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut val: u32 = 0 as u32;
    kgsl_regread(device, (((2113 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    kgsl_regwrite(device, (((2113 as i32)) as u32), ((((((val) as u64)) | ((4 as u64)))) as u32));
    kgsl_snapshot_indexed_registers(device, snapshot, (((2318 as i32)) as u32), (((2319 as i32)) as u32), (0 as u32), (((8448 as i32)) as u32));
    kgsl_regwrite(device, (((2113 as i32)) as u32), val);
}

// source line 786
unsafe extern "C" fn a6xx_snapshot_mempool(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut pool_size: u32 = 0 as u32;
    let mut buf: *mut u8 = (*(snapshot)).ptr;
    kgsl_regread(device, (((2243 as i32)) as u32), (((&raw mut (pool_size))) as *mut u32));
    kgsl_regwrite(device, (((2243 as i32)) as u32), (0 as u32));
    kgsl_snapshot_indexed_registers(device, snapshot, (((2318 as i32)) as u32), (((2319 as i32)) as u32), (0 as u32), (((8448 as i32)) as u32));
    if ((buf) < ((*(snapshot)).ptr)) {
        let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        { let __old = buf; let __nv = __old.wrapping_offset(((24 as u64)) as isize); buf = __nv; __nv };
        data = (((buf) as *mut u32)).wrapping_offset(((8192 as i32)) as isize);
        (*(data)) = pool_size;
    }
    kgsl_regwrite(device, (((2243 as i32)) as u32), pool_size);
}

// source line 820
#[inline(always)]
unsafe extern "C" fn a6xx_read_dbgahb(mut device: *mut kgsl_device, mut regbase: u32, mut reg: u32) -> u32 {
    let mut read_reg: u32 = (((((((51200 as i32)) as u32)).wrapping_add(reg))).wrapping_sub({ let __a: u32 = regbase; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    let mut val: u32 = 0 as u32;
    kgsl_regread(device, read_reg, (((&raw mut (val))) as *mut u32));
    return val;
}

// source line 831
unsafe extern "C" fn a6xx_legacy_snapshot_cluster_dbgahb(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_mvc_regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_mvc_regs);
    let mut info: *mut a6xx_cluster_dbgahb_regs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_cluster_dbgahb_regs_info);
    let mut cur_cluster: *mut a6xx_cluster_dbgahb_registers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_cluster_dbgahb_registers);
    let mut read_sel: u32 = 0 as u32;
    let mut data_size: u32 = 0 as u32;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_out: {
        header = ((buf) as *mut kgsl_snapshot_mvc_regs);
        info = ((r#priv) as *mut a6xx_cluster_dbgahb_regs_info);
        cur_cluster = (*(info)).cluster;
        data_size = (0 as u32);
        data = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
        if (!((*(device)).snapshot_legacy)) {
            return (0 as u64);
        }
        if ((remain) < ((8u64))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_legacy_snapshot_cluster_dbgahb\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
                }
            }
            return (0 as u64);
        }
        { let __old = remain; let __nv = __old.wrapping_sub((8u64)); remain = __nv; __nv };
        core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut i32, (((*(info)).ctxt_id) as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut i32, (((*(cur_cluster)).id) as i32));
        read_sel = (((((((*(cur_cluster)).statetype).wrapping_add((((*(info)).ctxt_id).wrapping_mul((((2 as i32)) as u32)))))) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32));
        kgsl_regwrite(device, (((53248 as i32)) as u32), read_sel);
        {
            {
            }
            core::arch::asm!("dsb sy", options(nostack));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cur_cluster)).num_sets))) { break '__kf_loop_1; }
                start = (*((*(cur_cluster)).regs).wrapping_offset(((((2 as i32)).wrapping_mul(i))) as isize));
                end = (*((*(cur_cluster)).regs).wrapping_offset(((((((2 as i32)).wrapping_mul(i))).wrapping_add((1 as i32)))) as isize));
                if ((remain) < (((((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"a6xx_legacy_snapshot_cluster_dbgahb\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"MVC REGISTERS\0".as_ptr()) as *mut u8));
 };
                        }
                    }
                    break '__lbl_out;
                }
                { let __old = remain; let __nv = __old.wrapping_sub(((((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64)); remain = __nv; __nv };
                { let __old = data_size; let __nv = __old.wrapping_add(((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))); data_size = __nv; __nv };
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = ((start) | (((((-2147483648i128) as i32)) as u32)));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = end;
                {
                    j = ((start) as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) <= (end))) { break '__kf_loop_2; }
                        val = a6xx_read_dbgahb(device, (*(cur_cluster)).regbase, ((j) as u32));
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = val;
                    }
                }
            }
        }
    } // label: out
    return ((((data_size) as u64)).wrapping_add((8u64)));
    0 as u64
}

// source line 894
unsafe extern "C" fn a6xx_snapshot_cluster_dbgahb(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_mvc_regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_mvc_regs);
    let mut info: *mut a6xx_cluster_dbgahb_regs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_cluster_dbgahb_regs_info);
    let mut cluster: *mut a6xx_cluster_dbgahb_registers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_cluster_dbgahb_registers);
    let mut data_size: u32 = 0 as u32;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_out: {
        header = ((buf) as *mut kgsl_snapshot_mvc_regs);
        info = ((r#priv) as *mut a6xx_cluster_dbgahb_regs_info);
        cluster = (*(info)).cluster;
        data_size = (0 as u32);
        data = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
        if (!(crash_dump_valid)) {
            return a6xx_legacy_snapshot_cluster_dbgahb(device, buf, remain, ((info) as *mut core::ffi::c_void));
        }
        if ((remain) < ((8u64))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_cluster_dbgahb\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
                }
            }
            return (0 as u64);
        }
        { let __old = remain; let __nv = __old.wrapping_sub((8u64)); remain = __nv; __nv };
        core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut i32, (((*(info)).ctxt_id) as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut i32, (((*(cluster)).id) as i32));
        src = ((((((*(a6xx_crashdump_registers)).hostptr) as *mut u8).wrapping_offset(((if (core::ptr::read_unaligned(((&raw mut (*(header)).ctxt_id)) as *const i32)) != 0 { (*(cluster)).offset1 } else { (*(cluster)).offset0 })) as isize) as *mut core::ffi::c_void)) as *mut u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cluster)).num_sets))) { break '__kf_loop_1; }
                start = (*((*(cluster)).regs).wrapping_offset(((((2 as i32)).wrapping_mul(i))) as isize));
                end = (*((*(cluster)).regs).wrapping_offset(((((((2 as i32)).wrapping_mul(i))).wrapping_add((1 as i32)))) as isize));
                if ((remain) < (((((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"a6xx_snapshot_cluster_dbgahb\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"MVC REGISTERS\0".as_ptr()) as *mut u8));
 };
                        }
                    }
                    break '__lbl_out;
                }
                { let __old = remain; let __nv = __old.wrapping_sub(((((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64)); remain = __nv; __nv };
                { let __old = data_size; let __nv = __old.wrapping_add(((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))); data_size = __nv; __nv };
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = ((start) | (((((-2147483648i128) as i32)) as u32)));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = end;
                {
                    j = ((start) as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) <= (end))) { break '__kf_loop_2; }
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*({ let __old = src; let __nv = (__old).wrapping_offset(1); src = __nv; __old }));
                    }
                }
            }
        }
    } // label: out
    return ((((data_size) as u64)).wrapping_add((8u64)));
    0 as u64
}

// source line 949
unsafe extern "C" fn a6xx_legacy_snapshot_non_ctx_dbgahb(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_regs = ((buf) as *mut kgsl_snapshot_regs);
    let mut regs: *mut a6xx_non_ctx_dbgahb_registers = ((r#priv) as *mut a6xx_non_ctx_dbgahb_registers);
    let mut data: *mut u32 = (((buf).wrapping_offset(((4u64)) as isize)) as *mut u32);
    let mut count: i32 = (0 as i32);
    let mut read_sel: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if (!((*(device)).snapshot_legacy)) {
        return (0 as u64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(regs)).num_sets))) { break '__kf_loop_1; }
            let mut start: i32 = (((*((*(regs)).regs).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as i32);
            let mut end: i32 = (((*((*(regs)).regs).wrapping_offset((((((i).wrapping_mul((2 as i32)))).wrapping_add((1 as i32)))) as isize))) as i32);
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
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_legacy_snapshot_non_ctx_dbgahb\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut u32, ((count) as u32));
    read_sel = (((((*(regs)).statetype) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32));
    kgsl_regwrite(device, (((53248 as i32)) as u32), read_sel);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(regs)).num_sets))) { break '__kf_loop_2; }
            let mut start: u32 = (*((*(regs)).regs).wrapping_offset(((((2 as i32)).wrapping_mul(i))) as isize));
            let mut end: u32 = (*((*(regs)).regs).wrapping_offset(((((((2 as i32)).wrapping_mul(i))).wrapping_add((1 as i32)))) as isize));
            {
                j = ((start) as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) <= (end))) { break '__kf_loop_3; }
                    let mut val: u32 = a6xx_read_dbgahb(device, (*(regs)).regbase, ((j) as u32));
                    (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = ((j) as u32);
                    (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = val;
                }
            }
        }
    }
    return ((((((count).wrapping_mul((8 as i32)))) as u64)).wrapping_add((4u64)));
}

// source line 998
unsafe extern "C" fn a6xx_snapshot_non_ctx_dbgahb(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_regs);
    let mut regs: *mut a6xx_non_ctx_dbgahb_registers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_non_ctx_dbgahb_registers);
    let mut count: u32 = 0 as u32;
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_out: {
        header = ((buf) as *mut kgsl_snapshot_regs);
        regs = ((r#priv) as *mut a6xx_non_ctx_dbgahb_registers);
        count = (0 as u32);
        data = (((buf).wrapping_offset(((4u64)) as isize)) as *mut u32);
        if (!(crash_dump_valid)) {
            return a6xx_legacy_snapshot_non_ctx_dbgahb(device, buf, remain, ((regs) as *mut core::ffi::c_void));
        }
        if ((remain) < ((4u64))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_non_ctx_dbgahb\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
                }
            }
            return (0 as u64);
        }
        { let __old = remain; let __nv = __old.wrapping_sub((4u64)); remain = __nv; __nv };
        src = ((((((*(a6xx_crashdump_registers)).hostptr) as *mut u8).wrapping_offset(((*(regs)).offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(regs)).num_sets))) { break '__kf_loop_1; }
                start = (*((*(regs)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(i))) as isize));
                end = (*((*(regs)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize));
                if ((remain) < (((((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u64))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"a6xx_snapshot_non_ctx_dbgahb\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"REGISTERS\0".as_ptr()) as *mut u8));
 };
                        }
                    }
                    break '__lbl_out;
                }
                { let __old = remain; let __nv = __old.wrapping_sub(((((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32)))) as u64)); remain = __nv; __nv };
                {
                    k = start;
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old } }; }
                        if !(((k) <= (end))) { break '__kf_loop_2; }
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = k;
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*({ let __old = src; let __nv = (__old).wrapping_offset(1); src = __nv; __old }));
                    }
                }
            }
        }
    } // label: out
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut u32, count);
    return ((((((count).wrapping_mul((((8 as i32)) as u32)))) as u64)).wrapping_add((4u64)));
    0 as u64
}

// source line 1049
unsafe extern "C" fn a6xx_snapshot_dbgahb_regs(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((13 as u64)))) { break '__kf_loop_1; }
            let mut cluster: *mut a6xx_cluster_dbgahb_registers = (((((((&raw mut (a6xx_dbgahb_ctx_clusters))) as *mut a6xx_cluster_dbgahb_registers)).wrapping_offset((i) as isize))) as *mut a6xx_cluster_dbgahb_registers);
            let mut info: a6xx_cluster_dbgahb_regs_info = core::mem::zeroed::<a6xx_cluster_dbgahb_regs_info>();
            (info).cluster = cluster;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                    (info).ctxt_id = ((j) as u32);
                    kgsl_snapshot_add_section(device, (((5377 as i32)) as u16), snapshot, Some(a6xx_snapshot_cluster_dbgahb), (((((&raw mut (info))) as *mut a6xx_cluster_dbgahb_regs_info)) as *mut core::ffi::c_void));
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_3; }
            kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(a6xx_snapshot_non_ctx_dbgahb), (((((((((&raw mut (a6xx_non_ctx_dbgahb))) as *mut a6xx_non_ctx_dbgahb_registers)).wrapping_offset((i) as isize))) as *mut a6xx_non_ctx_dbgahb_registers)) as *mut core::ffi::c_void));
        }
    }
}

// source line 1076
unsafe extern "C" fn a6xx_legacy_snapshot_mvc(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_mvc_regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_mvc_regs);
    let mut info: *mut a6xx_cluster_regs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_cluster_regs_info);
    let mut cur_cluster: *mut a6xx_cluster_registers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_cluster_registers);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ctxt: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut aperture_cntl: u32 = 0 as u32;
    let mut data_size: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_out: {
        header = ((buf) as *mut kgsl_snapshot_mvc_regs);
        info = ((r#priv) as *mut a6xx_cluster_regs_info);
        cur_cluster = (*(info)).cluster;
        data = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
        ctxt = (*(info)).ctxt_id;
        aperture_cntl = (0 as u32);
        data_size = (0 as u32);
        if ((remain) < ((8u64))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_legacy_snapshot_mvc\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"MVC REGISTERS\0".as_ptr()) as *mut u8));
 };
                }
            }
            return (0 as u64);
        }
        { let __old = remain; let __nv = __old.wrapping_sub((8u64)); remain = __nv; __nv };
        core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut i32, (((*(info)).ctxt_id) as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut i32, (((*(cur_cluster)).id) as i32));
        aperture_cntl = (((((((((*(cur_cluster)).id) & ((((7 as i32)) as u32)))) << (((8 as i32)) as u32))) | (((ctxt) << (((4 as i32)) as u32))))) | (ctxt));
        kgsl_regwrite(device, (((2560 as i32)) as u32), aperture_cntl);
        if !((*(cur_cluster)).sel).is_null() {
            kgsl_regwrite(device, (*((*(cur_cluster)).sel)).host_reg, (*((*(cur_cluster)).sel)).val);
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(cur_cluster)).num_sets))) { break '__kf_loop_1; }
                start = (*((*(cur_cluster)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(i))) as isize));
                end = (*((*(cur_cluster)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(i))).wrapping_add((((1 as i32)) as u32)))) as isize));
                if ((remain) < (((((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"a6xx_legacy_snapshot_mvc\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"MVC REGISTERS\0".as_ptr()) as *mut u8));
 };
                        }
                    }
                    break '__lbl_out;
                }
                { let __old = remain; let __nv = __old.wrapping_sub(((((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64)); remain = __nv; __nv };
                { let __old = data_size; let __nv = __old.wrapping_add(((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))); data_size = __nv; __nv };
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = ((start) | (((((-2147483648i128) as i32)) as u32)));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = end;
                {
                    j = start;
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) <= (end))) { break '__kf_loop_2; }
                        kgsl_regread(device, j, (((&raw mut (val))) as *mut u32));
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = val;
                    }
                }
            }
        }
    } // label: out
    return ((((data_size) as u64)).wrapping_add((8u64)));
    0 as u64
}

// source line 1135
unsafe extern "C" fn a6xx_snapshot_mvc(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_mvc_regs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_snapshot_mvc_regs);
    let mut info: *mut a6xx_cluster_regs_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_cluster_regs_info);
    let mut cluster: *mut a6xx_cluster_registers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_cluster_registers);
    let mut data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    let mut data_size: u64 = 0 as u64;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_out: {
        header = ((buf) as *mut kgsl_snapshot_mvc_regs);
        info = ((r#priv) as *mut a6xx_cluster_regs_info);
        cluster = (*(info)).cluster;
        data = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
        data_size = (0 as u64);
        if (!(crash_dump_valid)) {
            return a6xx_legacy_snapshot_mvc(device, buf, remain, ((info) as *mut core::ffi::c_void));
        }
        if ((remain) < ((8u64))) {
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_mvc\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"MVC REGISTERS\0".as_ptr()) as *mut u8));
 };
                }
            }
            return (0 as u64);
        }
        { let __old = remain; let __nv = __old.wrapping_sub((8u64)); remain = __nv; __nv };
        core::ptr::write_unaligned(((&raw mut (*(header)).ctxt_id)) as *mut i32, (((*(info)).ctxt_id) as i32));
        core::ptr::write_unaligned(((&raw mut (*(header)).cluster_id)) as *mut i32, (((*(cluster)).id) as i32));
        src = ((((((*(a6xx_crashdump_registers)).hostptr) as *mut u8).wrapping_offset(((if (core::ptr::read_unaligned(((&raw mut (*(header)).ctxt_id)) as *const i32)) != 0 { (*(cluster)).offset1 } else { (*(cluster)).offset0 })) as isize) as *mut core::ffi::c_void)) as *mut u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cluster)).num_sets))) { break '__kf_loop_1; }
                start = (*((*(cluster)).regs).wrapping_offset(((((2 as i32)).wrapping_mul(i))) as isize));
                end = (*((*(cluster)).regs).wrapping_offset(((((((2 as i32)).wrapping_mul(i))).wrapping_add((1 as i32)))) as isize));
                if ((remain) < (((((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"a6xx_snapshot_mvc\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"MVC REGISTERS\0".as_ptr()) as *mut u8));
 };
                        }
                    }
                    break '__lbl_out;
                }
                { let __old = remain; let __nv = __old.wrapping_sub(((((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64)); remain = __nv; __nv };
                { let __old = data_size; let __nv = __old.wrapping_add(((((((((end).wrapping_sub(start))).wrapping_add((((3 as i32)) as u32)))).wrapping_mul((((4 as i32)) as u32)))) as u64)); data_size = __nv; __nv };
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = ((start) | (((((-2147483648i128) as i32)) as u32)));
                (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = end;
                {
                    j = ((start) as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) <= (end))) { break '__kf_loop_2; }
                        (*({ let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old })) = (*({ let __old = src; let __nv = (__old).wrapping_offset(1); src = __nv; __old }));
                    }
                }
            }
        }
    } // label: out
    return ((data_size).wrapping_add((8u64)));
    0 as u64
}

// source line 1188
unsafe extern "C" fn a6xx_snapshot_mvc_regs(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut info: a6xx_cluster_regs_info = core::mem::zeroed::<a6xx_cluster_regs_info>();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_1; }
            let mut cluster: *mut a6xx_cluster_registers = (((((((&raw mut (a6xx_clusters))) as *mut a6xx_cluster_registers)).wrapping_offset((i) as isize))) as *mut a6xx_cluster_registers);
            if (((!((adreno_is_a660({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })) != 0))) && ((((*(cluster)).regs) == ((((&raw const (a660_fe_cluster))) as *const u32))))) {
                continue '__kf_loop_1;
            }
            (info).cluster = cluster;
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                    (info).ctxt_id = ((j) as u32);
                    kgsl_snapshot_add_section(device, (((5377 as i32)) as u16), snapshot, Some(a6xx_snapshot_mvc), (((((&raw mut (info))) as *mut a6xx_cluster_regs_info)) as *mut core::ffi::c_void));
                }
            }
        }
    }
}

// source line 1214
unsafe extern "C" fn a6xx_dbgc_debug_bus_read(mut device: *mut kgsl_device, mut block_id: u32, mut index: u32, mut val: *mut u32) {
    let mut reg: u32 = ((((block_id) << (((8 as i32)) as u32))) | (index));
    kgsl_regwrite(device, (((1536 as i32)) as u32), reg);
    kgsl_regwrite(device, (((1537 as i32)) as u32), reg);
    kgsl_regwrite(device, (((1538 as i32)) as u32), reg);
    kgsl_regwrite(device, (((1539 as i32)) as u32), reg);
    udelay((((1 as i32)) as u64));
    kgsl_regread(device, (((1584 as i32)) as u32), val);
    { let __old = val; let __nv = (__old).wrapping_offset(1); val = __nv; __old };
    kgsl_regread(device, (((1583 as i32)) as u32), val);
}

// source line 1239
unsafe extern "C" fn a6xx_snapshot_dbgc_debugbus_block(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut header: *mut kgsl_snapshot_debugbus = ((buf) as *mut kgsl_snapshot_debugbus);
    let mut block: *mut adreno_debugbus_block = ((r#priv) as *mut adreno_debugbus_block);
    let mut i: i32 = 0 as i32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut dwords: u32 = 0 as u32;
    let mut block_id: u32 = 0 as u32;
    let mut size: u64 = 0 as u64;
    dwords = (*(block)).dwords;
    size = ((((((((dwords) as u64)).wrapping_mul((4u64)))).wrapping_mul((((2 as i32)) as u64)))).wrapping_add((8u64)));
    if ((remain) < (size)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_dbgc_debugbus_block\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"DEBUGBUS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (((*(block)).block_id) as i32));
    if (((((*(block)).block_id) == ((((3 as i32)) as u32)))) && ((!((adreno_is_a630(adreno_dev)) != 0)))) {
        core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (26 as i32));
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, ((((dwords).wrapping_mul((((2 as i32)) as u32)))) as i32));
    block_id = (*(block)).block_id;
    if (((((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0))) && (((block_id) == ((((24 as i32)) as u32))))) {
        block_id = (((19 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (dwords))) { break '__kf_loop_1; }
            a6xx_dbgc_debug_bus_read(device, block_id, ((i) as u32), ((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as *mut u32));
        }
    }
    return size;
}

// source line 1280
unsafe extern "C" fn a6xx_snapshot_vbif_debugbus_block(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_debugbus = ((buf) as *mut kgsl_snapshot_debugbus);
    let mut block: *mut adreno_debugbus_block = ((r#priv) as *mut adreno_debugbus_block);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut dwords: u32 = (((170 as i32)) as u32);
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut size: u64 = 0 as u64;
    let mut reg_clk: u32 = 0 as u32;
    size = ((((((dwords) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64)));
    if ((remain) < (size)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_vbif_debugbus_block\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"DEBUGBUS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (((*(block)).block_id) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, ((dwords) as i32));
    kgsl_regread(device, (((12289 as i32)) as u32), (((&raw mut (reg_clk))) as *mut u32));
    kgsl_regwrite(device, (((12289 as i32)) as u32), ((reg_clk) | ((((2 as i32)) as u32))));
    kgsl_regwrite(device, (((12421 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((12420 as i32)) as u32), (((1 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            kgsl_regwrite(device, (((12423 as i32)) as u32), (((((1 as i32)) << ((((i).wrapping_add((16 as i32)))) as u32))) as u32));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((16 as i32)))) { break '__kf_loop_2; }
                    kgsl_regwrite(device, (((12424 as i32)) as u32), ((((j) & ((511 as i32)))) as u32));
                    kgsl_regread(device, (((12428 as i32)) as u32), data);
                    { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old };
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_3; }
            kgsl_regwrite(device, (((12423 as i32)) as u32), (((((1 as i32)) << ((i) as u32))) as u32));
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((18 as i32)))) { break '__kf_loop_4; }
                    kgsl_regwrite(device, (((12424 as i32)) as u32), ((((j) & ((511 as i32)))) as u32));
                    kgsl_regread(device, (((12428 as i32)) as u32), data);
                    { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old };
                }
            }
        }
    }
    kgsl_regwrite(device, (((12423 as i32)) as u32), (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_5; }
            kgsl_regwrite(device, (((12421 as i32)) as u32), (((((1 as i32)) << ((i) as u32))) as u32));
            {
                j = (0 as i32);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((12 as i32)))) { break '__kf_loop_6; }
                    kgsl_regwrite(device, (((12422 as i32)) as u32), ((((j) & ((15 as i32)))) as u32));
                    kgsl_regread(device, (((12428 as i32)) as u32), data);
                    { let __old = data; let __nv = (__old).wrapping_offset(1); data = __nv; __old };
                }
            }
        }
    }
    kgsl_regwrite(device, (((12289 as i32)) as u32), reg_clk);
    return size;
}

// source line 1363
unsafe extern "C" fn a6xx_cx_debug_bus_read(mut device: *mut kgsl_device, mut block_id: u32, mut index: u32, mut val: *mut u32) {
    let mut reg: u32 = ((((block_id) << (((8 as i32)) as u32))) | (index));
    kgsl_regwrite(device, (((99328 as i32)) as u32), reg);
    kgsl_regwrite(device, (((99329 as i32)) as u32), reg);
    kgsl_regwrite(device, (((99330 as i32)) as u32), reg);
    kgsl_regwrite(device, (((99331 as i32)) as u32), reg);
    udelay((((1 as i32)) as u64));
    kgsl_regread(device, (((99376 as i32)) as u32), val);
    { let __old = val; let __nv = (__old).wrapping_offset(1); val = __nv; __old };
    kgsl_regread(device, (((99375 as i32)) as u32), val);
}

// source line 1391
unsafe extern "C" fn a6xx_snapshot_cx_dbgc_debugbus_block(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_debugbus = ((buf) as *mut kgsl_snapshot_debugbus);
    let mut block: *mut adreno_debugbus_block = ((r#priv) as *mut adreno_debugbus_block);
    let mut i: i32 = 0 as i32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut dwords: u32 = 0 as u32;
    let mut size: u64 = 0 as u64;
    dwords = (*(block)).dwords;
    size = ((((((((dwords) as u64)).wrapping_mul((4u64)))).wrapping_mul((((2 as i32)) as u64)))).wrapping_add((8u64)));
    if ((remain) < (size)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_cx_dbgc_debugbus_block\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"DEBUGBUS\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).id)) as *mut i32, (((*(block)).block_id) as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).count)) as *mut i32, ((((dwords).wrapping_mul((((2 as i32)) as u32)))) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (dwords))) { break '__kf_loop_1; }
            a6xx_cx_debug_bus_read(device, (*(block)).block_id, ((i) as u32), ((((data).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize))) as *mut u32));
        }
    }
    return size;
}

// source line 1423
unsafe extern "C" fn a6xx_snapshot_debugbus(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut i: i32 = 0 as i32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_regwrite(device, (((1540 as i32)) as u32), ((((-268435456i128) as i32)) as u32));
    kgsl_regwrite(device, (((1541 as i32)) as u32), (((251658240 as i32)) as u32));
    kgsl_regwrite(device, (((1544 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1545 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1546 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1547 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1552 as i32)) as u32), (((1985229328 as i32)) as u32));
    kgsl_regwrite(device, (((1553 as i32)) as u32), ((((-19088744i128) as i32)) as u32));
    kgsl_regwrite(device, (((1548 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1549 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1550 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((1551 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99332 as i32)) as u32), ((((-268435456i128) as i32)) as u32));
    kgsl_regwrite(device, (((99333 as i32)) as u32), (((251658240 as i32)) as u32));
    kgsl_regwrite(device, (((99336 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99337 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99338 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99339 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99344 as i32)) as u32), (((1985229328 as i32)) as u32));
    kgsl_regwrite(device, (((99345 as i32)) as u32), ((((-19088744i128) as i32)) as u32));
    kgsl_regwrite(device, (((99340 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99341 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99342 as i32)) as u32), (0 as u32));
    kgsl_regwrite(device, (((99343 as i32)) as u32), (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((39 as u64)))) { break '__kf_loop_1; }
            kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(a6xx_snapshot_dbgc_debugbus_block), (((((((((&raw const (a6xx_dbgc_debugbus_blocks))) as *const adreno_debugbus_block)).wrapping_offset((i) as isize))) as *const adreno_debugbus_block)) as *mut core::ffi::c_void));
        }
    }
    if (adreno_is_a650_family(adreno_dev)) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((13 as u64)))) { break '__kf_loop_2; }
                kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(a6xx_snapshot_dbgc_debugbus_block), (((((((((&raw const (a650_dbgc_debugbus_blocks))) as *const adreno_debugbus_block)).wrapping_offset((i) as isize))) as *const adreno_debugbus_block)) as *mut core::ffi::c_void));
            }
        }
    }
    if (!((adreno_is_a630(adreno_dev)) != 0)) {
        kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(a6xx_snapshot_dbgc_debugbus_block), (((((&raw const (a6xx_vbif_debugbus_blocks))) as *const adreno_debugbus_block)) as *mut core::ffi::c_void));
    } else {
        kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(a6xx_snapshot_vbif_debugbus_block), (((((&raw const (a6xx_vbif_debugbus_blocks))) as *const adreno_debugbus_block)) as *mut core::ffi::c_void));
    }
    if kgsl_regmap_valid_offset((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (((99328 as i32)) as u32)) {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_3; }
                kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(a6xx_snapshot_cx_dbgc_debugbus_block), (((((((((&raw const (a6xx_cx_dbgc_debugbus_blocks))) as *const adreno_debugbus_block)).wrapping_offset((i) as isize))) as *const adreno_debugbus_block)) as *mut core::ffi::c_void));
            }
        }
        if (!((adreno_is_a630(adreno_dev)) != 0)) {
            kgsl_snapshot_add_section(device, (((2561 as i32)) as u16), snapshot, Some(a6xx_snapshot_cx_dbgc_debugbus_block), (((((&raw const (a6xx_vbif_debugbus_blocks))) as *const adreno_debugbus_block)) as *mut core::ffi::c_void));
        }
    }
}

// source line 1557
unsafe extern "C" fn _a6xx_do_crashdump(mut device: *mut kgsl_device) {
    let mut val: u32 = (0 as u32);
    let mut timeout: i64 = 0 as i64;
    crash_dump_valid = ((0 as i32)) != 0;
    if (!((*(device)).snapshot_crashdumper)) {
        return;
    }
    if (((((IS_ERR_OR_NULL(((a6xx_capturescript) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL(((a6xx_crashdump_registers) as *const core::ffi::c_void))) as i32)) != 0)) {
        return;
    }
    if adreno_smmu_is_stalled({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) }) {
        return;
    }
    if (!(((((*((*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).gpucore)).features) & ((2048 as u64)))) != 0)) {
        kgsl_regwrite(device, (((2112 as i32)) as u32), (((1 as i32)) as u32));
    }
    kgsl_regwrite(device, (((2304 as i32)) as u32), (((((*(a6xx_capturescript)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2305 as i32)) as u32), (((((((*(a6xx_capturescript)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    kgsl_regwrite(device, (((2306 as i32)) as u32), (((1 as i32)) as u32));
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
            if (((*(a6xx_cd_reg_end))) != ((2863311530 as u32))) {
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
    kgsl_regread(device, (((2307 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    if (!(((((*((*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).gpucore)).features) & ((2048 as u64)))) != 0)) {
        kgsl_regwrite(device, (((2112 as i32)) as u32), (0 as u32));
    }
    if (!((((val) & ((((2 as i32)) as u32)))) != 0)) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Crash dump timed out: 0x%X\n\0".as_ptr()) as *const u8), val);
 };
        return;
    }
    crash_dump_valid = ((1 as i32)) != 0;
}

// source line 1617
unsafe extern "C" fn a6xx_snapshot_cp_roq(mut device: *mut kgsl_device, mut buf: *mut u8, mut remain: u64, mut r#priv: *mut core::ffi::c_void) -> u64 {
    let mut header: *mut kgsl_snapshot_debug = ((buf) as *mut kgsl_snapshot_debug);
    let mut size: u32 = 0 as u32;
    let mut data: *mut u32 = (((buf).wrapping_offset(((8u64)) as isize)) as *mut u32);
    let mut i: i32 = 0 as i32;
    kgsl_regread(device, (((2242 as i32)) as u32), (((&raw mut (size))) as *mut u32));
    { let __old = size; let __nv = (__old >> (((14 as i32)) as u32)); size = __nv; __nv };
    if ((remain) < (((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64))))) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_snapshot_cp_roq\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"snapshot: not enough snapshot memory for section %s\n\0".as_ptr()) as *const u8), ((b"CP ROQ DEBUG\0".as_ptr()) as *mut u8));
 };
            }
        }
        return (0 as u64);
    }
    core::ptr::write_unaligned(((&raw mut (*(header)).r#type)) as *mut i32, (10 as i32));
    core::ptr::write_unaligned(((&raw mut (*(header)).size)) as *mut i32, ((size) as i32));
    kgsl_regwrite(device, (((2316 as i32)) as u32), (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            kgsl_regread(device, (((2317 as i32)) as u32), ((((data).wrapping_offset((i) as isize))) as *mut u32));
        }
    }
    return ((((((size) as u64)).wrapping_mul((4u64)))).wrapping_add((8u64)));
}

// source line 1642
#[inline(always)]
unsafe extern "C" fn a6xx_has_gbif_reinit(mut adreno_dev: *mut adreno_device) -> bool {
    return (!((((((adreno_is_a630(adreno_dev)) != 0) || ((adreno_is_a615_family(adreno_dev)) != 0))) || ((adreno_is_a640_family(adreno_dev)) != 0))));
}

// source line 1661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_snapshot(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut sptprac_on: bool = false;
    let mut i: u32 = 0 as u32;
    let mut hi: u32 = 0 as u32;
    let mut lo: u32 = 0 as u32;
    a6xx_snapshot_debugbus(adreno_dev, snapshot);
    if (((adreno_is_a650_family(adreno_dev)) != 0) && ((((kgsl_regmap_valid_offset((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), (*((((&raw const (a650_isense_registers))) as *const u32)).wrapping_offset(((0 as i32)) as isize)))) as i32)) != 0)) {
        let mut r: kgsl_snapshot_registers = core::mem::zeroed::<kgsl_snapshot_registers>();
        (r).regs = (((&raw const (a650_isense_registers))) as *const u32);
        (r).count = (((31 as u64)) as u32);
        kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(kgsl_snapshot_dump_registers), (((((&raw mut (r))) as *mut kgsl_snapshot_registers)) as *mut core::ffi::c_void));
    }
    if (!(gmu_core_isenabled(device))) {
        if (adreno_is_a619_holi(adreno_dev)) != 0 {
            adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_holi_gmu_wrapper_registers))) as *const u32), (((7 as u64)) as u32));
        } else {
            adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_gmu_wrapper_registers))) as *const u32), (((6 as u64)) as u32));
        }
    }
    sptprac_on = a6xx_gmu_sptprac_is_on(adreno_dev);
    if (!(adreno_gx_is_on(adreno_dev))) {
        return;
    }
    kgsl_regread(device, (((2344 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
    kgsl_regread(device, (((2345 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    (*(snapshot)).ib1base = ((((((hi) as u64)) << (((32 as i32)) as u32))) | (((lo) as u64)));
    kgsl_regread(device, (((2347 as i32)) as u32), (((&raw mut (lo))) as *mut u32));
    kgsl_regread(device, (((2348 as i32)) as u32), (((&raw mut (hi))) as *mut u32));
    (*(snapshot)).ib2base = ((((((hi) as u64)) << (((32 as i32)) as u32))) | (((lo) as u64)));
    kgsl_regread(device, (((2346 as i32)) as u32), (((&raw mut (*(snapshot)).ib1size)) as *mut u32));
    kgsl_regread(device, (((2349 as i32)) as u32), (((&raw mut (*(snapshot)).ib2size)) as *mut u32));
    if (adreno_is_a660(adreno_dev)) != 0 {
        kgsl_regwrite(device, (((1333 as i32)) as u32), (((1 as i32)) as u32));
    }
    kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(a6xx_snapshot_pre_crashdump_regs), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (adreno_is_a630(adreno_dev)) != 0 {
        adreno_snapshot_registers(device, snapshot, (((((((&raw const (a6xx_vbif_registers))) as *const u32)) as *mut u32)) as *const u32), (((42 as u64)) as u32));
    } else {
        if a6xx_has_gbif_reinit(adreno_dev) {
            adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_gbif_reinit_registers))) as *const u32), (((6 as u64)) as u32));
        } else {
            adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_gbif_registers))) as *const u32), (((4 as u64)) as u32));
        }
    }
    if sptprac_on {
        _a6xx_do_crashdump(device);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if (((!((adreno_is_a660(adreno_dev)) != 0))) && (((((*((((&raw mut (a6xx_reg_list))) as *mut reg_list)).wrapping_offset((i) as isize))).regs) == ((((&raw const (a660_registers))) as *const u32))))) {
                continue '__kf_loop_1;
            }
            kgsl_snapshot_add_section(device, (((513 as i32)) as u16), snapshot, Some(a6xx_snapshot_registers), (((((((((&raw mut (a6xx_reg_list))) as *mut reg_list)).wrapping_offset((i) as isize))) as *mut reg_list)) as *mut core::ffi::c_void));
        }
    }
    kgsl_snapshot_indexed_registers(device, snapshot, (((2312 as i32)) as u32), (((2313 as i32)) as u32), (0 as u32), (((51 as i32)) as u32));
    kgsl_snapshot_indexed_registers(device, snapshot, (((2314 as i32)) as u32), (((2315 as i32)) as u32), (0 as u32), (((256 as i32)) as u32));
    kgsl_snapshot_indexed_registers(device, snapshot, (((2320 as i32)) as u32), (((2321 as i32)) as u32), (0 as u32), (((32768 as i32)) as u32));
    if (adreno_is_a660(adreno_dev)) != 0 {
        let mut roq_size: u32 = 0 as u32;
        kgsl_snapshot_indexed_registers(device, snapshot, (((2857 as i32)) as u32), (((2858 as i32)) as u32), (0 as u32), (((51 as i32)) as u32));
        kgsl_snapshot_indexed_registers(device, snapshot, (((2826 as i32)) as u32), (((2827 as i32)) as u32), (0 as u32), (((256 as i32)) as u32));
        kgsl_snapshot_indexed_registers(device, snapshot, (((2855 as i32)) as u32), (((2856 as i32)) as u32), (0 as u32), (((32768 as i32)) as u32));
        kgsl_regread(device, (((2867 as i32)) as u32), (((&raw mut (roq_size))) as *mut u32));
        roq_size = ((roq_size) >> (((14 as i32)) as u32));
        kgsl_snapshot_indexed_registers(device, snapshot, (((2828 as i32)) as u32), (((2869 as i32)) as u32), (0 as u32), roq_size);
        kgsl_snapshot_indexed_registers(device, snapshot, (((2880 as i32)) as u32), (((2870 as i32)) as u32), (0 as u32), (((64 as i32)) as u32));
    }
    kgsl_snapshot_add_section(device, (((2305 as i32)) as u16), snapshot, Some(a6xx_snapshot_cp_roq), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (adreno_is_a650_family(adreno_dev)) != 0 {
        a650_snapshot_mempool(device, snapshot);
    } else {
        a6xx_snapshot_mempool(device, snapshot);
    }
    if sptprac_on {
        a6xx_snapshot_mvc_regs(device, snapshot);
        a6xx_snapshot_dbgahb_regs(device, snapshot);
        a6xx_snapshot_shader(device, snapshot);
        if (!(adreno_smmu_is_stalled(adreno_dev))) {
            memset((*(a6xx_crashdump_registers)).hostptr, (170 as i32), (*(a6xx_crashdump_registers)).size);
        }
    }
    if (adreno_is_a660(adreno_dev)) != 0 {
        let mut val: u32 = 0 as u32;
        kgsl_regread(device, (((1333 as i32)) as u32), (((&raw mut (val))) as *mut u32));
        if (!((val) != 0)) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Interface signals may have changed during snapshot\n\0".as_ptr()) as *const u8));
 };
        }
        kgsl_regwrite(device, (((1333 as i32)) as u32), (0 as u32));
    }
    adreno_snapshot_preemption_record(device, snapshot);
}

// source line 1836
unsafe extern "C" fn _a6xx_crashdump_init_mvc(mut adreno_dev: *mut adreno_device, mut ptr: *mut u64, mut offset: *mut u64) -> i32 {
    let mut qwords: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_1; }
            let mut cluster: *mut a6xx_cluster_registers = (((((((&raw mut (a6xx_clusters))) as *mut a6xx_cluster_registers)).wrapping_offset((i) as isize))) as *mut a6xx_cluster_registers);
            if (((!((adreno_is_a660(adreno_dev)) != 0))) && ((((*(cluster)).regs) == ((((&raw const (a660_fe_cluster))) as *const u32))))) {
                continue '__kf_loop_1;
            }
            if (((adreno_is_a650_family(adreno_dev)) != 0) && ((((*(cluster)).regs) == ((((&raw const (a6xx_vpc_ps_cluster))) as *const u32))))) {
                (*(cluster)).id = (((6 as i32)) as u32);
            }
            if !((*(cluster)).sel).is_null() {
                (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((*((*(cluster)).sel)).val) as u64);
                (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((((((*((*(cluster)).sel)).cd_reg) as u64)) << (((44 as i32)) as u32))) | ((((2097152 as i32)) as u64)))) | ((((1 as i32)) as u64)));
            }
            (*(cluster)).offset0 = (((*(offset))) as u32);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    if ((j) == ((((1 as i32)) as u32))) {
                        (*(cluster)).offset1 = (((*(offset))) as u32);
                    }
                    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((((((*(cluster)).id) << (((8 as i32)) as u32))) | (((j) << (((4 as i32)) as u32))))) | (j))) as u64);
                    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (45088772833935361 as u64);
                    {
                        k = (0 as u32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < ((*(cluster)).num_sets))) { break '__kf_loop_3; }
                            count = (((((*((*(cluster)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(k))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((*(cluster)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(k))) as isize))))).wrapping_add((((1 as i32)) as u32)));
                            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((*(a6xx_crashdump_registers)).gpuaddr).wrapping_add((*(offset))));
                            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((((*((*(cluster)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(k))) as isize))) as u64)) << (((44 as i32)) as u32))) | (((count) as u64)));
                            { let __lp = (offset) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((count) as u64)).wrapping_mul((4u64)))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        }
    }
    return qwords;
}

// source line 1889
unsafe extern "C" fn _a6xx_crashdump_init_shader(mut block: *mut a6xx_shader_block, mut ptr: *mut u64, mut offset: *mut u64) -> i32 {
    let mut qwords: i32 = (0 as i32);
    let mut j: u32 = 0 as u32;
    {
        j = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((((*(block)).statetype) << (((8 as i32)) as u32))) | (j))) as u64);
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (936748722495160321 as u64);
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((*(a6xx_crashdump_registers)).gpuaddr).wrapping_add((*(offset))));
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((900719925474099200 as u64)) | ((((*(block)).sz) as u64)));
            if ((j) == ((0 as u32))) {
                (*(block)).offset = (*(offset));
            }
            { let __lp = (offset) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((((*(block)).sz) as u64)).wrapping_mul((4u64)))); *__lp = __nv; __nv };
        }
    }
    return qwords;
}

// source line 1919
unsafe extern "C" fn _a6xx_crashdump_init_ctx_dbgahb(mut ptr: *mut u64, mut offset: *mut u64) -> i32 {
    let mut qwords: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((13 as u64)))) { break '__kf_loop_1; }
            let mut cluster: *mut a6xx_cluster_dbgahb_registers = (((((((&raw mut (a6xx_dbgahb_ctx_clusters))) as *mut a6xx_cluster_dbgahb_registers)).wrapping_offset((i) as isize))) as *mut a6xx_cluster_dbgahb_registers);
            (*(cluster)).offset0 = (((*(offset))) as u32);
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    if ((j) == ((((1 as i32)) as u32))) {
                        (*(cluster)).offset1 = (((*(offset))) as u32);
                    }
                    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((((((*(cluster)).statetype).wrapping_add(((j).wrapping_mul((((2 as i32)) as u32)))))) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32))) as u64);
                    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (936748722495160321 as u64);
                    {
                        k = (0 as u32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < ((*(cluster)).num_sets))) { break '__kf_loop_3; }
                            let mut start: u32 = (*((*(cluster)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(k))) as isize));
                            count = (((((*((*(cluster)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(k))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((*(cluster)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(k))) as isize))))).wrapping_add((((1 as i32)) as u32)));
                            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((*(a6xx_crashdump_registers)).gpuaddr).wrapping_add((*(offset))));
                            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((((((((((51200 as i32)) as u32)).wrapping_add(start))).wrapping_sub({ let __a: u32 = (*(cluster)).regbase; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u64)) << (((44 as i32)) as u32))) | (((count) as u64)));
                            { let __lp = (offset) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((count) as u64)).wrapping_mul((4u64)))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        }
    }
    return qwords;
}

// source line 1960
unsafe extern "C" fn _a6xx_crashdump_init_non_ctx_dbgahb(mut ptr: *mut u64, mut offset: *mut u64) -> i32 {
    let mut qwords: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_1; }
            let mut regs: *mut a6xx_non_ctx_dbgahb_registers = (((((((&raw mut (a6xx_non_ctx_dbgahb))) as *mut a6xx_non_ctx_dbgahb_registers)).wrapping_offset((i) as isize))) as *mut a6xx_non_ctx_dbgahb_registers);
            (*(regs)).offset = (((*(offset))) as u32);
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((((*(regs)).statetype) & ((((255 as i32)) as u32)))) << (((8 as i32)) as u32))) as u64);
            (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (936748722495160321 as u64);
            {
                k = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((k) < ((*(regs)).num_sets))) { break '__kf_loop_2; }
                    let mut start: u32 = (*((*(regs)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(k))) as isize));
                    count = (((((*((*(regs)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(k))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((*(regs)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(k))) as isize))))).wrapping_add((((1 as i32)) as u32)));
                    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((*(a6xx_crashdump_registers)).gpuaddr).wrapping_add((*(offset))));
                    (*(ptr).wrapping_offset(({ let __old = qwords; let __nv = (__old).wrapping_add(1); qwords = __nv; __old }) as isize)) = (((((((((((((51200 as i32)) as u32)).wrapping_add(start))).wrapping_sub({ let __a: u32 = (*(regs)).regbase; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u64)) << (((44 as i32)) as u32))) | (((count) as u64)));
                    { let __lp = (offset) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((((count) as u64)).wrapping_mul((4u64)))); *__lp = __nv; __nv };
                }
            }
        }
    }
    return qwords;
}

// source line 1994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_crashdump_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut script_size: u32 = (0 as u32);
    let mut data_size: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut k: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut ptr: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut offset: u64 = (0 as u64);
    if (((!(IS_ERR_OR_NULL(((a6xx_capturescript) as *const core::ffi::c_void))))) && ((!(IS_ERR_OR_NULL(((a6xx_crashdump_registers) as *const core::ffi::c_void)))))) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            let mut regs: *mut reg_list = (((((((&raw mut (a6xx_reg_list))) as *mut reg_list)).wrapping_offset((i) as isize))) as *mut reg_list);
            if (((!((adreno_is_a660(adreno_dev)) != 0))) && ((((*(regs)).regs) == ((((&raw const (a660_registers))) as *const u32))))) {
                continue '__kf_loop_1;
            }
            if !((*(regs)).sel).is_null() {
                { let __old = script_size; let __nv = __old.wrapping_add((((16 as i32)) as u32)); script_size = __nv; __nv };
            }
            { let __old = script_size; let __nv = __old.wrapping_add((((*(regs)).count).wrapping_mul((((16 as i32)) as u32)))); script_size = __nv; __nv };
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(regs)).count))) { break '__kf_loop_2; }
                    { let __old = data_size; let __nv = __old.wrapping_add((((((((((((*((*(regs)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(j))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((*(regs)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))))).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32)); data_size = __nv; __nv };
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((45 as u64)))) { break '__kf_loop_3; }
            { let __old = script_size; let __nv = __old.wrapping_add((((96 as i32)) as u32)); script_size = __nv; __nv };
            { let __old = data_size; let __nv = __old.wrapping_add(((((((((((*((((&raw mut (a6xx_shader_blocks))) as *mut a6xx_shader_block)).wrapping_offset((i) as isize))).sz) as u64)).wrapping_mul((4u64)))).wrapping_mul((((3 as i32)) as u64)))) as u32)); data_size = __nv; __nv };
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((7 as u64)))) { break '__kf_loop_4; }
            let mut cluster: *mut a6xx_cluster_registers = (((((((&raw mut (a6xx_clusters))) as *mut a6xx_cluster_registers)).wrapping_offset((i) as isize))) as *mut a6xx_cluster_registers);
            if (((!((adreno_is_a660(adreno_dev)) != 0))) && ((((*(cluster)).regs) == ((((&raw const (a660_fe_cluster))) as *const u32))))) {
                continue '__kf_loop_4;
            }
            if !((*(cluster)).sel).is_null() {
                { let __old = script_size; let __nv = __old.wrapping_add((((16 as i32)) as u32)); script_size = __nv; __nv };
            }
            {
                j = (0 as u32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_5; }
                    { let __old = script_size; let __nv = __old.wrapping_add((((16 as i32)) as u32)); script_size = __nv; __nv };
                    { let __old = script_size; let __nv = __old.wrapping_add((((((16 as i32)) as u32)).wrapping_mul((*(cluster)).num_sets))); script_size = __nv; __nv };
                    {
                        k = (0 as u32);
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < ((*(cluster)).num_sets))) { break '__kf_loop_6; }
                            { let __old = data_size; let __nv = __old.wrapping_add((((((((((((*((*(cluster)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(k))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((*(cluster)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(k))) as isize))))).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32)); data_size = __nv; __nv };
                        }
                    }
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((13 as u64)))) { break '__kf_loop_7; }
            let mut cluster: *mut a6xx_cluster_dbgahb_registers = (((((((&raw mut (a6xx_dbgahb_ctx_clusters))) as *mut a6xx_cluster_dbgahb_registers)).wrapping_offset((i) as isize))) as *mut a6xx_cluster_dbgahb_registers);
            {
                j = (0 as u32);
                let mut __kf_first_8: bool = true;
                '__kf_loop_8: loop {
                    if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((2 as i32)) as u32)))) { break '__kf_loop_8; }
                    { let __old = script_size; let __nv = __old.wrapping_add((((16 as i32)) as u32)); script_size = __nv; __nv };
                    { let __old = script_size; let __nv = __old.wrapping_add((((((16 as i32)) as u32)).wrapping_mul((*(cluster)).num_sets))); script_size = __nv; __nv };
                    {
                        k = (0 as u32);
                        let mut __kf_first_9: bool = true;
                        '__kf_loop_9: loop {
                            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < ((*(cluster)).num_sets))) { break '__kf_loop_9; }
                            { let __old = data_size; let __nv = __old.wrapping_add((((((((((((*((*(cluster)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(k))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((*(cluster)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(k))) as isize))))).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32)); data_size = __nv; __nv };
                        }
                    }
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_10: bool = true;
        '__kf_loop_10: loop {
            if __kf_first_10 { __kf_first_10 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_10; }
            let mut regs: *mut a6xx_non_ctx_dbgahb_registers = (((((((&raw mut (a6xx_non_ctx_dbgahb))) as *mut a6xx_non_ctx_dbgahb_registers)).wrapping_offset((i) as isize))) as *mut a6xx_non_ctx_dbgahb_registers);
            { let __old = script_size; let __nv = __old.wrapping_add((((16 as i32)) as u32)); script_size = __nv; __nv };
            { let __old = script_size; let __nv = __old.wrapping_add((((((16 as i32)) as u32)).wrapping_mul((*(regs)).num_sets))); script_size = __nv; __nv };
            {
                k = (0 as u32);
                let mut __kf_first_11: bool = true;
                '__kf_loop_11: loop {
                    if __kf_first_11 { __kf_first_11 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                    if !(((k) < ((*(regs)).num_sets))) { break '__kf_loop_11; }
                    { let __old = data_size; let __nv = __old.wrapping_add((((((((((((*((*(regs)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(k))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((*(regs)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(k))) as isize))))).wrapping_add((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))) as u32)); data_size = __nv; __nv };
                }
            }
        }
    }
    { let __old = script_size; let __nv = __old.wrapping_add((((16 as i32)) as u32)); script_size = __nv; __nv };
    { let __old = data_size; let __nv = __old.wrapping_add((((4u64)) as u32)); data_size = __nv; __nv };
    ret = ((adreno_allocate_global(device, (((&raw mut (a6xx_capturescript))) as *mut *mut kgsl_memdesc), ((((script_size).wrapping_add((((16 as i32)) as u32)))) as u64), (0 as u32), (16777216 as u64), (((64 as u64)) as u32), ((b"capturescript\0".as_ptr()) as *const u8))) as u32);
    if (ret) != 0 {
        return;
    }
    ret = ((adreno_allocate_global(device, (((&raw mut (a6xx_crashdump_registers))) as *mut *mut kgsl_memdesc), ((data_size) as u64), (0 as u32), (0 as u64), (((64 as u64)) as u32), ((b"capturescript_regs\0".as_ptr()) as *const u8))) as u32);
    if (ret) != 0 {
        return;
    }
    ptr = (((*(a6xx_capturescript)).hostptr) as *mut u64);
    {
        i = (0 as u32);
        let mut __kf_first_12: bool = true;
        '__kf_loop_12: loop {
            if __kf_first_12 { __kf_first_12 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_12; }
            let mut regs: *mut reg_list = (((((((&raw mut (a6xx_reg_list))) as *mut reg_list)).wrapping_offset((i) as isize))) as *mut reg_list);
            if (((!((adreno_is_a660(adreno_dev)) != 0))) && ((((*(regs)).regs) == ((((&raw const (a660_registers))) as *const u32))))) {
                continue '__kf_loop_12;
            }
            (*(regs)).offset = offset;
            if !((*(regs)).sel).is_null() {
                (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((*((*(regs)).sel)).val) as u64);
                (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((((((((*((*(regs)).sel)).cd_reg) as u64)) << (((44 as i32)) as u32))) | ((((2097152 as i32)) as u64)))) | ((((1 as i32)) as u64)));
            }
            {
                j = (0 as u32);
                let mut __kf_first_13: bool = true;
                '__kf_loop_13: loop {
                    if __kf_first_13 { __kf_first_13 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(regs)).count))) { break '__kf_loop_13; }
                    let mut r: u32 = (((((*((*(regs)).regs).wrapping_offset(((((((((2 as i32)) as u32)).wrapping_mul(j))).wrapping_add((((1 as i32)) as u32)))) as isize))).wrapping_sub((*((*(regs)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))))).wrapping_add((((1 as i32)) as u32)));
                    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((*(a6xx_crashdump_registers)).gpuaddr).wrapping_add(offset));
                    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((((((*((*(regs)).regs).wrapping_offset(((((((2 as i32)) as u32)).wrapping_mul(j))) as isize))) as u64)) << (((44 as i32)) as u32))) | (((r) as u64)));
                    { let __old = offset; let __nv = __old.wrapping_add(((((r) as u64)).wrapping_mul((4u64)))); offset = __nv; __nv };
                }
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_14: bool = true;
        '__kf_loop_14: loop {
            if __kf_first_14 { __kf_first_14 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((45 as u64)))) { break '__kf_loop_14; }
            { let __old = ptr; let __nv = __old.wrapping_offset((_a6xx_crashdump_init_shader((((((((&raw mut (a6xx_shader_blocks))) as *mut a6xx_shader_block)).wrapping_offset((i) as isize))) as *mut a6xx_shader_block), ptr, (((&raw mut (offset))) as *mut u64))) as isize); ptr = __nv; __nv };
        }
    }
    { let __old = ptr; let __nv = __old.wrapping_offset((_a6xx_crashdump_init_mvc(adreno_dev, ptr, (((&raw mut (offset))) as *mut u64))) as isize); ptr = __nv; __nv };
    if (!((adreno_is_a663(adreno_dev)) != 0)) {
        { let __old = ptr; let __nv = __old.wrapping_offset((_a6xx_crashdump_init_ctx_dbgahb(ptr, (((&raw mut (offset))) as *mut u64))) as isize); ptr = __nv; __nv };
        { let __old = ptr; let __nv = __old.wrapping_offset((_a6xx_crashdump_init_non_ctx_dbgahb(ptr, (((&raw mut (offset))) as *mut u64))) as isize); ptr = __nv; __nv };
    }
    a6xx_cd_reg_end = ((((((*(a6xx_crashdump_registers)).hostptr) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut u32);
    memset((*(a6xx_crashdump_registers)).hostptr, (170 as i32), (*(a6xx_crashdump_registers)).size);
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (((*(a6xx_crashdump_registers)).gpuaddr).wrapping_add(offset));
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (40585173204467713 as u64);
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (0 as u64);
    (*({ let __old = ptr; let __nv = (__old).wrapping_offset(1); ptr = __nv; __old })) = (0 as u64);
}

