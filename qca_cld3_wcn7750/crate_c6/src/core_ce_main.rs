// ===========================================================================
// LAYER 1: Module Core Logic — ce_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/ce/ce_main.c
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
    pub static mut g_hif_debug_description: [ATH_DEBUG_MASK_DESCRIPTION; 1] = unsafe { { let mut __init: [ATH_DEBUG_MASK_DESCRIPTION; 1] = core::mem::zeroed();
__init[0].Mask = (((256 as i32)) as u32);
__init[0].Description[0] = 104u8;
__init[0].Description[1] = 105u8;
__init[0].Description[2] = 102u8;
__init[0].Description[3] = 95u8;
__init[0].Description[4] = 112u8;
__init[0].Description[5] = 99u8;
__init[0].Description[6] = 105u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut debug_hif: _ATH_DEBUG_MODULE_DBG_INFO = unsafe { { let mut __init: _ATH_DEBUG_MODULE_DBG_INFO = core::mem::zeroed();
__init.pNext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut _ATH_DEBUG_MODULE_DBG_INFO);
__init.ModuleName[0] = 104u8;
__init.ModuleName[1] = 105u8;
__init.ModuleName[2] = 102u8;
__init.ModuleDescription[0] = 80u8;
__init.ModuleDescription[1] = 67u8;
__init.ModuleDescription[2] = 73u8;
__init.ModuleDescription[3] = 101u8;
__init.ModuleDescription[4] = 32u8;
__init.ModuleDescription[5] = 72u8;
__init.ModuleDescription[6] = 111u8;
__init.ModuleDescription[7] = 115u8;
__init.ModuleDescription[8] = 116u8;
__init.ModuleDescription[9] = 32u8;
__init.ModuleDescription[10] = 73u8;
__init.ModuleDescription[11] = 110u8;
__init.ModuleDescription[12] = 116u8;
__init.ModuleDescription[13] = 101u8;
__init.ModuleDescription[14] = 114u8;
__init.ModuleDescription[15] = 102u8;
__init.ModuleDescription[16] = 97u8;
__init.ModuleDescription[17] = 99u8;
__init.ModuleDescription[18] = 101u8;
__init.Flags = (0 as u32);
__init.CurrentMask = (((7 as i32)) as u32);
__init.MaxDescriptions = (((1 as u64)) as i32);
__init.pMaskDescriptions = (((&raw mut (g_hif_debug_description))) as *mut ATH_DEBUG_MASK_DESCRIPTION);
__init } };
    pub static mut ce_int_context: [ce_int_assignment; 13] = unsafe { { let mut __init: [ce_int_assignment; 13] = core::mem::zeroed();
__init[0].msi_idx[0] = (0 as u8);
__init[0].msi_idx[1] = (((1 as i32)) as u8);
__init[0].msi_idx[2] = (((2 as i32)) as u8);
__init[0].msi_idx[3] = (((3 as i32)) as u8);
__init[0].msi_idx[4] = (((4 as i32)) as u8);
__init[0].msi_idx[5] = (((5 as i32)) as u8);
__init[0].msi_idx[6] = (((6 as i32)) as u8);
__init[0].msi_idx[7] = (((7 as i32)) as u8);
__init[0].msi_idx[8] = (((8 as i32)) as u8);
__init[0].msi_idx[9] = (((9 as i32)) as u8);
__init[0].msi_idx[10] = (((10 as i32)) as u8);
__init[0].msi_idx[11] = (((11 as i32)) as u8);
__init[1].msi_idx[0] = (0 as u8);
__init[1].msi_idx[1] = (0 as u8);
__init[1].msi_idx[2] = (0 as u8);
__init[1].msi_idx[3] = (0 as u8);
__init[1].msi_idx[4] = (0 as u8);
__init[1].msi_idx[5] = (0 as u8);
__init[1].msi_idx[6] = (0 as u8);
__init[1].msi_idx[7] = (0 as u8);
__init[1].msi_idx[8] = (0 as u8);
__init[1].msi_idx[9] = (0 as u8);
__init[1].msi_idx[10] = (0 as u8);
__init[1].msi_idx[11] = (0 as u8);
__init[2].msi_idx[0] = (0 as u8);
__init[2].msi_idx[1] = (((1 as i32)) as u8);
__init[2].msi_idx[2] = (0 as u8);
__init[2].msi_idx[3] = (((1 as i32)) as u8);
__init[2].msi_idx[4] = (0 as u8);
__init[2].msi_idx[5] = (((1 as i32)) as u8);
__init[2].msi_idx[6] = (0 as u8);
__init[2].msi_idx[7] = (0 as u8);
__init[2].msi_idx[8] = (0 as u8);
__init[2].msi_idx[9] = (0 as u8);
__init[2].msi_idx[10] = (0 as u8);
__init[2].msi_idx[11] = (0 as u8);
__init[3].msi_idx[0] = (0 as u8);
__init[3].msi_idx[1] = (((1 as i32)) as u8);
__init[3].msi_idx[2] = (((2 as i32)) as u8);
__init[3].msi_idx[3] = (((1 as i32)) as u8);
__init[3].msi_idx[4] = (0 as u8);
__init[3].msi_idx[5] = (((1 as i32)) as u8);
__init[3].msi_idx[6] = (0 as u8);
__init[3].msi_idx[7] = (0 as u8);
__init[3].msi_idx[8] = (0 as u8);
__init[3].msi_idx[9] = (0 as u8);
__init[3].msi_idx[10] = (0 as u8);
__init[3].msi_idx[11] = (0 as u8);
__init[4].msi_idx[0] = (0 as u8);
__init[4].msi_idx[1] = (((1 as i32)) as u8);
__init[4].msi_idx[2] = (((2 as i32)) as u8);
__init[4].msi_idx[3] = (((3 as i32)) as u8);
__init[4].msi_idx[4] = (0 as u8);
__init[4].msi_idx[5] = (((1 as i32)) as u8);
__init[4].msi_idx[6] = (0 as u8);
__init[4].msi_idx[7] = (0 as u8);
__init[4].msi_idx[8] = (0 as u8);
__init[4].msi_idx[9] = (0 as u8);
__init[4].msi_idx[10] = (0 as u8);
__init[4].msi_idx[11] = (0 as u8);
__init[5].msi_idx[0] = (0 as u8);
__init[5].msi_idx[1] = (((1 as i32)) as u8);
__init[5].msi_idx[2] = (((2 as i32)) as u8);
__init[5].msi_idx[3] = (((3 as i32)) as u8);
__init[5].msi_idx[4] = (0 as u8);
__init[5].msi_idx[5] = (((4 as i32)) as u8);
__init[5].msi_idx[6] = (0 as u8);
__init[5].msi_idx[7] = (0 as u8);
__init[5].msi_idx[8] = (0 as u8);
__init[5].msi_idx[9] = (0 as u8);
__init[5].msi_idx[10] = (0 as u8);
__init[5].msi_idx[11] = (0 as u8);
__init[6].msi_idx[0] = (0 as u8);
__init[6].msi_idx[1] = (((1 as i32)) as u8);
__init[6].msi_idx[2] = (((2 as i32)) as u8);
__init[6].msi_idx[3] = (((3 as i32)) as u8);
__init[6].msi_idx[4] = (((4 as i32)) as u8);
__init[6].msi_idx[5] = (((5 as i32)) as u8);
__init[6].msi_idx[6] = (0 as u8);
__init[6].msi_idx[7] = (0 as u8);
__init[6].msi_idx[8] = (0 as u8);
__init[6].msi_idx[9] = (0 as u8);
__init[6].msi_idx[10] = (0 as u8);
__init[6].msi_idx[11] = (0 as u8);
__init[7].msi_idx[0] = (0 as u8);
__init[7].msi_idx[1] = (((1 as i32)) as u8);
__init[7].msi_idx[2] = (((2 as i32)) as u8);
__init[7].msi_idx[3] = (((3 as i32)) as u8);
__init[7].msi_idx[4] = (((4 as i32)) as u8);
__init[7].msi_idx[5] = (((5 as i32)) as u8);
__init[7].msi_idx[6] = (((6 as i32)) as u8);
__init[7].msi_idx[7] = (0 as u8);
__init[7].msi_idx[8] = (0 as u8);
__init[7].msi_idx[9] = (0 as u8);
__init[7].msi_idx[10] = (0 as u8);
__init[7].msi_idx[11] = (0 as u8);
__init[8].msi_idx[0] = (0 as u8);
__init[8].msi_idx[1] = (((1 as i32)) as u8);
__init[8].msi_idx[2] = (((2 as i32)) as u8);
__init[8].msi_idx[3] = (((3 as i32)) as u8);
__init[8].msi_idx[4] = (((4 as i32)) as u8);
__init[8].msi_idx[5] = (((5 as i32)) as u8);
__init[8].msi_idx[6] = (((6 as i32)) as u8);
__init[8].msi_idx[7] = (((7 as i32)) as u8);
__init[8].msi_idx[8] = (0 as u8);
__init[8].msi_idx[9] = (0 as u8);
__init[8].msi_idx[10] = (0 as u8);
__init[8].msi_idx[11] = (0 as u8);
__init[9].msi_idx[0] = (0 as u8);
__init[9].msi_idx[1] = (((1 as i32)) as u8);
__init[9].msi_idx[2] = (((2 as i32)) as u8);
__init[9].msi_idx[3] = (((3 as i32)) as u8);
__init[9].msi_idx[4] = (((4 as i32)) as u8);
__init[9].msi_idx[5] = (((5 as i32)) as u8);
__init[9].msi_idx[6] = (((6 as i32)) as u8);
__init[9].msi_idx[7] = (((7 as i32)) as u8);
__init[9].msi_idx[8] = (((8 as i32)) as u8);
__init[9].msi_idx[9] = (0 as u8);
__init[9].msi_idx[10] = (0 as u8);
__init[9].msi_idx[11] = (0 as u8);
__init[10].msi_idx[0] = (0 as u8);
__init[10].msi_idx[1] = (((1 as i32)) as u8);
__init[10].msi_idx[2] = (((2 as i32)) as u8);
__init[10].msi_idx[3] = (((3 as i32)) as u8);
__init[10].msi_idx[4] = (((4 as i32)) as u8);
__init[10].msi_idx[5] = (((5 as i32)) as u8);
__init[10].msi_idx[6] = (((6 as i32)) as u8);
__init[10].msi_idx[7] = (((7 as i32)) as u8);
__init[10].msi_idx[8] = (((8 as i32)) as u8);
__init[10].msi_idx[9] = (((9 as i32)) as u8);
__init[10].msi_idx[10] = (0 as u8);
__init[10].msi_idx[11] = (0 as u8);
__init[11].msi_idx[0] = (0 as u8);
__init[11].msi_idx[1] = (((1 as i32)) as u8);
__init[11].msi_idx[2] = (((2 as i32)) as u8);
__init[11].msi_idx[3] = (((3 as i32)) as u8);
__init[11].msi_idx[4] = (((4 as i32)) as u8);
__init[11].msi_idx[5] = (((5 as i32)) as u8);
__init[11].msi_idx[6] = (((6 as i32)) as u8);
__init[11].msi_idx[7] = (((7 as i32)) as u8);
__init[11].msi_idx[8] = (((8 as i32)) as u8);
__init[11].msi_idx[9] = (((9 as i32)) as u8);
__init[11].msi_idx[10] = (((10 as i32)) as u8);
__init[11].msi_idx[11] = (0 as u8);
__init[12].msi_idx[0] = (0 as u8);
__init[12].msi_idx[1] = (((1 as i32)) as u8);
__init[12].msi_idx[2] = (((2 as i32)) as u8);
__init[12].msi_idx[3] = (((3 as i32)) as u8);
__init[12].msi_idx[4] = (((4 as i32)) as u8);
__init[12].msi_idx[5] = (((5 as i32)) as u8);
__init[12].msi_idx[6] = (((6 as i32)) as u8);
__init[12].msi_idx[7] = (((7 as i32)) as u8);
__init[12].msi_idx[8] = (((8 as i32)) as u8);
__init[12].msi_idx[9] = (((9 as i32)) as u8);
__init[12].msi_idx[10] = (((10 as i32)) as u8);
__init[12].msi_idx[11] = (((11 as i32)) as u8);
__init } };
    pub static mut target_shadow_reg_cfg_map: [shadow_reg_cfg; 9] = unsafe { { let mut __init: [shadow_reg_cfg; 9] = core::mem::zeroed();
__init[0].ce_id = (0 as u16);
__init[0].reg_offset = (((60 as i32)) as u16);
__init[1].ce_id = (((3 as i32)) as u16);
__init[1].reg_offset = (((60 as i32)) as u16);
__init[2].ce_id = (((4 as i32)) as u16);
__init[2].reg_offset = (((60 as i32)) as u16);
__init[3].ce_id = (((5 as i32)) as u16);
__init[3].reg_offset = (((60 as i32)) as u16);
__init[4].ce_id = (((7 as i32)) as u16);
__init[4].reg_offset = (((60 as i32)) as u16);
__init[5].ce_id = (((1 as i32)) as u16);
__init[5].reg_offset = (((64 as i32)) as u16);
__init[6].ce_id = (((2 as i32)) as u16);
__init[6].reg_offset = (((64 as i32)) as u16);
__init[7].ce_id = (((7 as i32)) as u16);
__init[7].reg_offset = (((64 as i32)) as u16);
__init[8].ce_id = (((8 as i32)) as u16);
__init[8].reg_offset = (((64 as i32)) as u16);
__init } };
    pub static mut target_shadow_reg_cfg_epping: [shadow_reg_cfg; 9] = unsafe { { let mut __init: [shadow_reg_cfg; 9] = core::mem::zeroed();
__init[0].ce_id = (0 as u16);
__init[0].reg_offset = (((60 as i32)) as u16);
__init[1].ce_id = (((3 as i32)) as u16);
__init[1].reg_offset = (((60 as i32)) as u16);
__init[2].ce_id = (((4 as i32)) as u16);
__init[2].reg_offset = (((60 as i32)) as u16);
__init[3].ce_id = (((7 as i32)) as u16);
__init[3].reg_offset = (((60 as i32)) as u16);
__init[4].ce_id = (((1 as i32)) as u16);
__init[4].reg_offset = (((64 as i32)) as u16);
__init[5].ce_id = (((2 as i32)) as u16);
__init[5].reg_offset = (((64 as i32)) as u16);
__init[6].ce_id = (((5 as i32)) as u16);
__init[6].reg_offset = (((64 as i32)) as u16);
__init[7].ce_id = (((7 as i32)) as u16);
__init[7].reg_offset = (((64 as i32)) as u16);
__init[8].ce_id = (((8 as i32)) as u16);
__init[8].reg_offset = (((64 as i32)) as u16);
__init } };
    pub static mut target_service_to_ce_map_wlan: [service_to_pipe; 18] = unsafe { { let mut __init: [service_to_pipe; 18] = core::mem::zeroed();
__init[0].service_id = (((260 as i32)) as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].pipenum = (((3 as i32)) as u32);
__init[1].service_id = (((260 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].pipenum = (((2 as i32)) as u32);
__init[2].service_id = (((258 as i32)) as u32);
__init[2].pipedir = (((2 as i32)) as u32);
__init[2].pipenum = (((3 as i32)) as u32);
__init[3].service_id = (((258 as i32)) as u32);
__init[3].pipedir = (((1 as i32)) as u32);
__init[3].pipenum = (((2 as i32)) as u32);
__init[4].service_id = (((257 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].pipenum = (((3 as i32)) as u32);
__init[5].service_id = (((257 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].pipenum = (((2 as i32)) as u32);
__init[6].service_id = (((259 as i32)) as u32);
__init[6].pipedir = (((2 as i32)) as u32);
__init[6].pipenum = (((3 as i32)) as u32);
__init[7].service_id = (((259 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].pipenum = (((2 as i32)) as u32);
__init[8].service_id = (((256 as i32)) as u32);
__init[8].pipedir = (((2 as i32)) as u32);
__init[8].pipenum = (((3 as i32)) as u32);
__init[9].service_id = (((256 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].pipenum = (((2 as i32)) as u32);
__init[10].service_id = (((1 as i32)) as u32);
__init[10].pipedir = (((2 as i32)) as u32);
__init[10].pipenum = (0 as u32);
__init[11].service_id = (((1 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].pipenum = (((2 as i32)) as u32);
__init[12].service_id = (((65024 as i32)) as u32);
__init[12].pipedir = (((2 as i32)) as u32);
__init[12].pipenum = (0 as u32);
__init[13].service_id = (((65024 as i32)) as u32);
__init[13].pipedir = (((1 as i32)) as u32);
__init[13].pipenum = (((2 as i32)) as u32);
__init[14].service_id = (((768 as i32)) as u32);
__init[14].pipedir = (((2 as i32)) as u32);
__init[14].pipenum = (((4 as i32)) as u32);
__init[15].service_id = (((768 as i32)) as u32);
__init[15].pipedir = (((1 as i32)) as u32);
__init[15].pipenum = (((1 as i32)) as u32);
__init[16].service_id = (((1280 as i32)) as u32);
__init[16].pipedir = (((2 as i32)) as u32);
__init[16].pipenum = (((5 as i32)) as u32);
__init[17].service_id = (0 as u32);
__init[17].pipedir = (0 as u32);
__init[17].pipenum = (0 as u32);
__init } };
    pub static mut target_service_to_ce_map_qca8074: [service_to_pipe; 20] = unsafe { { let mut __init: [service_to_pipe; 20] = core::mem::zeroed();
__init[0].service_id = (((260 as i32)) as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].pipenum = (((3 as i32)) as u32);
__init[1].service_id = (((260 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].pipenum = (((2 as i32)) as u32);
__init[2].service_id = (((258 as i32)) as u32);
__init[2].pipedir = (((2 as i32)) as u32);
__init[2].pipenum = (((3 as i32)) as u32);
__init[3].service_id = (((258 as i32)) as u32);
__init[3].pipedir = (((1 as i32)) as u32);
__init[3].pipenum = (((2 as i32)) as u32);
__init[4].service_id = (((257 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].pipenum = (((3 as i32)) as u32);
__init[5].service_id = (((257 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].pipenum = (((2 as i32)) as u32);
__init[6].service_id = (((259 as i32)) as u32);
__init[6].pipedir = (((2 as i32)) as u32);
__init[6].pipenum = (((3 as i32)) as u32);
__init[7].service_id = (((259 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].pipenum = (((2 as i32)) as u32);
__init[8].service_id = (((256 as i32)) as u32);
__init[8].pipedir = (((2 as i32)) as u32);
__init[8].pipenum = (((3 as i32)) as u32);
__init[9].service_id = (((256 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].pipenum = (((2 as i32)) as u32);
__init[10].service_id = (((261 as i32)) as u32);
__init[10].pipedir = (((2 as i32)) as u32);
__init[10].pipenum = (((7 as i32)) as u32);
__init[11].service_id = (((261 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].pipenum = (((2 as i32)) as u32);
__init[12].service_id = (((1 as i32)) as u32);
__init[12].pipedir = (((2 as i32)) as u32);
__init[12].pipenum = (0 as u32);
__init[13].service_id = (((1 as i32)) as u32);
__init[13].pipedir = (((1 as i32)) as u32);
__init[13].pipenum = (((1 as i32)) as u32);
__init[14].service_id = (((65024 as i32)) as u32);
__init[14].pipedir = (((2 as i32)) as u32);
__init[14].pipenum = (0 as u32);
__init[15].service_id = (((65024 as i32)) as u32);
__init[15].pipedir = (((1 as i32)) as u32);
__init[15].pipenum = (((1 as i32)) as u32);
__init[16].service_id = (((768 as i32)) as u32);
__init[16].pipedir = (((2 as i32)) as u32);
__init[16].pipenum = (((4 as i32)) as u32);
__init[17].service_id = (((768 as i32)) as u32);
__init[17].pipedir = (((1 as i32)) as u32);
__init[17].pipenum = (((1 as i32)) as u32);
__init[18].service_id = (((1536 as i32)) as u32);
__init[18].pipedir = (((1 as i32)) as u32);
__init[18].pipenum = (((5 as i32)) as u32);
__init[19].service_id = (0 as u32);
__init[19].pipedir = (0 as u32);
__init[19].pipenum = (0 as u32);
__init } };
    pub static mut target_service_to_ce_map_qca9574: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_qca8074_v2: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_qca6018: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_qcn9000: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_qca5424: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_qca5332: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_qca5018: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_qca6290: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_qca6390: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_qca6490: [service_to_pipe; 16] = unsafe { { let mut __init: [service_to_pipe; 16] = core::mem::zeroed();
__init[0].service_id = (((260 as i32)) as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].pipenum = (((3 as i32)) as u32);
__init[1].service_id = (((260 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].pipenum = (((2 as i32)) as u32);
__init[2].service_id = (((258 as i32)) as u32);
__init[2].pipedir = (((2 as i32)) as u32);
__init[2].pipenum = (((3 as i32)) as u32);
__init[3].service_id = (((258 as i32)) as u32);
__init[3].pipedir = (((1 as i32)) as u32);
__init[3].pipenum = (((2 as i32)) as u32);
__init[4].service_id = (((257 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].pipenum = (((3 as i32)) as u32);
__init[5].service_id = (((257 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].pipenum = (((2 as i32)) as u32);
__init[6].service_id = (((259 as i32)) as u32);
__init[6].pipedir = (((2 as i32)) as u32);
__init[6].pipenum = (((3 as i32)) as u32);
__init[7].service_id = (((259 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].pipenum = (((2 as i32)) as u32);
__init[8].service_id = (((256 as i32)) as u32);
__init[8].pipedir = (((2 as i32)) as u32);
__init[8].pipenum = (((3 as i32)) as u32);
__init[9].service_id = (((256 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].pipenum = (((2 as i32)) as u32);
__init[10].service_id = (((1 as i32)) as u32);
__init[10].pipedir = (((2 as i32)) as u32);
__init[10].pipenum = (0 as u32);
__init[11].service_id = (((1 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].pipenum = (((2 as i32)) as u32);
__init[12].service_id = (((768 as i32)) as u32);
__init[12].pipedir = (((2 as i32)) as u32);
__init[12].pipenum = (((4 as i32)) as u32);
__init[13].service_id = (((768 as i32)) as u32);
__init[13].pipedir = (((1 as i32)) as u32);
__init[13].pipenum = (((1 as i32)) as u32);
__init[14].service_id = (((1536 as i32)) as u32);
__init[14].pipedir = (((1 as i32)) as u32);
__init[14].pipenum = (((5 as i32)) as u32);
__init[15].service_id = (0 as u32);
__init[15].pipedir = (0 as u32);
__init[15].pipenum = (0 as u32);
__init } };
    pub static mut target_service_to_ce_map_qca6750: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_kiwi_direct_link: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_kiwi: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_wcn6450: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_wcn7750_direct_link: [service_to_pipe; 18] = unsafe { { let mut __init: [service_to_pipe; 18] = core::mem::zeroed();
__init[0].service_id = (((260 as i32)) as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].pipenum = (((3 as i32)) as u32);
__init[1].service_id = (((260 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].pipenum = (((2 as i32)) as u32);
__init[2].service_id = (((258 as i32)) as u32);
__init[2].pipedir = (((2 as i32)) as u32);
__init[2].pipenum = (((3 as i32)) as u32);
__init[3].service_id = (((258 as i32)) as u32);
__init[3].pipedir = (((1 as i32)) as u32);
__init[3].pipenum = (((2 as i32)) as u32);
__init[4].service_id = (((257 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].pipenum = (((3 as i32)) as u32);
__init[5].service_id = (((257 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].pipenum = (((2 as i32)) as u32);
__init[6].service_id = (((259 as i32)) as u32);
__init[6].pipedir = (((2 as i32)) as u32);
__init[6].pipenum = (((3 as i32)) as u32);
__init[7].service_id = (((259 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].pipenum = (((2 as i32)) as u32);
__init[8].service_id = (((256 as i32)) as u32);
__init[8].pipedir = (((2 as i32)) as u32);
__init[8].pipenum = (((3 as i32)) as u32);
__init[9].service_id = (((256 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].pipenum = (((2 as i32)) as u32);
__init[10].service_id = (((1 as i32)) as u32);
__init[10].pipedir = (((2 as i32)) as u32);
__init[10].pipenum = (((4 as i32)) as u32);
__init[11].service_id = (((1 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].pipenum = (((2 as i32)) as u32);
__init[12].service_id = (((768 as i32)) as u32);
__init[12].pipedir = (((2 as i32)) as u32);
__init[12].pipenum = (((4 as i32)) as u32);
__init[13].service_id = (((768 as i32)) as u32);
__init[13].pipedir = (((1 as i32)) as u32);
__init[13].pipenum = (((1 as i32)) as u32);
__init[14].service_id = (((263 as i32)) as u32);
__init[14].pipedir = (((1 as i32)) as u32);
__init[14].pipenum = (((7 as i32)) as u32);
__init[15].service_id = (((1792 as i32)) as u32);
__init[15].pipedir = (((2 as i32)) as u32);
__init[15].pipenum = (0 as u32);
__init[16].service_id = (((1792 as i32)) as u32);
__init[16].pipedir = (((1 as i32)) as u32);
__init[16].pipenum = (((5 as i32)) as u32);
__init[17].service_id = (0 as u32);
__init[17].pipedir = (0 as u32);
__init[17].pipenum = (0 as u32);
__init } };
    pub static mut target_service_to_ce_map_wcn7750: [service_to_pipe; 16] = unsafe { { let mut __init: [service_to_pipe; 16] = core::mem::zeroed();
__init[0].service_id = (((260 as i32)) as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].pipenum = (((3 as i32)) as u32);
__init[1].service_id = (((260 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].pipenum = (((2 as i32)) as u32);
__init[2].service_id = (((258 as i32)) as u32);
__init[2].pipedir = (((2 as i32)) as u32);
__init[2].pipenum = (((3 as i32)) as u32);
__init[3].service_id = (((258 as i32)) as u32);
__init[3].pipedir = (((1 as i32)) as u32);
__init[3].pipenum = (((2 as i32)) as u32);
__init[4].service_id = (((257 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].pipenum = (((3 as i32)) as u32);
__init[5].service_id = (((257 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].pipenum = (((2 as i32)) as u32);
__init[6].service_id = (((259 as i32)) as u32);
__init[6].pipedir = (((2 as i32)) as u32);
__init[6].pipenum = (((3 as i32)) as u32);
__init[7].service_id = (((259 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].pipenum = (((2 as i32)) as u32);
__init[8].service_id = (((256 as i32)) as u32);
__init[8].pipedir = (((2 as i32)) as u32);
__init[8].pipenum = (((3 as i32)) as u32);
__init[9].service_id = (((256 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].pipenum = (((2 as i32)) as u32);
__init[10].service_id = (((1 as i32)) as u32);
__init[10].pipedir = (((2 as i32)) as u32);
__init[10].pipenum = (0 as u32);
__init[11].service_id = (((1 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].pipenum = (((2 as i32)) as u32);
__init[12].service_id = (((768 as i32)) as u32);
__init[12].pipedir = (((2 as i32)) as u32);
__init[12].pipenum = (((4 as i32)) as u32);
__init[13].service_id = (((768 as i32)) as u32);
__init[13].pipedir = (((1 as i32)) as u32);
__init[13].pipenum = (((1 as i32)) as u32);
__init[14].service_id = (((263 as i32)) as u32);
__init[14].pipedir = (((1 as i32)) as u32);
__init[14].pipenum = (((7 as i32)) as u32);
__init[15].service_id = (0 as u32);
__init[15].pipedir = (0 as u32);
__init[15].pipenum = (0 as u32);
__init } };
    pub static mut target_service_to_ce_map_qcc2072: [service_to_pipe; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static mut target_service_to_ce_map_ar900b: [service_to_pipe; 17] = unsafe { { let mut __init: [service_to_pipe; 17] = core::mem::zeroed();
__init[0].service_id = (((260 as i32)) as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].pipenum = (((3 as i32)) as u32);
__init[1].service_id = (((260 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].pipenum = (((2 as i32)) as u32);
__init[2].service_id = (((258 as i32)) as u32);
__init[2].pipedir = (((2 as i32)) as u32);
__init[2].pipenum = (((3 as i32)) as u32);
__init[3].service_id = (((258 as i32)) as u32);
__init[3].pipedir = (((1 as i32)) as u32);
__init[3].pipenum = (((2 as i32)) as u32);
__init[4].service_id = (((257 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].pipenum = (((3 as i32)) as u32);
__init[5].service_id = (((257 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].pipenum = (((2 as i32)) as u32);
__init[6].service_id = (((259 as i32)) as u32);
__init[6].pipedir = (((2 as i32)) as u32);
__init[6].pipenum = (((3 as i32)) as u32);
__init[7].service_id = (((259 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].pipenum = (((2 as i32)) as u32);
__init[8].service_id = (((256 as i32)) as u32);
__init[8].pipedir = (((2 as i32)) as u32);
__init[8].pipenum = (((3 as i32)) as u32);
__init[9].service_id = (((256 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].pipenum = (((2 as i32)) as u32);
__init[10].service_id = (((1 as i32)) as u32);
__init[10].pipedir = (((2 as i32)) as u32);
__init[10].pipenum = (0 as u32);
__init[11].service_id = (((1 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].pipenum = (((1 as i32)) as u32);
__init[12].service_id = (((65024 as i32)) as u32);
__init[12].pipedir = (((2 as i32)) as u32);
__init[12].pipenum = (0 as u32);
__init[13].service_id = (((65024 as i32)) as u32);
__init[13].pipedir = (((1 as i32)) as u32);
__init[13].pipenum = (((1 as i32)) as u32);
__init[14].service_id = (((768 as i32)) as u32);
__init[14].pipedir = (((2 as i32)) as u32);
__init[14].pipenum = (((4 as i32)) as u32);
__init[15].service_id = (((768 as i32)) as u32);
__init[15].pipedir = (((1 as i32)) as u32);
__init[15].pipenum = (((1 as i32)) as u32);
__init[16].service_id = (0 as u32);
__init[16].pipedir = (0 as u32);
__init[16].pipenum = (0 as u32);
__init } };
    pub static mut target_shadow_reg_cfg: *mut shadow_reg_cfg = unsafe { (((&raw mut (target_shadow_reg_cfg_map))) as *mut shadow_reg_cfg) };
    pub static mut shadow_cfg_sz: i32 = (((36u64)) as i32);
    pub static mut target_service_to_ce_map_wlan_epping: [service_to_pipe; 17] = unsafe { { let mut __init: [service_to_pipe; 17] = core::mem::zeroed();
__init[0].service_id = (((260 as i32)) as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].pipenum = (((3 as i32)) as u32);
__init[1].service_id = (((260 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].pipenum = (((2 as i32)) as u32);
__init[2].service_id = (((258 as i32)) as u32);
__init[2].pipedir = (((2 as i32)) as u32);
__init[2].pipenum = (((4 as i32)) as u32);
__init[3].service_id = (((258 as i32)) as u32);
__init[3].pipedir = (((1 as i32)) as u32);
__init[3].pipenum = (((1 as i32)) as u32);
__init[4].service_id = (((257 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].pipenum = (((3 as i32)) as u32);
__init[5].service_id = (((257 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].pipenum = (((2 as i32)) as u32);
__init[6].service_id = (((259 as i32)) as u32);
__init[6].pipedir = (((2 as i32)) as u32);
__init[6].pipenum = (((3 as i32)) as u32);
__init[7].service_id = (((259 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].pipenum = (((2 as i32)) as u32);
__init[8].service_id = (((256 as i32)) as u32);
__init[8].pipedir = (((2 as i32)) as u32);
__init[8].pipenum = (((3 as i32)) as u32);
__init[9].service_id = (((256 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].pipenum = (((2 as i32)) as u32);
__init[10].service_id = (((1 as i32)) as u32);
__init[10].pipedir = (((2 as i32)) as u32);
__init[10].pipenum = (0 as u32);
__init[11].service_id = (((1 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].pipenum = (((2 as i32)) as u32);
__init[12].service_id = (((65024 as i32)) as u32);
__init[12].pipedir = (((2 as i32)) as u32);
__init[12].pipenum = (0 as u32);
__init[13].service_id = (((65024 as i32)) as u32);
__init[13].pipedir = (((1 as i32)) as u32);
__init[13].pipenum = (((2 as i32)) as u32);
__init[14].service_id = (((768 as i32)) as u32);
__init[14].pipedir = (((2 as i32)) as u32);
__init[14].pipenum = (((4 as i32)) as u32);
__init[15].service_id = (((768 as i32)) as u32);
__init[15].pipedir = (((1 as i32)) as u32);
__init[15].pipenum = (((1 as i32)) as u32);
__init[16].service_id = (0 as u32);
__init[16].pipedir = (0 as u32);
__init[16].pipenum = (0 as u32);
__init } };
    pub static mut ce_attach_register: [Option<unsafe extern "C" fn() -> *mut ce_ops>; 2] = [None; 2];
    pub static mut host_ce_config_wlan_epping_irq: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((256 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((128 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((128 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((128 as i32)) as u32);
__init[4].src_sz_max = (((2048 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (((2048 as i32)) as u32);
__init[5].dest_nentries = (((128 as i32)) as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((32 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((2 as i32)) as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (((2 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (0 as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (0 as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (0 as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_epping: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((16 as i32)) as u32);
__init[0].nbytes_max = (((256 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((128 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((128 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((128 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((128 as i32)) as u32);
__init[4].nbytes_max = (((2048 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((128 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (0 as u32);
__init[6].nbytes_max = (0 as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((4 as i32)) as u32);
__init[7].nentries = (0 as u32);
__init[7].nbytes_max = (0 as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((1 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((2048 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].nentries = (0 as u32);
__init[9].nbytes_max = (0 as u32);
__init[9].flags = (0 as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (((1 as i32)) as u32);
__init[10].nentries = (0 as u32);
__init[10].nbytes_max = (0 as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].nentries = (0 as u32);
__init[11].nbytes_max = (0 as u32);
__init[11].flags = (0 as u32);
__init[11].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_kiwi_direct_link: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (((8 as i32)) as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((32 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((256 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((256 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (((8 as i32)) as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (((256 as i32)) as u32);
__init[5].dest_nentries = (((32 as i32)) as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (((32 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_kiwi_direct_link: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((8 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((16 as i32)) as u32);
__init[5].nbytes_max = (((256 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_kiwi: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((256 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((256 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (((2048 as i32)) as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (((32 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_kiwi: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (0 as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_wcn7750_direct_link: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (((8 as i32)) as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((32 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((256 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((256 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (((8 as i32)) as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (((256 as i32)) as u32);
__init[5].dest_nentries = (((32 as i32)) as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (((32 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_wcn7750_direct_link: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((8 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((16 as i32)) as u32);
__init[5].nbytes_max = (((256 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_wcn7750: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((256 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((256 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (((2048 as i32)) as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (((32 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_wcn7750: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (0 as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan: [CE_attr; 8] = unsafe { { let mut __init: [CE_attr; 8] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((256 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((32 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (((8 as i32)) as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (((1024 as i32)) as u32);
__init[5].src_sz_max = (((512 as i32)) as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((40 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((2 as i32)) as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (((2 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((256 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((2 as i32)) as u32);
__init[5].nentries = (((1024 as i32)) as u32);
__init[5].nbytes_max = (((64 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((4096 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((4 as i32)) as u32);
__init[7].nentries = (0 as u32);
__init[7].nbytes_max = (0 as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((1 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((2048 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_lowdesc_ce_cfg_wlan_ar900b_nopktlog: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((256 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((512 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (((8 as i32)) as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((4096 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((32 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((2 as i32)) as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (((2 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (0 as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (0 as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (0 as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut host_lowdesc_ce_cfg_wlan_ar900b: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((256 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((512 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (((8 as i32)) as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((4096 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((32 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((2 as i32)) as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (((2 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (((2048 as i32)) as u32);
__init[8].dest_nentries = (((128 as i32)) as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (0 as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (0 as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (0 as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut host_ce_config_wlan_ar900b: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((256 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((512 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (((8 as i32)) as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((4096 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((32 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((2 as i32)) as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (((2 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (((2048 as i32)) as u32);
__init[8].dest_nentries = (((128 as i32)) as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (0 as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (0 as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (0 as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_ar900b: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((256 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((512 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((64 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((2 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((4096 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((3 as i32)) as u32);
__init[7].nentries = (0 as u32);
__init[7].nbytes_max = (0 as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((1 as i32)) as u32);
__init[8].nentries = (((64 as i32)) as u32);
__init[8].nbytes_max = (((2048 as i32)) as u32);
__init[8].flags = (((8 as i32)) as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_lowdesc_ce_cfg_wlan_ar9888: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((256 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((512 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((4096 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((32 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((2 as i32)) as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (((2 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut host_ce_config_wlan_ar9888: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((256 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((512 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((4096 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((32 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((2 as i32)) as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (((2 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_ar9888: [CE_pipe_config; 7] = unsafe { { let mut __init: [CE_pipe_config; 7] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((256 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((512 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((64 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((2 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((4096 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca8074_pci: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (((24 as i32)) as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (((24 as i32)) as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (((24 as i32)) as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((256 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (((24 as i32)) as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((24 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((32 as i32)) as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (((24 as i32)) as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (((32 as i32)) as u32);
__init[9].src_sz_max = (((2048 as i32)) as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (0 as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca8074_pci: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((2 as i32)) as u32);
__init[5].nentries = (((1024 as i32)) as u32);
__init[5].nbytes_max = (((64 as i32)) as u32);
__init[5].flags = (((8 as i32)) as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((4 as i32)) as u32);
__init[7].nentries = (0 as u32);
__init[7].nbytes_max = (0 as u32);
__init[7].flags = (((8 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((1 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((2048 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].nentries = (((32 as i32)) as u32);
__init[9].nbytes_max = (((2048 as i32)) as u32);
__init[9].flags = (0 as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (((1 as i32)) as u32);
__init[10].nentries = (((32 as i32)) as u32);
__init[10].nbytes_max = (((2048 as i32)) as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].nentries = (((32 as i32)) as u32);
__init[11].nbytes_max = (((2048 as i32)) as u32);
__init[11].flags = (0 as u32);
__init[11].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca8074: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((512 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (((8 as i32)) as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((32 as i32)) as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (((8 as i32)) as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (0 as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (((32 as i32)) as u32);
__init[9].src_sz_max = (((2048 as i32)) as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (0 as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca8074: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((512 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (0 as u32);
__init[5].nentries = (0 as u32);
__init[5].nbytes_max = (0 as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((65535 as i32)) as u32);
__init[6].flags = (((64 as i32)) as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((2 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (((8192 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((65535 as i32)) as u32);
__init[8].flags = (((112 as i32)) as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (((2 as i32)) as u32);
__init[9].nentries = (((32 as i32)) as u32);
__init[9].nbytes_max = (((2048 as i32)) as u32);
__init[9].flags = (((8192 as i32)) as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (0 as u32);
__init[10].nentries = (0 as u32);
__init[10].nbytes_max = (0 as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (0 as u32);
__init[11].nentries = (0 as u32);
__init[11].nbytes_max = (0 as u32);
__init[11].flags = (0 as u32);
__init[11].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca6290: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((32 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (((8 as i32)) as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (((2048 as i32)) as u32);
__init[5].dest_nentries = (((512 as i32)) as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((40 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((2 as i32)) as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (((2 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca6290: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((4 as i32)) as u32);
__init[7].nentries = (0 as u32);
__init[7].nbytes_max = (0 as u32);
__init[7].flags = (((8 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qcn9000: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (0 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qcn9000: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((2 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (((8192 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca5332: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (((8 as i32)) as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (((8 as i32)) as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((8 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (0 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (((8 as i32)) as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (((8 as i32)) as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (0 as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (((8 as i32)) as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (((8 as i32)) as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca5332: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((2 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (0 as u32);
__init[9].nentries = (0 as u32);
__init[9].nbytes_max = (0 as u32);
__init[9].flags = (0 as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (0 as u32);
__init[10].nentries = (0 as u32);
__init[10].nbytes_max = (0 as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (0 as u32);
__init[11].nentries = (0 as u32);
__init[11].nbytes_max = (0 as u32);
__init[11].flags = (0 as u32);
__init[11].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qcn6122: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (((2048 as i32)) as u32);
__init[5].dest_nentries = (((512 as i32)) as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (0 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qcn6122: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((2 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (((8192 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qcn9160: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (((2048 as i32)) as u32);
__init[5].dest_nentries = (((512 as i32)) as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (0 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qcn9160: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((2 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (((8192 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qcn6432: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (((8 as i32)) as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (((8 as i32)) as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((8 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (0 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (((8 as i32)) as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (((8 as i32)) as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (0 as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (((8 as i32)) as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (((8 as i32)) as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qcn6432: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((2 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (0 as u32);
__init[9].nentries = (0 as u32);
__init[9].nbytes_max = (0 as u32);
__init[9].flags = (0 as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (0 as u32);
__init[10].nentries = (0 as u32);
__init[10].nbytes_max = (0 as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (0 as u32);
__init[11].nentries = (0 as u32);
__init[11].nbytes_max = (0 as u32);
__init[11].flags = (0 as u32);
__init[11].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca5424: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (((8 as i32)) as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (((8 as i32)) as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((8 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (0 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (((8 as i32)) as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (((8 as i32)) as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (0 as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (((8 as i32)) as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (((8 as i32)) as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca5424: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((2 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (0 as u32);
__init[9].nentries = (0 as u32);
__init[9].nbytes_max = (0 as u32);
__init[9].flags = (0 as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (0 as u32);
__init[10].nentries = (0 as u32);
__init[10].nbytes_max = (0 as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (0 as u32);
__init[11].nentries = (0 as u32);
__init[11].nbytes_max = (0 as u32);
__init[11].flags = (0 as u32);
__init[11].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca5018: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (0 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca5018: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((32 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((2 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (((8192 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca9574: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((512 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (((8 as i32)) as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (((32 as i32)) as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (((8 as i32)) as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (0 as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (((32 as i32)) as u32);
__init[9].src_sz_max = (((2048 as i32)) as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (0 as u32);
__init[10].dest_nentries = (0 as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (0 as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (0 as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca9574: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((512 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (0 as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (0 as u32);
__init[5].nentries = (0 as u32);
__init[5].nbytes_max = (0 as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((65535 as i32)) as u32);
__init[6].flags = (((64 as i32)) as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((2 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (((8192 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((65535 as i32)) as u32);
__init[8].flags = (((112 as i32)) as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (((2 as i32)) as u32);
__init[9].nentries = (((32 as i32)) as u32);
__init[9].nbytes_max = (((2048 as i32)) as u32);
__init[9].flags = (((8192 as i32)) as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (0 as u32);
__init[10].nentries = (0 as u32);
__init[10].nbytes_max = (0 as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (0 as u32);
__init[11].nentries = (0 as u32);
__init[11].nbytes_max = (0 as u32);
__init[11].flags = (0 as u32);
__init[11].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca6390: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((32 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((256 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((40 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca6390: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((2 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((4 as i32)) as u32);
__init[7].nentries = (0 as u32);
__init[7].nbytes_max = (0 as u32);
__init[7].flags = (((8 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca6490: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((64 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((256 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (((40 as i32)) as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (2048 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca6490: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((64 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((2 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((4 as i32)) as u32);
__init[7].nentries = (0 as u32);
__init[7].nbytes_max = (0 as u32);
__init[7].flags = (((8 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qca6750: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((64 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (((128 as i32)) as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((32 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (0 as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (((32 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qca6750: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (((2 as i32)) as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_qcc2072: [CE_attr; 9] = unsafe { { let mut __init: [CE_attr; 9] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((256 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((256 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (0 as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (0 as u32);
__init[5].src_sz_max = (((2048 as i32)) as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (((32 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_qcc2072: [CE_pipe_config; 9] = unsafe { { let mut __init: [CE_pipe_config; 9] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((32 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((1 as i32)) as u32);
__init[5].nentries = (0 as u32);
__init[5].nbytes_max = (((2048 as i32)) as u32);
__init[5].flags = (0 as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((3 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((16384 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init } };
    pub static mut host_lowdesc_ce_config_wlan_adrastea_nopktlog: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((256 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((64 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (((8 as i32)) as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (((8 as i32)) as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (((2048 as i32)) as u32);
__init[5].src_sz_max = (((512 as i32)) as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (0 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (0 as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (((2048 as i32)) as u32);
__init[9].dest_nentries = (((64 as i32)) as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (((2048 as i32)) as u32);
__init[10].dest_nentries = (((64 as i32)) as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (((8 as i32)) as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (((2048 as i32)) as u32);
__init[11].dest_nentries = (0 as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_lowdesc_ce_config_wlan_adrastea_nopktlog: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((64 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((2 as i32)) as u32);
__init[5].nentries = (((1024 as i32)) as u32);
__init[5].nbytes_max = (((64 as i32)) as u32);
__init[5].flags = (((8 as i32)) as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((4 as i32)) as u32);
__init[7].nentries = (0 as u32);
__init[7].nbytes_max = (0 as u32);
__init[7].flags = (((8 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((1 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((2048 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].nentries = (((32 as i32)) as u32);
__init[9].nbytes_max = (((2048 as i32)) as u32);
__init[9].flags = (0 as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (((1 as i32)) as u32);
__init[10].nentries = (((32 as i32)) as u32);
__init[10].nbytes_max = (((2048 as i32)) as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].nentries = (((32 as i32)) as u32);
__init[11].nbytes_max = (((2048 as i32)) as u32);
__init[11].flags = (((8 as i32)) as u32);
__init[11].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_adrastea: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((2048 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((2048 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (((8 as i32)) as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (((8 as i32)) as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (((2048 as i32)) as u32);
__init[5].src_sz_max = (((512 as i32)) as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (0 as u32);
__init[7].dest_nentries = (0 as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (0 as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (((2048 as i32)) as u32);
__init[9].dest_nentries = (((512 as i32)) as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (((2048 as i32)) as u32);
__init[10].dest_nentries = (((512 as i32)) as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (0 as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (((2048 as i32)) as u32);
__init[11].dest_nentries = (((512 as i32)) as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_adrastea: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((64 as i32)) as u32);
__init[2].nbytes_max = (((2048 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((2048 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((2 as i32)) as u32);
__init[5].nentries = (((1024 as i32)) as u32);
__init[5].nbytes_max = (((64 as i32)) as u32);
__init[5].flags = (((8 as i32)) as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((32 as i32)) as u32);
__init[6].nbytes_max = (((16384 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((4 as i32)) as u32);
__init[7].nentries = (0 as u32);
__init[7].nbytes_max = (0 as u32);
__init[7].flags = (((8 as i32)) as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((1 as i32)) as u32);
__init[8].nentries = (((32 as i32)) as u32);
__init[8].nbytes_max = (((2048 as i32)) as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].nentries = (((32 as i32)) as u32);
__init[9].nbytes_max = (((2048 as i32)) as u32);
__init[9].flags = (0 as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (((1 as i32)) as u32);
__init[10].nentries = (((32 as i32)) as u32);
__init[10].nbytes_max = (((2048 as i32)) as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].nentries = (((32 as i32)) as u32);
__init[11].nbytes_max = (((2048 as i32)) as u32);
__init[11].flags = (0 as u32);
__init[11].reserved = (0 as u32);
__init } };
    pub static mut host_ce_config_wlan_wcn6450: [CE_attr; 12] = unsafe { { let mut __init: [CE_attr; 12] = core::mem::zeroed();
__init[0].flags = (0 as u32);
__init[0].priority = (0 as u32);
__init[0].src_nentries = (((16 as i32)) as u32);
__init[0].src_sz_max = (((2048 as i32)) as u32);
__init[0].dest_nentries = (0 as u32);
__init[0].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].flags = (0 as u32);
__init[1].priority = (0 as u32);
__init[1].src_nentries = (0 as u32);
__init[1].src_sz_max = (((2048 as i32)) as u32);
__init[1].dest_nentries = (((512 as i32)) as u32);
__init[1].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].flags = (0 as u32);
__init[2].priority = (0 as u32);
__init[2].src_nentries = (0 as u32);
__init[2].src_sz_max = (((3520 as i32)) as u32);
__init[2].dest_nentries = (((128 as i32)) as u32);
__init[2].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].flags = (0 as u32);
__init[3].priority = (0 as u32);
__init[3].src_nentries = (((32 as i32)) as u32);
__init[3].src_sz_max = (((3520 as i32)) as u32);
__init[3].dest_nentries = (0 as u32);
__init[3].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].flags = (0 as u32);
__init[4].priority = (0 as u32);
__init[4].src_nentries = (((2048 as i32)) as u32);
__init[4].src_sz_max = (((256 as i32)) as u32);
__init[4].dest_nentries = (0 as u32);
__init[4].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].flags = (((8 as i32)) as u32);
__init[5].priority = (0 as u32);
__init[5].src_nentries = (((2048 as i32)) as u32);
__init[5].src_sz_max = (((256 as i32)) as u32);
__init[5].dest_nentries = (0 as u32);
__init[5].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[6].flags = (0 as u32);
__init[6].priority = (0 as u32);
__init[6].src_nentries = (0 as u32);
__init[6].src_sz_max = (0 as u32);
__init[6].dest_nentries = (0 as u32);
__init[6].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[7].flags = (0 as u32);
__init[7].priority = (0 as u32);
__init[7].src_nentries = (0 as u32);
__init[7].src_sz_max = (((2048 as i32)) as u32);
__init[7].dest_nentries = (((32 as i32)) as u32);
__init[7].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[8].flags = (0 as u32);
__init[8].priority = (0 as u32);
__init[8].src_nentries = (0 as u32);
__init[8].src_sz_max = (0 as u32);
__init[8].dest_nentries = (0 as u32);
__init[8].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[9].flags = (0 as u32);
__init[9].priority = (0 as u32);
__init[9].src_nentries = (0 as u32);
__init[9].src_sz_max = (0 as u32);
__init[9].dest_nentries = (0 as u32);
__init[9].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[10].flags = (0 as u32);
__init[10].priority = (0 as u32);
__init[10].src_nentries = (0 as u32);
__init[10].src_sz_max = (((2048 as i32)) as u32);
__init[10].dest_nentries = (((512 as i32)) as u32);
__init[10].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[11].flags = (0 as u32);
__init[11].priority = (0 as u32);
__init[11].src_nentries = (0 as u32);
__init[11].src_sz_max = (((2048 as i32)) as u32);
__init[11].dest_nentries = (((512 as i32)) as u32);
__init[11].reserved = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init } };
    pub static mut target_ce_config_wlan_wcn6450: [CE_pipe_config; 12] = unsafe { { let mut __init: [CE_pipe_config; 12] = core::mem::zeroed();
__init[0].pipenum = (0 as u32);
__init[0].pipedir = (((2 as i32)) as u32);
__init[0].nentries = (((32 as i32)) as u32);
__init[0].nbytes_max = (((2048 as i32)) as u32);
__init[0].flags = (0 as u32);
__init[0].reserved = (0 as u32);
__init[1].pipenum = (((1 as i32)) as u32);
__init[1].pipedir = (((1 as i32)) as u32);
__init[1].nentries = (((32 as i32)) as u32);
__init[1].nbytes_max = (((2048 as i32)) as u32);
__init[1].flags = (0 as u32);
__init[1].reserved = (0 as u32);
__init[2].pipenum = (((2 as i32)) as u32);
__init[2].pipedir = (((1 as i32)) as u32);
__init[2].nentries = (((64 as i32)) as u32);
__init[2].nbytes_max = (((3520 as i32)) as u32);
__init[2].flags = (0 as u32);
__init[2].reserved = (0 as u32);
__init[3].pipenum = (((3 as i32)) as u32);
__init[3].pipedir = (((2 as i32)) as u32);
__init[3].nentries = (((32 as i32)) as u32);
__init[3].nbytes_max = (((3520 as i32)) as u32);
__init[3].flags = (0 as u32);
__init[3].reserved = (0 as u32);
__init[4].pipenum = (((4 as i32)) as u32);
__init[4].pipedir = (((2 as i32)) as u32);
__init[4].nentries = (((256 as i32)) as u32);
__init[4].nbytes_max = (((256 as i32)) as u32);
__init[4].flags = (((8 as i32)) as u32);
__init[4].reserved = (0 as u32);
__init[5].pipenum = (((5 as i32)) as u32);
__init[5].pipedir = (((2 as i32)) as u32);
__init[5].nentries = (((256 as i32)) as u32);
__init[5].nbytes_max = (((256 as i32)) as u32);
__init[5].flags = (((8 as i32)) as u32);
__init[5].reserved = (0 as u32);
__init[6].pipenum = (((6 as i32)) as u32);
__init[6].pipedir = (((3 as i32)) as u32);
__init[6].nentries = (((1024 as i32)) as u32);
__init[6].nbytes_max = (((2048 as i32)) as u32);
__init[6].flags = (0 as u32);
__init[6].reserved = (0 as u32);
__init[7].pipenum = (((7 as i32)) as u32);
__init[7].pipedir = (((1 as i32)) as u32);
__init[7].nentries = (((32 as i32)) as u32);
__init[7].nbytes_max = (((2048 as i32)) as u32);
__init[7].flags = (0 as u32);
__init[7].reserved = (0 as u32);
__init[8].pipenum = (((8 as i32)) as u32);
__init[8].pipedir = (((1 as i32)) as u32);
__init[8].nentries = (0 as u32);
__init[8].nbytes_max = (0 as u32);
__init[8].flags = (0 as u32);
__init[8].reserved = (0 as u32);
__init[9].pipenum = (((9 as i32)) as u32);
__init[9].pipedir = (((1 as i32)) as u32);
__init[9].nentries = (((32 as i32)) as u32);
__init[9].nbytes_max = (((2048 as i32)) as u32);
__init[9].flags = (0 as u32);
__init[9].reserved = (0 as u32);
__init[10].pipenum = (((10 as i32)) as u32);
__init[10].pipedir = (((1 as i32)) as u32);
__init[10].nentries = (((32 as i32)) as u32);
__init[10].nbytes_max = (((2048 as i32)) as u32);
__init[10].flags = (0 as u32);
__init[10].reserved = (0 as u32);
__init[11].pipenum = (((11 as i32)) as u32);
__init[11].pipedir = (((1 as i32)) as u32);
__init[11].nentries = (((32 as i32)) as u32);
__init[11].nbytes_max = (((2048 as i32)) as u32);
__init[11].flags = (0 as u32);
__init[11].reserved = (0 as u32);
__init } };
}
use __globals::g_hif_debug_description;
pub use __globals::debug_hif;
use __globals::ce_int_context;
use __globals::target_shadow_reg_cfg_map;
use __globals::target_shadow_reg_cfg_epping;
use __globals::target_service_to_ce_map_wlan;
use __globals::target_service_to_ce_map_qca8074;
use __globals::target_service_to_ce_map_qca9574;
use __globals::target_service_to_ce_map_qca8074_v2;
use __globals::target_service_to_ce_map_qca6018;
use __globals::target_service_to_ce_map_qcn9000;
use __globals::target_service_to_ce_map_qca5424;
use __globals::target_service_to_ce_map_qca5332;
use __globals::target_service_to_ce_map_qca5018;
use __globals::target_service_to_ce_map_qca6290;
use __globals::target_service_to_ce_map_qca6390;
use __globals::target_service_to_ce_map_qca6490;
use __globals::target_service_to_ce_map_qca6750;
use __globals::target_service_to_ce_map_kiwi_direct_link;
use __globals::target_service_to_ce_map_kiwi;
use __globals::target_service_to_ce_map_wcn6450;
use __globals::target_service_to_ce_map_wcn7750_direct_link;
use __globals::target_service_to_ce_map_wcn7750;
use __globals::target_service_to_ce_map_qcc2072;
use __globals::target_service_to_ce_map_ar900b;
use __globals::target_shadow_reg_cfg;
use __globals::shadow_cfg_sz;
use __globals::target_service_to_ce_map_wlan_epping;
use __globals::ce_attach_register;
use __globals::host_ce_config_wlan_epping_irq;
use __globals::target_ce_config_wlan_epping;
use __globals::host_ce_config_wlan_kiwi_direct_link;
use __globals::target_ce_config_wlan_kiwi_direct_link;
use __globals::host_ce_config_wlan_kiwi;
use __globals::target_ce_config_wlan_kiwi;
use __globals::host_ce_config_wlan_wcn7750_direct_link;
use __globals::target_ce_config_wlan_wcn7750_direct_link;
use __globals::host_ce_config_wlan_wcn7750;
use __globals::target_ce_config_wlan_wcn7750;
use __globals::host_ce_config_wlan;
use __globals::target_ce_config_wlan;
use __globals::host_lowdesc_ce_cfg_wlan_ar900b_nopktlog;
use __globals::host_lowdesc_ce_cfg_wlan_ar900b;
use __globals::host_ce_config_wlan_ar900b;
use __globals::target_ce_config_wlan_ar900b;
use __globals::host_lowdesc_ce_cfg_wlan_ar9888;
use __globals::host_ce_config_wlan_ar9888;
use __globals::target_ce_config_wlan_ar9888;
use __globals::host_ce_config_wlan_qca8074_pci;
use __globals::target_ce_config_wlan_qca8074_pci;
use __globals::host_ce_config_wlan_qca8074;
use __globals::target_ce_config_wlan_qca8074;
use __globals::host_ce_config_wlan_qca6290;
use __globals::target_ce_config_wlan_qca6290;
use __globals::host_ce_config_wlan_qcn9000;
use __globals::target_ce_config_wlan_qcn9000;
use __globals::host_ce_config_wlan_qca5332;
use __globals::target_ce_config_wlan_qca5332;
use __globals::host_ce_config_wlan_qcn6122;
use __globals::target_ce_config_wlan_qcn6122;
use __globals::host_ce_config_wlan_qcn9160;
use __globals::target_ce_config_wlan_qcn9160;
use __globals::host_ce_config_wlan_qcn6432;
use __globals::target_ce_config_wlan_qcn6432;
use __globals::host_ce_config_wlan_qca5424;
use __globals::target_ce_config_wlan_qca5424;
use __globals::host_ce_config_wlan_qca5018;
use __globals::target_ce_config_wlan_qca5018;
use __globals::host_ce_config_wlan_qca9574;
use __globals::target_ce_config_wlan_qca9574;
use __globals::host_ce_config_wlan_qca6390;
use __globals::target_ce_config_wlan_qca6390;
use __globals::host_ce_config_wlan_qca6490;
use __globals::target_ce_config_wlan_qca6490;
use __globals::host_ce_config_wlan_qca6750;
use __globals::target_ce_config_wlan_qca6750;
use __globals::host_ce_config_wlan_qcc2072;
use __globals::target_ce_config_wlan_qcc2072;
use __globals::host_lowdesc_ce_config_wlan_adrastea_nopktlog;
use __globals::target_lowdesc_ce_config_wlan_adrastea_nopktlog;
use __globals::host_ce_config_wlan_adrastea;
use __globals::target_ce_config_wlan_adrastea;
use __globals::host_ce_config_wlan_wcn6450;
use __globals::target_ce_config_wlan_wcn6450;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_service_register_module: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_service_register_module ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ce_srng_based: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ce_srng_based ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_is_polled_mode_enabled: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_is_polled_mode_enabled ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_dump_ce_registers: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_dump_ce_registers ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_disable_interrupt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_disable_interrupt ; .previous");

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_trigger_dump(mut hif_ctx: *mut hif_opaque_softc, mut cmd_id: u8, mut start: bool) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    match ((((cmd_id) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if start {
                priv_start_agc(scn);
            } else {
                priv_dump_agc(scn);
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if start {
                priv_start_cap_chaninfo(scn);
            } else {
                priv_dump_chaninfo(scn);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            priv_dump_bbwatchdog(scn);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid htc dump command: %d\0".as_ptr()) as *const u8), ((b"hif_trigger_dump\0".as_ptr()) as *const u8), ((cmd_id) as i32));
            break '__kf_sw_1;
        },
    }
}

// source line 477
unsafe extern "C" fn ce_poll_timeout(mut arg: *mut core::ffi::c_void) {
    let mut CE_state: *mut CE_state = ((arg) as *mut CE_state);
    if (*(CE_state)).timer_inited {
        ce_per_engine_service((*(CE_state)).scn, (*(CE_state)).id);
        qdf_timer_mod((((&raw mut (*(CE_state)).poll_timer)) as *mut __qdf_timer_t), (10 as i32));
    }
}

// source line 487
unsafe extern "C" fn roundup_pwr2(mut n: u32) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut test_pwr2: u32 = 0 as u32;
    if (!((((n) & (((n).wrapping_sub((((1 as i32)) as u32)))))) != 0)) {
        return n;
    }
    test_pwr2 = (((4 as i32)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((29 as i32)))) { break '__kf_loop_1; }
            if ((test_pwr2) > (n)) {
                return test_pwr2;
            }
            test_pwr2 = ((test_pwr2) << (((1 as i32)) as u32));
        }
    }
    {
        {
        }
    }
    return (0 as u32);
}

// source line 1459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_select_epping_service_to_pipe_map(mut tgt_svc_map_to_use: *mut *mut service_to_pipe, mut sz_tgt_svc_map_to_use: *mut u32) {
    (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_wlan_epping))) as *mut service_to_pipe);
    (*(sz_tgt_svc_map_to_use)) = (((204u64)) as u32);
}

// source line 1479
#[inline(always)]
unsafe extern "C" fn hif_select_ce_map_qcn7605(mut tgt_svc_map_to_use: *mut *mut service_to_pipe, mut sz_tgt_svc_map_to_use: *mut u32) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCN7605 not supported\0".as_ptr()) as *const u8), ((b"hif_select_ce_map_qcn7605\0".as_ptr()) as *const u8));
}

// source line 1508
#[inline(always)]
unsafe extern "C" fn hif_set_ce_config_qcn9224(mut scn: *mut hif_softc, mut hif_state: *mut HIF_CE_state) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCN9224 not supported\0".as_ptr()) as *const u8), ((b"hif_set_ce_config_qcn9224\0".as_ptr()) as *const u8));
}

// source line 1515
#[inline(always)]
unsafe extern "C" fn hif_select_ce_map_qcn9224(mut tgt_svc_map_to_use: *mut *mut service_to_pipe, mut sz_tgt_svc_map_to_use: *mut u32) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCN9224 not supported\0".as_ptr()) as *const u8), ((b"hif_select_ce_map_qcn9224\0".as_ptr()) as *const u8));
}

// source line 1533
#[inline(always)]
unsafe extern "C" fn hif_select_service_to_pipe_map_kiwi(mut scn: *mut hif_softc, mut tgt_svc_map_to_use: *mut *mut service_to_pipe, mut sz_tgt_svc_map_to_use: *mut u32) {
    if pld_is_direct_link_supported((*((*(scn)).qdf_dev)).dev) {
        (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_kiwi_direct_link))) as *mut service_to_pipe);
        (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
    } else {
        (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_kiwi))) as *mut service_to_pipe);
        (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
    }
}

// source line 1557
#[inline(always)]
unsafe extern "C" fn hif_select_service_to_pipe_map_wcn7750(mut scn: *mut hif_softc, mut tgt_svc_map_to_use: *mut *mut service_to_pipe, mut sz_tgt_svc_map_to_use: *mut u32) {
    if pld_is_direct_link_supported((*((*(scn)).qdf_dev)).dev) {
        (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_wcn7750_direct_link))) as *mut service_to_pipe);
        (*(sz_tgt_svc_map_to_use)) = (((216u64)) as u32);
    } else {
        (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_wcn7750))) as *mut service_to_pipe);
        (*(sz_tgt_svc_map_to_use)) = (((192u64)) as u32);
    }
}

// source line 1592
unsafe extern "C" fn hif_select_service_to_pipe_map(mut scn: *mut hif_softc, mut tgt_svc_map_to_use: *mut *mut service_to_pipe, mut sz_tgt_svc_map_to_use: *mut u32) {
    let mut mode: u32 = hif_get_conparam(scn);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut tgt_info: *mut hif_target_info = (((&raw mut (*(scn)).target_info)) as *mut hif_target_info);
    if ((mode) == ((((8 as i32)) as u32))) {
        hif_select_epping_service_to_pipe_map(tgt_svc_map_to_use, sz_tgt_svc_map_to_use);
    } else {
        match (((*(tgt_info)).target_type) as i128) {
            22 => '__kf_sw_1: {
                hif_select_ce_map_qcn7605(tgt_svc_map_to_use, sz_tgt_svc_map_to_use);
                break '__kf_sw_1;
            },
            9 | 15 | 17 | 7 | 10 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_ar900b))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((204u64)) as u32);
                break '__kf_sw_1;
            },
            21 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca6290))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            23 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca6390))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            27 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca6490))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((192u64)) as u32);
                break '__kf_sw_1;
            },
            28 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca6750))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            40 => '__kf_sw_1: {
                hif_select_service_to_pipe_map_wcn7750(scn, tgt_svc_map_to_use, sz_tgt_svc_map_to_use);
                break '__kf_sw_1;
            },
            42 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qcc2072))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            31 | 34 | 37 => '__kf_sw_1: {
                hif_select_service_to_pipe_map_kiwi(scn, tgt_svc_map_to_use, sz_tgt_svc_map_to_use);
                break '__kf_sw_1;
            },
            38 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_wcn6450))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            20 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca8074))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((240u64)) as u32);
                break '__kf_sw_1;
            },
            24 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca8074_v2))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            33 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca9574))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            25 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca6018))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            26 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qcn9000))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            32 => '__kf_sw_1: {
                hif_select_ce_map_qcn9224(tgt_svc_map_to_use, sz_tgt_svc_map_to_use);
                break '__kf_sw_1;
            },
            35 | 39 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca5332))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            41 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca5424))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            29 | 30 | 36 => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_qca5018))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((0u64)) as u32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                (*(tgt_svc_map_to_use)) = (((&raw mut (target_service_to_ce_map_wlan))) as *mut service_to_pipe);
                (*(sz_tgt_svc_map_to_use)) = (((216u64)) as u32);
                break '__kf_sw_1;
            },
        }
    }
    (*(hif_state)).tgt_svc_map = (*(tgt_svc_map_to_use));
    (*(hif_state)).sz_tgt_svc_map = (({ let __a: u64 = (((*(sz_tgt_svc_map_to_use))) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
}

// source line 1737
unsafe extern "C" fn ce_mark_datapath(mut ce_state: *mut CE_state) -> bool {
    let mut svc_map: *mut service_to_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut service_to_pipe);
    let mut map_sz: u32 = 0 as u32;
    let mut map_len: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut rc: bool = ((0 as i32)) != 0;
    if !(ce_state).is_null() {
        hif_select_service_to_pipe_map((*(ce_state)).scn, (((&raw mut (svc_map))) as *mut *mut service_to_pipe), (((&raw mut (map_sz))) as *mut u32));
        map_len = (({ let __a: u64 = ((map_sz) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (map_len))) { break '__kf_loop_1; }
                if ((((((*(svc_map).wrapping_offset((i) as isize))).pipenum) == ((*(ce_state)).id))) && (((((((((*(svc_map).wrapping_offset((i) as isize))).service_id) == ((((768 as i32)) as u32)))) || (((((*(svc_map).wrapping_offset((i) as isize))).service_id) == ((((769 as i32)) as u32)))))) || (((((*(svc_map).wrapping_offset((i) as isize))).service_id) == ((((770 as i32)) as u32))))))) {
                    if ((((*(svc_map).wrapping_offset((i) as isize))).pipedir) == ((((1 as i32)) as u32))) {
                        (*(ce_state)).htt_rx_data = ((1 as i32)) != 0;
                    } else {
                        (*(ce_state)).htt_tx_data = ((1 as i32)) != 0;
                    }
                    rc = ((1 as i32)) != 0;
                }
            }
        }
    }
    return rc;
}

// source line 1766
unsafe extern "C" fn ce_update_msi_batch_intr_flags(mut ce_state: *mut CE_state) {
}

// source line 1770
#[inline(always)]
unsafe extern "C" fn ce_update_wrt_idx_offset(mut scn: *mut hif_softc, mut ce_state: *mut CE_state, mut attr: *mut CE_attr) {
}

// source line 1889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_max_wmi_ep(mut hif_ctx: *mut hif_opaque_softc) -> u8 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut svc_map: *mut service_to_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut service_to_pipe);
    let mut map_sz: u32 = 0 as u32;
    let mut map_len: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut wmi_ep_count: u8 = (0 as u8);
    hif_select_service_to_pipe_map(scn, (((&raw mut (svc_map))) as *mut *mut service_to_pipe), (((&raw mut (map_sz))) as *mut u32));
    map_len = (({ let __a: u64 = ((map_sz) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (map_len))) { break '__kf_loop_1; }
            if ((((((*(svc_map).wrapping_offset((i) as isize))).pipedir) == ((((2 as i32)) as u32)))) && (((((((((*(svc_map).wrapping_offset((i) as isize))).service_id) == ((((256 as i32)) as u32)))) || (((((*(svc_map).wrapping_offset((i) as isize))).service_id) == ((((261 as i32)) as u32)))))) || (((((*(svc_map).wrapping_offset((i) as isize))).service_id) == ((((262 as i32)) as u32))))))) {
                { let __old = wmi_ep_count; let __nv = (__old).wrapping_add(1); wmi_ep_count = __nv; __old };
            }
        }
    }
    return wmi_ep_count;
}

// source line 1923
unsafe extern "C" fn ce_ring_test_initial_indexes(mut ce_id: i32, mut ring: *mut CE_ring_state, mut r#type: *mut u8) {
    if (((((*(ring)).write_index) != ((0 as u32)))) || ((((*(ring)).sw_index) != ((0 as u32))))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ce %d, %s, initial sw_index = %d, initial write_index =%d\0".as_ptr()) as *const u8), ((b"ce_ring_test_initial_indexes\0".as_ptr()) as *const u8), ce_id, r#type, (*(ring)).sw_index, (*(ring)).write_index);
    }
    if (((*(ring)).write_index) != ((*(ring)).sw_index)) {
        {
        }
    }
}

// source line 2016
unsafe extern "C" fn ce_alloc_desc_ring(mut scn: *mut hif_softc, mut CE_id: u32, mut base_addr: *mut u64, mut ce_ring: *mut CE_ring_state, mut nentries: u32, mut desc_size: u32) -> u32 {
    (*(ce_ring)).base_addr_owner_space_unaligned = hif_mem_alloc_consistent_unaligned(scn, ((((((nentries).wrapping_mul(desc_size))).wrapping_add((((8 as i32)) as u32)))) as u64), base_addr, (*(ce_ring)).hal_ring_type, (((&raw mut (*(ce_ring)).is_ring_prealloc)) as *mut u8));
    if (!(!((*(ce_ring)).base_addr_owner_space_unaligned).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate DMA memory for ce ring id: %u\0".as_ptr()) as *const u8), ((b"ce_alloc_desc_ring\0".as_ptr()) as *const u8), CE_id);
        return (((2 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2038
unsafe extern "C" fn ce_free_desc_ring(mut scn: *mut hif_softc, mut CE_id: u32, mut ce_ring: *mut CE_ring_state, mut desc_size: u32) {
    hif_mem_free_consistent_unaligned(scn, (((((((*(ce_ring)).nentries).wrapping_mul(desc_size))).wrapping_add((((8 as i32)) as u32)))) as u64), (*(ce_ring)).base_addr_owner_space_unaligned, (*(ce_ring)).base_addr_CE_space, (0 as u64), (*(ce_ring)).is_ring_prealloc);
    (*(ce_ring)).base_addr_owner_space_unaligned = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 2057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_service_register_module(mut target_type: u32, mut ce_attach: Option<unsafe extern "C" fn() -> *mut ce_ops>) {
    if ((target_type) < ((((2 as i32)) as u32))) {
        (*((((&raw mut (ce_attach_register))) as *mut Option<unsafe extern "C" fn() -> *mut ce_ops>)).wrapping_offset((target_type) as isize)) = ce_attach;
    }
}

// source line 2077
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_srng_based(mut scn: *mut hif_softc) -> bool {
    let mut hif_hdl: *mut hif_opaque_softc = ((scn) as *mut hif_opaque_softc);
    let mut tgt_info: *mut hif_target_info = hif_get_target_info_handle(hif_hdl);
    match (((*(tgt_info)).target_type) as i128) {
        20 | 24 | 21 | 23 | 27 | 28 | 25 | 26 | 30 | 36 | 29 | 31 | 34 | 37 | 32 | 33 | 35 | 39 | 40 | 41 | 42 => '__kf_sw_1: {
            return ((1 as i32)) != 0;
        },
        _ => '__kf_sw_1: {
            return ((0 as i32)) != 0;
        },
    }
    return ((0 as i32)) != 0;
}

// source line 2113
unsafe extern "C" fn ce_services_attach(mut scn: *mut hif_softc) -> *mut ce_ops {
    let mut ops: *mut ce_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_ops);
    if ce_srng_based(scn) {
        if ((*((((&raw mut (ce_attach_register))) as *mut Option<unsafe extern "C" fn() -> *mut ce_ops>)).wrapping_offset(((1 as i32)) as isize))).is_some() {
            ops = (((*((((&raw mut (ce_attach_register))) as *mut Option<unsafe extern "C" fn() -> *mut ce_ops>)).wrapping_offset(((1 as i32)) as isize))).unwrap_unchecked())();
        }
    } else {
        if ((*((((&raw mut (ce_attach_register))) as *mut Option<unsafe extern "C" fn() -> *mut ce_ops>)).wrapping_offset(((0 as i32)) as isize))).is_some() {
            ops = (((*((((&raw mut (ce_attach_register))) as *mut Option<unsafe extern "C" fn() -> *mut ce_ops>)).wrapping_offset(((0 as i32)) as isize))).unwrap_unchecked())();
        }
    }
    return ops;
}

// source line 2138
unsafe extern "C" fn hif_prepare_hal_shadow_register_cfg(mut scn: *mut hif_softc, mut shadow_config: *mut *mut pld_shadow_reg_v2_cfg, mut num_shadow_registers_configured: *mut i32) {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    (((*((*(hif_state)).ce_services)).ce_prepare_shadow_register_v2_cfg).unwrap_unchecked())(scn, shadow_config, num_shadow_registers_configured);
    return;
}

// source line 2151
#[inline(always)]
unsafe extern "C" fn hif_prepare_hal_shadow_reg_cfg_v3(mut scn: *mut hif_softc, mut cfg: *mut pld_wlan_enable_cfg) {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    if (!(((*((*(hif_state)).ce_services)).ce_prepare_shadow_register_v3_cfg).is_some())) {
        return;
    }
    (((*((*(hif_state)).ce_services)).ce_prepare_shadow_register_v3_cfg).unwrap_unchecked())(scn, (((&raw mut (*(cfg)).shadow_reg_v3_cfg)) as *mut *mut pld_shadow_reg_v3_cfg), (((((&raw mut (*(cfg)).num_shadow_reg_v3_cfg)) as *mut u32)) as *mut i32));
}

// source line 2171
#[inline(always)]
unsafe extern "C" fn ce_get_desc_size(mut scn: *mut hif_softc, mut ring_type: u8) -> u32 {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    return (((*((*(hif_state)).ce_services)).ce_get_desc_size).unwrap_unchecked())(ring_type);
}

// source line 2180
#[inline(always)]
unsafe extern "C" fn ce_ring_type_to_hal_ring_type(mut ce_ring_type: u32) -> i32 {
    match ((ce_ring_type) as i128) {
        0 => '__kf_sw_1: {
            return (8 as i32);
        },
        1 => '__kf_sw_1: {
            return (9 as i32);
        },
        2 => '__kf_sw_1: {
            return (10 as i32);
        },
        _ => '__kf_sw_1: {
            return ((22 as i32)).wrapping_neg();
        },
    }
    0 as i32
}

// source line 2199
unsafe extern "C" fn ce_alloc_ring_state(mut CE_state: *mut CE_state, mut ring_type: u8, mut nentries: u32) -> *mut CE_ring_state {
    let mut ce_nbytes: u32 = 0 as u32;
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut base_addr: u64 = 0 as u64;
    let mut ce_ring: *mut CE_ring_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
    let mut desc_size: u32 = 0 as u32;
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    ce_nbytes = (((((136u64)).wrapping_add(((((nentries) as u64)).wrapping_mul((8u64)))))) as u32);
    ptr = ((__qdf_mem_malloc(((ce_nbytes) as u64), ((b"ce_alloc_ring_state\0".as_ptr()) as *const u8), (((2211 as i32)) as u32))) as *mut u8);
    if (!(!(ptr).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
    }
    ce_ring = ((ptr) as *mut CE_ring_state);
    { let __old = ptr; let __nv = __old.wrapping_offset(((136u64)) as isize); ptr = __nv; __nv };
    (*(ce_ring)).nentries = nentries;
    (*(ce_ring)).nentries_mask = ((nentries).wrapping_sub((((1 as i32)) as u32)));
    (*(ce_ring)).low_water_mark_nentries = (0 as u32);
    (*(ce_ring)).high_water_mark_nentries = nentries;
    (*(ce_ring)).per_transfer_context = ((ptr) as *mut *mut core::ffi::c_void);
    (*(ce_ring)).hal_ring_type = ((ce_ring_type_to_hal_ring_type(((ring_type) as u32))) as u32);
    desc_size = ce_get_desc_size(scn, ring_type);
    if ((ce_alloc_desc_ring(scn, (*(CE_state)).id, (((&raw mut (base_addr))) as *mut u64), ce_ring, nentries, desc_size)) != ((0 as u32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ring has no DMA mem\0".as_ptr()) as *const u8), ((b"ce_alloc_ring_state\0".as_ptr()) as *const u8));
        __qdf_mem_free(((ce_ring) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
    }
    (*(ce_ring)).base_addr_CE_space_unaligned = base_addr;
    qdf_mem_zero((*(ce_ring)).base_addr_owner_space_unaligned, ((((nentries).wrapping_mul(desc_size))).wrapping_add((((8 as i32)) as u32))));
    if ((((*(ce_ring)).base_addr_CE_space_unaligned) & ((((7 as i32)) as u64)))) != 0 {
        (*(ce_ring)).base_addr_CE_space = (((((((*(ce_ring)).base_addr_CE_space_unaligned).wrapping_add((((8 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) & ((((!((7 as i32)))) as u64)));
        (*(ce_ring)).base_addr_owner_space = (((((((((((*(ce_ring)).base_addr_owner_space_unaligned) as u64)).wrapping_add((((8 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) & ((((!((7 as i32)))) as u64)))) as *mut core::ffi::c_void);
    } else {
        (*(ce_ring)).base_addr_CE_space = (*(ce_ring)).base_addr_CE_space_unaligned;
        (*(ce_ring)).base_addr_owner_space = (*(ce_ring)).base_addr_owner_space_unaligned;
    }
    return ce_ring;
}

// source line 2267
unsafe extern "C" fn ce_ring_setup(mut scn: *mut hif_softc, mut ring_type: u8, mut ce_id: u32, mut ring: *mut CE_ring_state, mut attr: *mut CE_attr) -> i32 {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    return (((*((*(hif_state)).ce_services)).ce_ring_setup).unwrap_unchecked())(scn, ring_type, ce_id, ring, attr);
}

// source line 2277
unsafe extern "C" fn ce_srng_cleanup(mut scn: *mut hif_softc, mut CE_state: *mut CE_state, mut ring_type: u8) {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    if ((*((*(hif_state)).ce_services)).ce_srng_cleanup).is_some() {
        (((*((*(hif_state)).ce_services)).ce_srng_cleanup).unwrap_unchecked())(scn, CE_state, ring_type);
    }
}

// source line 2287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_bus_early_suspend(mut scn: *mut hif_softc) -> i32 {
    let mut ul_pipe: u8 = 0 as u8;
    let mut dl_pipe: u8 = 0 as u8;
    let mut ce_id: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut ul_is_polled: i32 = 0 as i32;
    let mut dl_is_polled: i32 = 0 as i32;
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    status = hif_map_service_to_pipe((((&raw mut (*(scn)).osc)) as *mut hif_opaque_softc), (((256 as i32)) as u16), (((&raw mut (ul_pipe))) as *mut u8), (((&raw mut (dl_pipe))) as *mut u8), (((&raw mut (ul_is_polled))) as *mut i32), (((&raw mut (dl_is_polled))) as *mut i32));
    if (status) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pipe_mapping failure\0".as_ptr()) as *const u8), ((b"hif_ce_bus_early_suspend\0".as_ptr()) as *const u8));
        return status;
    }
    {
        ce_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ce_id; let __nv = (__old).wrapping_add(1); ce_id = __nv; __old }; }
            if !(((((ce_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            if ((ce_id) == (((ul_pipe) as i32))) {
                continue '__kf_loop_1;
            }
            if ((ce_id) == (((dl_pipe) as i32))) {
                continue '__kf_loop_1;
            }
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((ce_id) as isize))) as *mut CE_state);
            qdf_spin_lock_bh((((&raw mut (*(ce_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"hif_ce_bus_early_suspend\0".as_ptr()) as *const u8));
            if (((*(ce_state)).state) == ((((2 as i32)) as u32))) {
                (*(ce_state)).state = (((1 as i32)) as u32);
            }
            qdf_spin_unlock_bh((((&raw mut (*(ce_state)).ce_index_lock)) as *mut qdf_spinlock));
        }
    }
    return status;
}

// source line 2317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_bus_late_resume(mut scn: *mut hif_softc) -> i32 {
    let mut ce_id: i32 = 0 as i32;
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut write_index: i32 = (0 as i32);
    let mut index_updated: bool = false;
    {
        ce_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ce_id; let __nv = (__old).wrapping_add(1); ce_id = __nv; __old }; }
            if !(((((ce_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((ce_id) as isize))) as *mut CE_state);
            qdf_spin_lock_bh((((&raw mut (*(ce_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"hif_ce_bus_late_resume\0".as_ptr()) as *const u8));
            if (((*(ce_state)).state) == ((((3 as i32)) as u32))) {
                write_index = (((*((*(ce_state)).src_ring)).write_index) as i32);
                iowrite32(((write_index) as u32), ((((((*(scn)).mem) as *mut u8).wrapping_offset(((((*(ce_state)).ctrl_addr).wrapping_add((*((*(scn)).targetdef)).d_SR_WR_INDEX_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                (*(ce_state)).state = (((2 as i32)) as u32);
                index_updated = ((1 as i32)) != 0;
            } else {
                index_updated = ((0 as i32)) != 0;
            }
            if (((*(ce_state)).state) == ((((1 as i32)) as u32))) {
                (*(ce_state)).state = (((2 as i32)) as u32);
            }
            qdf_spin_unlock_bh((((&raw mut (*(ce_state)).ce_index_lock)) as *mut qdf_spinlock));
            if index_updated {
                hif_record_ce_desc_event(scn, ce_id, (((11 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), write_index, (0 as i32));
            }
        }
    }
    return (0 as i32);
}

// source line 2359
unsafe extern "C" fn ce_oom_recovery(mut context: *mut core::ffi::c_void) {
    let mut ce_state: *mut CE_state = ((context) as *mut CE_state);
    let mut scn: *mut hif_softc = (*(ce_state)).scn;
    let mut ce_softc: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut pipe_info: *mut HIF_CE_pipe_info = (((((((&raw mut (*(ce_softc)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset(((*(ce_state)).id) as isize))) as *mut HIF_CE_pipe_info);
    hif_post_recv_buffers_for_pipe(pipe_info);
    qdf_atomic_dec((((&raw mut (*(scn)).active_oom_work_cnt)) as *mut atomic_t));
}

// source line 2584
unsafe extern "C" fn __hif_ce_desc_history_log_register(mut scn: *mut hif_softc) {
}

// source line 2588
unsafe extern "C" fn __hif_ce_desc_history_log_unregister() {
}

// source line 2591
#[inline(always)]
unsafe extern "C" fn alloc_mem_ce_debug_history(mut scn: *mut hif_softc, mut CE_id: u32, mut src_nentries: u32) -> u32 {
    return (0 as u32);
}

// source line 2598
#[inline(always)]
unsafe extern "C" fn free_mem_ce_debug_history(mut scn: *mut hif_softc, mut CE_id: u32) {
}

// source line 2683
#[inline(always)]
unsafe extern "C" fn reset_ce_debug_history(mut scn: *mut hif_softc) {
}

// source line 2686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_enable_polling(mut cestate: *mut core::ffi::c_void) {
    let mut CE_state: *mut CE_state = ((cestate) as *mut CE_state);
    if ((!(CE_state).is_null()) && (((((*(CE_state)).attr_flags) & ((((16 as i32)) as u32)))) != 0)) {
        (*(CE_state)).timer_inited = ((1 as i32)) != 0;
    }
}

// source line 2694
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_disable_polling(mut cestate: *mut core::ffi::c_void) {
    let mut CE_state: *mut CE_state = ((cestate) as *mut CE_state);
    if ((!(CE_state).is_null()) && (((((*(CE_state)).attr_flags) & ((((16 as i32)) as u32)))) != 0)) {
        (*(CE_state)).timer_inited = ((0 as i32)) != 0;
    }
}

// source line 2714
#[inline(always)]
unsafe extern "C" fn ce_ring_dump_register_region(mut CE_state: *mut CE_state, mut CE_id: u32) {
    let mut ce_ring: *mut CE_ring_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
    let mut ce: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut CE_ring_state: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut srng: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    snprintf((((&raw mut (ce))) as *mut u8), (((50 as i32)) as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"ce_\0".as_ptr()) as *mut u8), CE_id);
    qdf_ssr_driver_dump_register_region((((&raw mut (ce))) as *mut u8), ((CE_state) as *mut core::ffi::c_void), (312u64));
    if !((*(CE_state)).status_ring).is_null() {
        ce_ring = (*(CE_state)).status_ring;
        snprintf((((&raw mut (CE_ring_state))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (ce))) as *mut u8), ((b"_status_ring\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_register_region((((&raw mut (CE_ring_state))) as *mut u8), ((ce_ring) as *mut core::ffi::c_void), (136u64));
        snprintf((((&raw mut (srng))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (CE_ring_state))) as *mut u8), ((b"_ctx\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_register_region((((&raw mut (srng))) as *mut u8), (*(ce_ring)).srng_ctx, (240u64));
    }
    if !((*(CE_state)).dest_ring).is_null() {
        ce_ring = (*(CE_state)).dest_ring;
        snprintf((((&raw mut (CE_ring_state))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (ce))) as *mut u8), ((b"_dest_ring\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_register_region((((&raw mut (CE_ring_state))) as *mut u8), ((ce_ring) as *mut core::ffi::c_void), (136u64));
        snprintf((((&raw mut (srng))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (CE_ring_state))) as *mut u8), ((b"_ctx\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_register_region((((&raw mut (srng))) as *mut u8), (*(ce_ring)).srng_ctx, (240u64));
    }
    if !((*(CE_state)).src_ring).is_null() {
        ce_ring = (*(CE_state)).src_ring;
        snprintf((((&raw mut (CE_ring_state))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (ce))) as *mut u8), ((b"_src_ring\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_register_region((((&raw mut (CE_ring_state))) as *mut u8), ((ce_ring) as *mut core::ffi::c_void), (136u64));
        snprintf((((&raw mut (srng))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (CE_ring_state))) as *mut u8), ((b"_ctx\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_register_region((((&raw mut (srng))) as *mut u8), (*(ce_ring)).srng_ctx, (240u64));
    }
}

// source line 2770
#[inline(always)]
unsafe extern "C" fn ce_ring_dump_unregister_region(mut CE_state: *mut CE_state, mut CE_id: u32) {
    let mut ce: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut CE_ring_state: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut srng: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    snprintf((((&raw mut (ce))) as *mut u8), (((50 as i32)) as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"ce_\0".as_ptr()) as *mut u8), CE_id);
    qdf_ssr_driver_dump_unregister_region((((&raw mut (ce))) as *mut u8));
    if !((*(CE_state)).status_ring).is_null() {
        snprintf((((&raw mut (CE_ring_state))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (ce))) as *mut u8), ((b"_status_ring\0".as_ptr()) as *mut u8));
        snprintf((((&raw mut (srng))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (CE_ring_state))) as *mut u8), ((b"_ctx\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_unregister_region((((&raw mut (CE_ring_state))) as *mut u8));
        qdf_ssr_driver_dump_unregister_region((((&raw mut (srng))) as *mut u8));
    }
    if !((*(CE_state)).dest_ring).is_null() {
        snprintf((((&raw mut (CE_ring_state))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (ce))) as *mut u8), ((b"_dest_ring\0".as_ptr()) as *mut u8));
        snprintf((((&raw mut (srng))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (CE_ring_state))) as *mut u8), ((b"_ctx\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_unregister_region((((&raw mut (CE_ring_state))) as *mut u8));
        qdf_ssr_driver_dump_unregister_region((((&raw mut (srng))) as *mut u8));
    }
    if !((*(CE_state)).src_ring).is_null() {
        snprintf((((&raw mut (CE_ring_state))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (ce))) as *mut u8), ((b"_src_ring\0".as_ptr()) as *mut u8));
        snprintf((((&raw mut (srng))) as *mut u8), (((50 as i32)) as u64), ((b"%s%s\0".as_ptr()) as *const u8), (((&raw mut (CE_ring_state))) as *mut u8), ((b"_ctx\0".as_ptr()) as *mut u8));
        qdf_ssr_driver_dump_unregister_region((((&raw mut (CE_ring_state))) as *mut u8));
        qdf_ssr_driver_dump_unregister_region((((&raw mut (srng))) as *mut u8));
    }
}

// source line 2890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_init(mut scn: *mut hif_softc, mut CE_id: u32, mut attr: *mut CE_attr) -> *mut CE_handle {
    let mut CE_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut ctrl_addr: u32 = 0 as u32;
    let mut nentries: u32 = 0 as u32;
    let mut malloc_CE_state: bool = false;
    let mut malloc_src_ring: bool = false;
    let mut status: i32 = 0 as i32;
    let mut mem_status: u32 = 0 as u32;
    let mut src_ring: *mut CE_ring_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
    let mut dest_ring: *mut CE_ring_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
    '__lbl_error_no_dma_mem: {
        '__lbl_error_target_access: {
            malloc_CE_state = ((0 as i32)) != 0;
            malloc_src_ring = ((0 as i32)) != 0;
            mem_status = (0 as u32);
            {
                if (!(((CE_id) < ((*(scn)).ce_count)))) {
                }
            }
            ctrl_addr = (((*((*(scn)).target_ce_def)).d_CE0_BASE_ADDRESS).wrapping_add((((((*((*(scn)).target_ce_def)).d_CE1_BASE_ADDRESS).wrapping_sub((*((*(scn)).target_ce_def)).d_CE0_BASE_ADDRESS))).wrapping_mul(CE_id))));
            CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize))) as *mut CE_state);
            if (!(!(CE_state).is_null())) {
                CE_state = ((__qdf_mem_malloc((312u64), ((b"ce_init\0".as_ptr()) as *const u8), (((2907 as i32)) as u32))) as *mut CE_state);
                if (!(!(CE_state).is_null())) {
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
                }
                malloc_CE_state = ((1 as i32)) != 0;
                qdf_spinlock_create((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock), ((b"ce_init\0".as_ptr()) as *const u8), (2912 as i32));
                (*(CE_state)).id = CE_id;
                (*(CE_state)).ctrl_addr = ctrl_addr;
                (*(CE_state)).state = (((2 as i32)) as u32);
                (*(CE_state)).attr_flags = (*(attr)).flags;
            }
            (*(CE_state)).scn = scn;
            (*(CE_state)).service = Some(ce_engine_service_reg);
            qdf_atomic_init((((&raw mut (*(CE_state)).rx_pending)) as *mut atomic_t));
            if (!(!(attr).is_null())) {
                return ((CE_state) as *mut CE_handle);
            }
            if ((*(CE_state)).src_sz_max) != 0 {
                if (!((((*(CE_state)).src_sz_max) == ((*(attr)).src_sz_max)))) {
                }
            } else {
                (*(CE_state)).src_sz_max = (*(attr)).src_sz_max;
            }
            ce_init_ce_desc_event_log(scn, ((CE_id) as i32), (((((*(attr)).src_nentries).wrapping_add((*(attr)).dest_nentries))) as i32));
            nentries = (*(attr)).src_nentries;
            if (nentries) != 0 {
                nentries = roundup_pwr2(nentries);
                if !((*(CE_state)).src_ring).is_null() {
                    {
                        if (!((((*((*(CE_state)).src_ring)).nentries) == (nentries)))) {
                        }
                    }
                } else {
                    src_ring = { let __lp = ((&raw mut (*(CE_state)).src_ring)) as *mut *mut CE_ring_state; let __v: *mut CE_ring_state = ce_alloc_ring_state(CE_state, (0 as u8), nentries); *__lp = __v; __v };
                    if (!(!(src_ring).is_null())) {
                        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: src ring has no mem\0".as_ptr()) as *const u8), ((b"ce_init\0".as_ptr()) as *const u8));
                        if malloc_CE_state {
                            __qdf_mem_free(((CE_state) as *mut core::ffi::c_void));
                            malloc_CE_state = ((0 as i32)) != 0;
                        }
                        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
                    }
                    malloc_src_ring = ((1 as i32)) != 0;
                    (*(src_ring)).shadow_base_unaligned = ((__qdf_mem_malloc(((((((nentries) as u64)).wrapping_mul((8u64)))).wrapping_add((((8 as i32)) as u64))), ((b"ce_init\0".as_ptr()) as *const u8), (((2977 as i32)) as u32))) as *mut u8);
                    if (!(!((*(src_ring)).shadow_base_unaligned).is_null())) {
                        break '__lbl_error_no_dma_mem;
                    }
                    (*(src_ring)).shadow_base = (((((((((((*(src_ring)).shadow_base_unaligned) as u64)).wrapping_add((((8 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)))) & ((((!((7 as i32)))) as u64)))) as *mut CE_src_desc);
                    status = ce_ring_setup(scn, (0 as u8), CE_id, src_ring, attr);
                    if ((status) < ((0 as i32))) {
                        break '__lbl_error_target_access;
                    }
                    ce_ring_test_initial_indexes(((CE_id) as i32), src_ring, ((b"src_ring\0".as_ptr()) as *mut u8));
                    if ((((*(CE_state)).attr_flags) & ((((16 as i32)) as u32)))) != 0 {
                        qdf_timer_init((((*(scn)).qdf_dev) as *mut core::ffi::c_void), (((&raw mut (*(CE_state)).poll_timer)) as *mut __qdf_timer_t), Some(ce_poll_timeout), ((CE_state) as *mut core::ffi::c_void), (((1 as i32)) as u32));
                        ce_enable_polling(((CE_state) as *mut core::ffi::c_void));
                        qdf_timer_mod((((&raw mut (*(CE_state)).poll_timer)) as *mut __qdf_timer_t), (10 as i32));
                    }
                }
            }
            nentries = (*(attr)).dest_nentries;
            if (nentries) != 0 {
                nentries = roundup_pwr2(nentries);
                if !((*(CE_state)).dest_ring).is_null() {
                    {
                        if (!((((*((*(CE_state)).dest_ring)).nentries) == (nentries)))) {
                        }
                    }
                } else {
                    dest_ring = { let __lp = ((&raw mut (*(CE_state)).dest_ring)) as *mut *mut CE_ring_state; let __v: *mut CE_ring_state = ce_alloc_ring_state(CE_state, (((1 as i32)) as u8), nentries); *__lp = __v; __v };
                    if (!(!(dest_ring).is_null())) {
                        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dest ring has no mem\0".as_ptr()) as *const u8), ((b"ce_init\0".as_ptr()) as *const u8));
                        break '__lbl_error_no_dma_mem;
                    }
                    status = ce_ring_setup(scn, (((1 as i32)) as u8), CE_id, dest_ring, attr);
                    if ((status) < ((0 as i32))) {
                        break '__lbl_error_target_access;
                    }
                    ce_ring_test_initial_indexes(((CE_id) as i32), dest_ring, ((b"dest_ring\0".as_ptr()) as *mut u8));
                    if ce_srng_based((*(CE_state)).scn) {
                        (*(CE_state)).status_ring = ce_alloc_ring_state(CE_state, (((2 as i32)) as u8), nentries);
                        if (!(!((*(CE_state)).status_ring).is_null())) {
                            __qdf_mem_free((((*(CE_state)).dest_ring) as *mut core::ffi::c_void));
                            if malloc_src_ring {
                                __qdf_mem_free((((*(CE_state)).src_ring) as *mut core::ffi::c_void));
                                (*(CE_state)).src_ring = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_ring_state);
                                malloc_src_ring = ((0 as i32)) != 0;
                            }
                            if malloc_CE_state {
                                (*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                __qdf_mem_free(((CE_state) as *mut core::ffi::c_void));
                                malloc_CE_state = ((0 as i32)) != 0;
                            }
                            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
                        }
                        status = ce_ring_setup(scn, (((2 as i32)) as u8), CE_id, (*(CE_state)).status_ring, attr);
                        if ((status) < ((0 as i32))) {
                            break '__lbl_error_target_access;
                        }
                    }
                    if ((((*(CE_state)).attr_flags) & ((((16 as i32)) as u32)))) != 0 {
                        qdf_timer_init((((*(scn)).qdf_dev) as *mut core::ffi::c_void), (((&raw mut (*(CE_state)).poll_timer)) as *mut __qdf_timer_t), Some(ce_poll_timeout), ((CE_state) as *mut core::ffi::c_void), (((1 as i32)) as u32));
                        ce_enable_polling(((CE_state) as *mut core::ffi::c_void));
                        qdf_timer_mod((((&raw mut (*(CE_state)).poll_timer)) as *mut __qdf_timer_t), (10 as i32));
                    }
                }
            }
            if (!(ce_srng_based(scn))) {
                if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
                    break '__lbl_error_target_access;
                }
                iowrite32(((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_MISC_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) | ((((((((((((*((*(scn)).target_ce_def)).d_MISC_IS_AXI_ERR_MASK) | ((*((*(scn)).target_ce_def)).d_MISC_IS_DST_ADDR_ERR_MASK))) | ((*((*(scn)).target_ce_def)).d_MISC_IS_SRC_LEN_ERR_MASK))) | ((*((*(scn)).target_ce_def)).d_MISC_IS_DST_MAX_LEN_VIO_MASK))) | ((*((*(scn)).target_ce_def)).d_MISC_IS_DST_RING_OVERFLOW_MASK))) | ((*((*(scn)).target_ce_def)).d_MISC_IS_SRC_RING_OVERFLOW_MASK)))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_MISC_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                if ((hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0)) < ((0 as i32))) {
                    break '__lbl_error_target_access;
                }
            }
            qdf_create_work((((*(scn)).qdf_dev) as *mut core::ffi::c_void), (((&raw mut (*(CE_state)).oom_allocation_work)) as *mut __qdf_work_t), Some(ce_oom_recovery), ((CE_state) as *mut core::ffi::c_void));
            ce_mark_datapath(CE_state);
            (*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize)) = ((CE_state) as *mut core::ffi::c_void);
            ce_ring_dump_register_region(CE_state, CE_id);
            mem_status = alloc_mem_ce_debug_history(scn, CE_id, (*(attr)).src_nentries);
            if ((mem_status) != ((0 as u32))) {
                break '__lbl_error_target_access;
            }
            ce_update_msi_batch_intr_flags(CE_state);
            ce_update_wrt_idx_offset(scn, CE_state, attr);
            return ((CE_state) as *mut CE_handle);
        } // label: error_target_access
    } // label: error_no_dma_mem
    ce_fini(((CE_state) as *mut CE_handle));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle)
}

// source line 3117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_desc_history_log_register(mut scn: *mut hif_softc) {
    __hif_ce_desc_history_log_register(scn);
}

// source line 3131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_is_polled_mode_enabled(mut hif_ctx: *mut hif_opaque_softc) -> bool {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut attr: *mut CE_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_attr);
    let mut id: i32 = 0 as i32;
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((((id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            attr = (((((*(hif_state)).host_ce_config).wrapping_offset((id) as isize))) as *mut CE_attr);
            if ((((!(attr).is_null()) && (((*(attr)).dest_nentries) != 0))) && ((!(((((*(attr)).flags) & ((((16 as i32)) as u32)))) != 0)))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 3148
unsafe extern "C" fn hif_get_pktlog_ce_num(mut scn: *mut hif_softc) -> i32 {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut id: i32 = 0 as i32;
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
            if !(((id) < ((*(hif_state)).sz_tgt_svc_map))) { break '__kf_loop_1; }
            if ((((*((*(hif_state)).tgt_svc_map).wrapping_offset((id) as isize))).service_id) == ((((1536 as i32)) as u32))) {
                return ((((*((*(hif_state)).tgt_svc_map).wrapping_offset((id) as isize))).pipenum) as i32);
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 3164
unsafe extern "C" fn hif_ce_rx_nbuf_alloc(mut scn: *mut hif_softc, mut ce_id: u8) -> *mut sk_buff {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut pipe_info: *mut HIF_CE_pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((ce_id) as isize))) as *mut HIF_CE_pipe_info);
    let mut nbuf: *mut sk_buff = wbuff_buff_get((*(scn)).wbuff_handle, ce_id, (0 as u32), ((b"hif_ce_rx_nbuf_alloc\0".as_ptr()) as *const u8), (((3171 as i32)) as u32));
    if (!(!(nbuf).is_null())) {
        nbuf = qdf_nbuf_alloc_fl((*(scn)).qdf_dev, (*(pipe_info)).buf_sz, (0 as i32), (4 as i32), (0 as i32), ((b"hif_ce_rx_nbuf_alloc\0".as_ptr()) as *const u8), (((3174 as i32)) as u32));
    }
    if (!(!(nbuf).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    return nbuf;
}

// source line 3182
unsafe extern "C" fn hif_ce_rx_nbuf_free(mut nbuf: *mut sk_buff) {
    nbuf = wbuff_buff_put(nbuf);
    if !(nbuf).is_null() {
        qdf_nbuf_free(nbuf);
    }
}

// source line 3190
unsafe extern "C" fn hif_calc_wbuff_pool_size(mut scn: *mut hif_softc, mut ce_state: *mut CE_state) -> i32 {
    let mut ul_is_polled: i32 = 0 as i32;
    let mut dl_is_polled: i32 = 0 as i32;
    let mut is_wmi_svc: bool = false;
    let mut wmi_diag_svc: bool = false;
    let mut ul_pipe: u8 = 0 as u8;
    let mut dl_pipe: u8 = 0 as u8;
    let mut pool_size: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut ce_id: i32 = 0 as i32;
    if (!(!(ce_state).is_null())) {
        return (0 as i32);
    }
    ce_id = (((*(ce_state)).id) as i32);
    status = hif_map_service_to_pipe((((&raw mut (*(scn)).osc)) as *mut hif_opaque_softc), (((256 as i32)) as u16), (((&raw mut (ul_pipe))) as *mut u8), (((&raw mut (dl_pipe))) as *mut u8), (((&raw mut (ul_is_polled))) as *mut i32), (((&raw mut (dl_is_polled))) as *mut i32));
    is_wmi_svc = (((!((status) != 0))) && (((((dl_pipe) as i32)) == (ce_id))));
    status = hif_map_service_to_pipe(((scn) as *mut hif_opaque_softc), (((263 as i32)) as u16), (((&raw mut (ul_pipe))) as *mut u8), (((&raw mut (dl_pipe))) as *mut u8), (((&raw mut (ul_is_polled))) as *mut i32), (((&raw mut (dl_is_polled))) as *mut i32));
    wmi_diag_svc = (!((status) != 0));
    if (((((is_wmi_svc) as i32)) != 0) && ((!(wmi_diag_svc)))) {
        pool_size = (((((*((*(ce_state)).dest_ring)).nentries).wrapping_add((((32 as i32)) as u32)))) as i32);
    } else {
        if (((((is_wmi_svc) as i32)) != 0) && ((((wmi_diag_svc) as i32)) != 0)) {
            pool_size = (((((*((*(ce_state)).dest_ring)).nentries).wrapping_add((((16 as i32)) as u32)))) as i32);
        } else {
            if (((((!(is_wmi_svc))) && ((((wmi_diag_svc) as i32)) != 0))) && (((ce_id) == (((dl_pipe) as i32))))) {
                pool_size = (((((*((*(ce_state)).dest_ring)).nentries).wrapping_add((((16 as i32)) as u32)))) as i32);
            } else {
                pool_size = (((*((*(ce_state)).dest_ring)).nentries) as i32);
            }
        }
    }
    return pool_size;
}

// source line 3230
unsafe extern "C" fn hif_ce_rx_wbuff_register(mut scn: *mut hif_softc) {
    let mut wbuff_alloc: [wbuff_alloc_request; 12] = { let mut __init: [wbuff_alloc_request; 12] = core::mem::zeroed();
__init };
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut ce_id: i32 = 0 as i32;
    {
        ce_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ce_id; let __nv = (__old).wrapping_add(1); ce_id = __nv; __old }; }
            if !(((((ce_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((ce_id) as isize))) as *mut HIF_CE_pipe_info);
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((ce_id) as isize))) as *mut CE_state);
            if (!(((*(pipe_info)).buf_sz) != 0)) {
                continue '__kf_loop_1;
            }
            if (!((atomic_read((((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset((ce_id) as isize))).pool_id = ((ce_id) as u8);
            ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset((ce_id) as isize))).buffer_size = (((*(pipe_info)).buf_sz) as u16);
            ((*((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request)).wrapping_offset((ce_id) as isize))).pool_size = ((hif_calc_wbuff_pool_size(scn, ce_state)) as u16);
        }
    }
    (*(scn)).wbuff_handle = wbuff_module_register((((&raw mut (wbuff_alloc))) as *mut wbuff_alloc_request), (((12 as i32)) as u8), (0 as i32), (4 as i32), (((1 as i32)) as u32));
}

// source line 3262
unsafe extern "C" fn hif_ce_rx_wbuff_deregister(mut scn: *mut hif_softc) {
    wbuff_module_deregister((*(scn)).wbuff_handle);
    (*(scn)).wbuff_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wbuff_mod_handle);
}

// source line 3461
#[inline(always)]
unsafe extern "C" fn hif_update_fastpath_recv_bufs_cnt(mut scn: *mut hif_softc) {
}

// source line 3471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ce_fini(mut copyeng: *mut CE_handle) {
    let mut CE_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut CE_id: u32 = (*(CE_state)).id;
    let mut scn: *mut hif_softc = (*(CE_state)).scn;
    let mut desc_size: u32 = 0 as u32;
    let mut inited: bool = (*(CE_state)).timer_inited;
    (*(CE_state)).state = (0 as u32);
    (*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((CE_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ce_disable_polling(((CE_state) as *mut core::ffi::c_void));
    qdf_lro_deinit((*(CE_state)).lro_data);
    ce_ring_dump_unregister_region(CE_state, CE_id);
    if !((*(CE_state)).src_ring).is_null() {
        ce_h2t_tx_ce_cleanup(copyeng);
        desc_size = ce_get_desc_size(scn, (0 as u8));
        if !((*((*(CE_state)).src_ring)).shadow_base_unaligned).is_null() {
            __qdf_mem_free((((*((*(CE_state)).src_ring)).shadow_base_unaligned) as *mut core::ffi::c_void));
        }
        if !((*((*(CE_state)).src_ring)).base_addr_owner_space_unaligned).is_null() {
            ce_free_desc_ring(scn, (*(CE_state)).id, (*(CE_state)).src_ring, desc_size);
        }
        ce_srng_cleanup(scn, CE_state, (0 as u8));
        __qdf_mem_free((((*(CE_state)).src_ring) as *mut core::ffi::c_void));
    }
    if !((*(CE_state)).dest_ring).is_null() {
        ce_t2h_msg_ce_cleanup(copyeng);
        desc_size = ce_get_desc_size(scn, (((1 as i32)) as u8));
        if !((*((*(CE_state)).dest_ring)).base_addr_owner_space_unaligned).is_null() {
            ce_free_desc_ring(scn, (*(CE_state)).id, (*(CE_state)).dest_ring, desc_size);
        }
        ce_srng_cleanup(scn, CE_state, (((1 as i32)) as u8));
        __qdf_mem_free((((*(CE_state)).dest_ring) as *mut core::ffi::c_void));
        if inited {
            qdf_timer_free((((&raw mut (*(CE_state)).poll_timer)) as *mut __qdf_timer_t));
        }
    }
    if (((((ce_srng_based((*(CE_state)).scn)) as i32)) != 0) && (!((*(CE_state)).status_ring).is_null())) {
        ce_h2t_tx_ce_cleanup(copyeng);
        if !((*((*(CE_state)).status_ring)).shadow_base_unaligned).is_null() {
            __qdf_mem_free((((*((*(CE_state)).status_ring)).shadow_base_unaligned) as *mut core::ffi::c_void));
        }
        desc_size = ce_get_desc_size(scn, (((2 as i32)) as u8));
        if !((*((*(CE_state)).status_ring)).base_addr_owner_space_unaligned).is_null() {
            ce_free_desc_ring(scn, (*(CE_state)).id, (*(CE_state)).status_ring, desc_size);
        }
        ce_srng_cleanup(scn, CE_state, (((2 as i32)) as u8));
        __qdf_mem_free((((*(CE_state)).status_ring) as *mut core::ffi::c_void));
    }
    free_mem_ce_debug_history(scn, CE_id);
    reset_ce_debug_history(scn);
    ce_deinit_ce_desc_event_log(scn, ((CE_id) as i32));
    qdf_spinlock_destroy((((&raw mut (*(CE_state)).ce_index_lock)) as *mut qdf_spinlock));
    __qdf_mem_free(((CE_state) as *mut core::ffi::c_void));
}

// source line 3547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_desc_history_log_unregister() {
    __hif_ce_desc_history_log_unregister();
}

// source line 3552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_detach_htc(mut hif_ctx: *mut hif_opaque_softc) {
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    qdf_mem_zero((((((&raw mut (*(hif_state)).msg_callbacks_pending)) as *mut hif_msg_callbacks)) as *mut core::ffi::c_void), (((48u64)) as u32));
    qdf_mem_zero((((((&raw mut (*(hif_state)).msg_callbacks_current)) as *mut hif_msg_callbacks)) as *mut core::ffi::c_void), (((48u64)) as u32));
}

// source line 3564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_send_head(mut hif_ctx: *mut hif_opaque_softc, mut pipe: u8, mut transfer_id: u32, mut nbytes: u32, mut nbuf: *mut sk_buff, mut data_attr: u32) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    let mut pipe_info: *mut HIF_CE_pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe) as isize))) as *mut HIF_CE_pipe_info);
    let mut ce_hdl: *mut CE_handle = (*(pipe_info)).ce_hdl;
    let mut bytes: i32 = ((nbytes) as i32);
    let mut nfrags: i32 = (0 as i32);
    let mut sendlist: ce_sendlist = core::mem::zeroed::<ce_sendlist>();
    let mut i: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    let mut mux_id: u32 = (0 as u32);
    if ((((nbytes) as u64)) > (qdf_nbuf_len(nbuf))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nbytes: %d nbuf_len: %d\0".as_ptr()) as *const u8), ((b"hif_send_head\0".as_ptr()) as *const u8), nbytes, ((qdf_nbuf_len(nbuf)) as u32));
        {
            {
            }
        }
    }
    transfer_id = ((((mux_id) & ((*((*(scn)).hostdef)).d_MUX_ID_MASK))) | (((transfer_id) & ((*((*(scn)).hostdef)).d_TRANSACTION_ID_MASK))));
    { let __old = data_attr; let __nv = (__old & ((*((*(scn)).hostdef)).d_DESC_DATA_FLAG_MASK)); data_attr = __nv; __nv };
    ce_sendlist_init((((&raw mut (sendlist))) as *mut ce_sendlist));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            let mut frag_paddr: u64 = 0 as u64;
            let mut frag_bytes: i32 = 0 as i32;
            frag_paddr = qdf_nbuf_get_frag_paddr(nbuf, ((nfrags) as u32));
            frag_bytes = qdf_nbuf_get_frag_len(nbuf, nfrags);
            if (({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) > ((0 as i32))) {
                { let __old = data_attr; let __nv = (__old & ((((!((268369920 as i32)))) as u32))); data_attr = __nv; __nv };
            }
            status = ce_sendlist_buf_add((((&raw mut (sendlist))) as *mut ce_sendlist), frag_paddr, (((if ((frag_bytes) > (bytes)) { bytes } else { frag_bytes })) as u32), (((if (qdf_nbuf_get_frag_is_wordstream(nbuf, nfrags)) != 0 { (0 as i32) } else { (1 as i32) })) as u32), data_attr);
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: frag_num: %d larger than limit (status=%d)\0".as_ptr()) as *const u8), ((b"hif_send_head\0".as_ptr()) as *const u8), nfrags, status);
                return status;
            }
            { let __old = bytes; let __nv = __old.wrapping_sub(frag_bytes); bytes = __nv; __nv };
            { let __old = nfrags; let __nv = (__old).wrapping_add(1); nfrags = __nv; __old };
        }
        if !(((bytes) > ((0 as i32)))) { break '__kf_loop_1; }
    }
    qdf_spin_lock_bh((((&raw mut (*(pipe_info)).completion_freeq_lock)) as *mut qdf_spinlock), ((b"hif_send_head\0".as_ptr()) as *const u8));
    if (((*(pipe_info)).num_sends_allowed) < (nfrags)) {
        qdf_spin_unlock_bh((((&raw mut (*(pipe_info)).completion_freeq_lock)) as *mut qdf_spinlock));
        ce_pkt_error_count_incr(hif_state, (0 as u32));
        return (((1 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(pipe_info)).num_sends_allowed)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(nfrags); *__lp = __nv; __nv };
    qdf_spin_unlock_bh((((&raw mut (*(pipe_info)).completion_freeq_lock)) as *mut qdf_spinlock));
    if core::hint::unlikely((!(!(ce_hdl).is_null()))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CE handle is null\0".as_ptr()) as *const u8), ((b"hif_send_head\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_nbuf_set_state(nbuf, (((7 as i32)) as u8));
    status = ce_sendlist_send(ce_hdl, ((nbuf) as *mut core::ffi::c_void), (((&raw mut (sendlist))) as *mut ce_sendlist), transfer_id);
    {
        if (!(((status) == ((0 as u32))))) {
        }
    }
    return status;
}

// source line 3651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_send_complete_check(mut hif_ctx: *mut hif_opaque_softc, mut pipe: u8, mut force: i32) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    if (!((force) != 0)) {
        let mut resources: i32 = ((hif_get_free_queue_number(hif_ctx, pipe)) as i32);
        if ((((resources) as u32)) > (((((*((*(hif_state)).host_ce_config).wrapping_offset((pipe) as isize))).src_nentries) >> (((1 as i32)) as u32)))) {
            return;
        }
    }
    ce_per_engine_service(scn, ((pipe) as u32));
}

// source line 3778
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_schedule_ce_tasklet(mut hif_ctx: *mut hif_opaque_softc, mut pipe: u8) {
}

// source line 3784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_free_queue_number(mut hif_ctx: *mut hif_opaque_softc, mut pipe: u8) -> u16 {
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    let mut pipe_info: *mut HIF_CE_pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe) as isize))) as *mut HIF_CE_pipe_info);
    let mut rv: u16 = 0 as u16;
    qdf_spin_lock_bh((((&raw mut (*(pipe_info)).completion_freeq_lock)) as *mut qdf_spinlock), ((b"hif_get_free_queue_number\0".as_ptr()) as *const u8));
    rv = (((*(pipe_info)).num_sends_allowed) as u16);
    qdf_spin_unlock_bh((((&raw mut (*(pipe_info)).completion_freeq_lock)) as *mut qdf_spinlock));
    return rv;
}

// source line 3798
unsafe extern "C" fn hif_pci_ce_send_done(mut copyeng: *mut CE_handle, mut ce_context: *mut core::ffi::c_void, mut transfer_context: *mut core::ffi::c_void, mut CE_data: u64, mut nbytes: u32, mut transfer_id: u32, mut sw_index: u32, mut hw_index: u32, mut toeplitz_hash_result: u32) {
    let mut pipe_info: *mut HIF_CE_pipe_info = ((ce_context) as *mut HIF_CE_pipe_info);
    let mut sw_idx: u32 = sw_index;
    let mut hw_idx: u32 = hw_index;
    let mut msg_callbacks: *mut hif_msg_callbacks = (((&raw mut (*(pipe_info)).pipe_callbacks)) as *mut hif_msg_callbacks);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((transfer_context) != ((((3469655791 as u32)) as *mut core::ffi::c_void))) {
                (((*(msg_callbacks)).txCompletionHandler).unwrap_unchecked())((*(msg_callbacks)).Context, ((transfer_context) as *mut sk_buff), transfer_id, toeplitz_hash_result);
            }
            qdf_spin_lock_bh((((&raw mut (*(pipe_info)).completion_freeq_lock)) as *mut qdf_spinlock), ((b"hif_pci_ce_send_done\0".as_ptr()) as *const u8));
            { let __lp = ((&raw mut (*(pipe_info)).num_sends_allowed)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            qdf_spin_unlock_bh((((&raw mut (*(pipe_info)).completion_freeq_lock)) as *mut qdf_spinlock));
        }
        if !(((ce_completed_send_next(copyeng, (((&raw mut (ce_context))) as *mut *mut core::ffi::c_void), (((&raw mut (transfer_context))) as *mut *mut core::ffi::c_void), (((&raw mut (CE_data))) as *mut u64), (((&raw mut (nbytes))) as *mut u32), (((&raw mut (transfer_id))) as *mut u32), (((&raw mut (sw_idx))) as *mut u32), (((&raw mut (hw_idx))) as *mut u32), (((&raw mut (toeplitz_hash_result))) as *mut u32))) == ((0 as u32)))) { break '__kf_loop_1; }
    }
}

// source line 3843
#[inline(always)]
unsafe extern "C" fn hif_ce_do_recv(mut msg_callbacks: *mut hif_msg_callbacks, mut netbuf: *mut sk_buff, mut nbytes: i32, mut pipe_info: *mut HIF_CE_pipe_info) {
    if ((((nbytes) as u64)) <= ((*(pipe_info)).buf_sz)) {
        qdf_nbuf_set_pktlen(netbuf, ((nbytes) as u32));
        (((*(msg_callbacks)).rxCompletionHandler).unwrap_unchecked())((*(msg_callbacks)).Context, netbuf, (*(pipe_info)).pipe_num);
    } else {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Rx msg buf: %pK nbytes: %d\0".as_ptr()) as *const u8), ((b"hif_ce_do_recv\0".as_ptr()) as *const u8), netbuf, nbytes);
        hif_ce_rx_nbuf_free(netbuf);
    }
}

// source line 3866
#[inline(always)]
unsafe extern "C" fn hif_ce_rtpm_mark_last_busy(mut scn: *mut hif_softc, mut ce_id: u32) {
    if ((ce_id) == ((((7 as i32)) as u32))) {
        return;
    }
    hif_rtpm_record_ce_last_busy_evt(scn, ((ce_id) as u64));
    hif_rtpm_mark_last_busy((((6 as i32)) as u32));
}

// source line 3886
unsafe extern "C" fn hif_pci_ce_recv_data(mut copyeng: *mut CE_handle, mut ce_context: *mut core::ffi::c_void, mut transfer_context: *mut core::ffi::c_void, mut CE_data: u64, mut nbytes: u32, mut transfer_id: u32, mut flags: u32) {
    let mut pipe_info: *mut HIF_CE_pipe_info = ((ce_context) as *mut HIF_CE_pipe_info);
    let mut hif_state: *mut HIF_CE_state = (*(pipe_info)).HIF_CE_state;
    let mut ce_state: *mut CE_state = ((copyeng) as *mut CE_state);
    let mut scn: *mut hif_softc = ((hif_state) as *mut hif_softc);
    let mut msg_callbacks: *mut hif_msg_callbacks = (((&raw mut (*(pipe_info)).pipe_callbacks)) as *mut hif_msg_callbacks);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            hif_ce_rtpm_mark_last_busy(scn, (*(ce_state)).id);
            qdf_nbuf_unmap_single((*(scn)).qdf_dev, ((transfer_context) as *mut sk_buff), (((2 as i32)) as u32));
            atomic_inc((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t));
            hif_post_recv_buffers_for_pipe(pipe_info);
            if (((*(scn)).target_status) == ((((1 as i32)) as u32))) {
                hif_ce_rx_nbuf_free(((transfer_context) as *mut sk_buff));
            } else {
                hif_ce_do_recv(msg_callbacks, ((transfer_context) as *mut sk_buff), ((nbytes) as i32), pipe_info);
            }
            { let __lp = ((&raw mut (*(ce_state)).receive_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if core::hint::unlikely(hif_ce_service_should_yield(scn, ce_state)) {
                (*(ce_state)).force_break = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
        if !(((ce_completed_recv_next(copyeng, (((&raw mut (ce_context))) as *mut *mut core::ffi::c_void), (((&raw mut (transfer_context))) as *mut *mut core::ffi::c_void), (((&raw mut (CE_data))) as *mut u64), (((&raw mut (nbytes))) as *mut u32), (((&raw mut (transfer_id))) as *mut u32), (((&raw mut (flags))) as *mut u32))) == ((0 as u32)))) { break '__kf_loop_1; }
    }
}

// source line 3929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_post_init(mut hif_ctx: *mut hif_opaque_softc, mut unused: *mut core::ffi::c_void, mut callbacks: *mut hif_msg_callbacks) {
    let mut hif_state: *mut HIF_CE_state = ((hif_ctx) as *mut HIF_CE_state);
    qdf_mem_copy((((((&raw mut (*(hif_state)).msg_callbacks_pending)) as *mut hif_msg_callbacks)) as *mut core::ffi::c_void), ((callbacks) as *const core::ffi::c_void), (((48u64)) as u32));
}

// source line 3943
unsafe extern "C" fn hif_completion_thread_startup_by_ceid(mut hif_state: *mut HIF_CE_state, mut pipe_num: i32) -> i32 {
    let mut attr: CE_attr = core::mem::zeroed::<CE_attr>();
    let mut scn: *mut hif_softc = ((hif_state) as *mut hif_softc);
    let mut hif_msg_callbacks: *mut hif_msg_callbacks = (((&raw mut (*(hif_state)).msg_callbacks_current)) as *mut hif_msg_callbacks);
    let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    if ((pipe_num) >= ((12 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
    ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((pipe_num) as isize))) as *mut CE_state);
    if (((((!(!(hif_msg_callbacks).is_null()))) || ((!(((*(hif_msg_callbacks)).rxCompletionHandler).is_some()))))) || ((!(((*(hif_msg_callbacks)).txCompletionHandler).is_some())))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no completion handler registered\0".as_ptr()) as *const u8), ((b"hif_completion_thread_startup_by_ceid\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    attr = (*((*(hif_state)).host_ce_config).wrapping_offset((pipe_num) as isize));
    if ((attr).src_nentries) != 0 {
        __qdf_trace_noop((((61 as i32)) as u32), ((b"pipe_num:%d pipe_info:0x%pK\n\0".as_ptr()) as *const u8), pipe_num, pipe_info);
        ce_send_cb_register((*(pipe_info)).ce_hdl, Some(hif_pci_ce_send_done), ((pipe_info) as *mut core::ffi::c_void), (((((attr).flags) & ((((8 as i32)) as u32)))) as i32));
        (*(pipe_info)).num_sends_allowed = (((((attr).src_nentries).wrapping_sub((((1 as i32)) as u32)))) as i32);
    }
    if ((attr).dest_nentries) != 0 {
        __qdf_trace_noop((((61 as i32)) as u32), ((b"pipe_num:%d pipe_info:0x%pK\n\0".as_ptr()) as *const u8), pipe_num, pipe_info);
        ce_recv_cb_register((*(pipe_info)).ce_hdl, Some(hif_pci_ce_recv_data), ((pipe_info) as *mut core::ffi::c_void), (((((attr).flags) & ((((8 as i32)) as u32)))) as i32));
    }
    if ((attr).src_nentries) != 0 {
        qdf_spinlock_create((((&raw mut (*(pipe_info)).completion_freeq_lock)) as *mut qdf_spinlock), ((b"hif_completion_thread_startup_by_ceid\0".as_ptr()) as *const u8), (3986 as i32));
    }
    if (!(((((*(ce_state)).attr_flags) & ((((64 as i32)) as u32)))) != 0)) {
        qdf_mem_copy((((((&raw mut (*(pipe_info)).pipe_callbacks)) as *mut hif_msg_callbacks)) as *mut core::ffi::c_void), ((hif_msg_callbacks) as *const core::ffi::c_void), (((48u64)) as u32));
    }
    return (0 as i32);
}

// source line 3995
unsafe extern "C" fn hif_completion_thread_startup(mut hif_state: *mut HIF_CE_state) -> i32 {
    let mut ce_diag: *mut CE_handle = (*(hif_state)).ce_diag;
    let mut pipe_num: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut scn: *mut hif_softc = ((hif_state) as *mut hif_softc);
    if (((*(scn)).ce_count) == ((0 as u32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ce_count is 0\0".as_ptr()) as *const u8), ((b"hif_completion_thread_startup\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        let mut unused: u64 = ((scn) as u64);
        unused = unused;
    }
    {
        pipe_num = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe_num; let __nv = (__old).wrapping_add(1); pipe_num = __nv; __old }; }
            if !(((((pipe_num) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut pipe_info: *mut HIF_CE_pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
            if (((*(pipe_info)).ce_hdl) == (ce_diag)) {
                continue '__kf_loop_1;
            }
            ret = hif_completion_thread_startup_by_ceid(hif_state, pipe_num);
            if ((ret) < ((0 as i32))) {
                return ret;
            }
        }
    }
    {
        let mut unused: u64 = ((scn) as u64);
        unused = unused;
    }
    return (0 as i32);
}

// source line 4036
unsafe extern "C" fn hif_msg_callbacks_install(mut scn: *mut hif_softc) {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    qdf_mem_copy((((((&raw mut (*(hif_state)).msg_callbacks_current)) as *mut hif_msg_callbacks)) as *mut core::ffi::c_void), (((((&raw mut (*(hif_state)).msg_callbacks_pending)) as *mut hif_msg_callbacks)) as *const core::ffi::c_void), (((48u64)) as u32));
}

// source line 4045
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_default_pipe(mut hif_hdl: *mut hif_opaque_softc, mut ULPipe: *mut u8, mut DLPipe: *mut u8) {
    let mut ul_is_polled: i32 = 0 as i32;
    let mut dl_is_polled: i32 = 0 as i32;
    hif_map_service_to_pipe(hif_hdl, (((1 as i32)) as u16), ULPipe, DLPipe, (((&raw mut (ul_is_polled))) as *mut i32), (((&raw mut (dl_is_polled))) as *mut i32));
}

// source line 4062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_dump_pipe_debug_count(mut scn: *mut hif_softc) {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut pipe_num: i32 = 0 as i32;
    if (!(!(hif_state).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_state is NULL\0".as_ptr()) as *const u8), ((b"hif_dump_pipe_debug_count\0".as_ptr()) as *const u8));
        return;
    }
    {
        pipe_num = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe_num; let __nv = (__old).wrapping_add(1); pipe_num = __nv; __old }; }
            if !(((((pipe_num) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut pipe_info: *mut HIF_CE_pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
            if (((((((*(pipe_info)).nbuf_alloc_err_count) > ((0 as u32)))) || ((((*(pipe_info)).nbuf_dma_err_count) > ((0 as u32)))))) || (((*(pipe_info)).nbuf_ce_enqueue_err_count) != 0)) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pipe_id = %d, recv_bufs_needed = %d, nbuf_alloc_err_count = %u, nbuf_dma_err_count = %u, nbuf_ce_enqueue_err_count = %u\0".as_ptr()) as *const u8), ((b"hif_dump_pipe_debug_count\0".as_ptr()) as *const u8), (((*(pipe_info)).pipe_num) as i32), atomic_read((((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t)) as *const atomic_t)), (*(pipe_info)).nbuf_alloc_err_count, (*(pipe_info)).nbuf_dma_err_count, (*(pipe_info)).nbuf_ce_enqueue_err_count);
            }
        }
    }
}

// source line 4089
unsafe extern "C" fn hif_post_recv_buffers_failure(mut pipe_info: *mut HIF_CE_pipe_info, mut nbuf: *mut core::ffi::c_void, mut error_cnt: *mut u32, mut failure_type: u32, mut failure_type_string: *const u8) {
    let mut bufs_needed_tmp: i32 = atomic_inc_return((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t));
    let mut CE_state: *mut CE_state = (((*(pipe_info)).ce_hdl) as *mut CE_state);
    let mut scn: *mut hif_softc = (((*(pipe_info)).HIF_CE_state) as *mut hif_softc);
    let mut ce_id: i32 = (((*(CE_state)).id) as i32);
    let mut error_cnt_tmp: u32 = 0 as u32;
    qdf_spin_lock_bh((((&raw mut (*(pipe_info)).recv_bufs_needed_lock)) as *mut qdf_spinlock), ((b"hif_post_recv_buffers_failure\0".as_ptr()) as *const u8));
    error_cnt_tmp = { let __lp = (error_cnt) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    qdf_spin_unlock_bh((((&raw mut (*(pipe_info)).recv_bufs_needed_lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((61 as i32)) as u32), ((b"pipe_num: %d, needed: %d, err_cnt: %u, fail_type: %s\0".as_ptr()) as *const u8), (((*(pipe_info)).pipe_num) as i32), bufs_needed_tmp, error_cnt_tmp, failure_type_string);
    hif_record_ce_desc_event(scn, ce_id, failure_type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), nbuf, bufs_needed_tmp, (0 as i32));
    if ((((((bufs_needed_tmp) as u32)) == ((((*((*(CE_state)).dest_ring)).nentries).wrapping_sub((((1 as i32)) as u32)))))) || ((((((ce_srng_based(scn)) as i32)) != 0) && (((((bufs_needed_tmp) as u32)) == ((((*((*(CE_state)).dest_ring)).nentries).wrapping_sub((((2 as i32)) as u32))))))))) {
        qdf_atomic_inc((((&raw mut (*(scn)).active_oom_work_cnt)) as *mut atomic_t));
        if (!(qdf_sched_work((((*(scn)).qdf_dev) as *mut core::ffi::c_void), (((&raw mut (*(CE_state)).oom_allocation_work)) as *mut __qdf_work_t)))) {
            qdf_atomic_dec((((&raw mut (*(scn)).active_oom_work_cnt)) as *mut atomic_t));
        }
    }
}

// source line 4123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_post_recv_buffers_for_pipe(mut pipe_info: *mut HIF_CE_pipe_info) -> u32 {
    let mut ce_hdl: *mut CE_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
    let mut buf_sz: u64 = 0 as u64;
    let mut scn: *mut hif_softc = (((*(pipe_info)).HIF_CE_state) as *mut hif_softc);
    let mut status: u32 = 0 as u32;
    let mut bufs_posted: u32 = (0 as u32);
    let mut ce_id: u32 = 0 as u32;
    buf_sz = (*(pipe_info)).buf_sz;
    if ((buf_sz) == ((0 as u64))) {
        return (0 as u32);
    }
    ce_hdl = (*(pipe_info)).ce_hdl;
    if (!(!(ce_hdl).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ce_hdl is NULL\0".as_ptr()) as *const u8), ((b"hif_post_recv_buffers_for_pipe\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ce_id = (*(((ce_hdl) as *mut CE_state))).id;
    qdf_spin_lock_bh((((&raw mut (*(pipe_info)).recv_bufs_needed_lock)) as *mut qdf_spinlock), ((b"hif_post_recv_buffers_for_pipe\0".as_ptr()) as *const u8));
    '__kf_loop_1: while ((atomic_read((((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) {
        let mut CE_data: u64 = 0 as u64;
        let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        atomic_dec((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t));
        qdf_spin_unlock_bh((((&raw mut (*(pipe_info)).recv_bufs_needed_lock)) as *mut qdf_spinlock));
        hif_record_ce_desc_event(scn, ((ce_id) as i32), (((39 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as i32), (0 as i32));
        nbuf = hif_ce_rx_nbuf_alloc(scn, ((ce_id) as u8));
        if (!(!(nbuf).is_null())) {
            hif_post_recv_buffers_failure(pipe_info, ((nbuf) as *mut core::ffi::c_void), (((&raw mut (*(pipe_info)).nbuf_alloc_err_count)) as *mut u32), (((32 as i32)) as u32), ((b"HIF_RX_NBUF_ALLOC_FAILURE\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        hif_record_ce_desc_event(scn, ((ce_id) as i32), (((40 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), ((nbuf) as *mut core::ffi::c_void), (0 as i32), (0 as i32));
        status = qdf_nbuf_map_single((*(scn)).qdf_dev, nbuf, (((2 as i32)) as u32));
        if core::hint::unlikely(((status) != ((0 as u32)))) {
            hif_post_recv_buffers_failure(pipe_info, ((nbuf) as *mut core::ffi::c_void), (((&raw mut (*(pipe_info)).nbuf_dma_err_count)) as *mut u32), (((33 as i32)) as u32), ((b"HIF_RX_NBUF_MAP_FAILURE\0".as_ptr()) as *const u8));
            hif_ce_rx_nbuf_free(nbuf);
            return status;
        }
        CE_data = qdf_nbuf_get_frag_paddr(nbuf, (0 as u32));
        hif_record_ce_desc_event(scn, ((ce_id) as i32), (((41 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut ce_desc), ((nbuf) as *mut core::ffi::c_void), (0 as i32), (0 as i32));
        qdf_mem_dma_sync_single_for_device((*(scn)).qdf_dev, CE_data, buf_sz, (((2 as i32)) as u32));
        status = ce_recv_buf_enqueue(ce_hdl, ((nbuf) as *mut core::ffi::c_void), CE_data);
        if core::hint::unlikely(((status) != ((0 as u32)))) {
            hif_post_recv_buffers_failure(pipe_info, ((nbuf) as *mut core::ffi::c_void), (((&raw mut (*(pipe_info)).nbuf_ce_enqueue_err_count)) as *mut u32), (((34 as i32)) as u32), ((b"HIF_RX_NBUF_ENQUEUE_FAILURE\0".as_ptr()) as *const u8));
            qdf_nbuf_unmap_single((*(scn)).qdf_dev, nbuf, (((2 as i32)) as u32));
            hif_ce_rx_nbuf_free(nbuf);
            return status;
        }
        qdf_spin_lock_bh((((&raw mut (*(pipe_info)).recv_bufs_needed_lock)) as *mut qdf_spinlock), ((b"hif_post_recv_buffers_for_pipe\0".as_ptr()) as *const u8));
        { let __old = bufs_posted; let __nv = (__old).wrapping_add(1); bufs_posted = __nv; __old };
    }
    (*(pipe_info)).nbuf_alloc_err_count = (if (((*(pipe_info)).nbuf_alloc_err_count) > (bufs_posted)) { (((*(pipe_info)).nbuf_alloc_err_count).wrapping_sub(bufs_posted)) } else { (0 as u32) });
    (*(pipe_info)).nbuf_dma_err_count = (if (((*(pipe_info)).nbuf_dma_err_count) > (bufs_posted)) { (((*(pipe_info)).nbuf_dma_err_count).wrapping_sub(bufs_posted)) } else { (0 as u32) });
    (*(pipe_info)).nbuf_ce_enqueue_err_count = (if (((*(pipe_info)).nbuf_ce_enqueue_err_count) > (bufs_posted)) { (((*(pipe_info)).nbuf_ce_enqueue_err_count).wrapping_sub(bufs_posted)) } else { (0 as u32) });
    qdf_spin_unlock_bh((((&raw mut (*(pipe_info)).recv_bufs_needed_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 4225
unsafe extern "C" fn hif_alloc_pages_for_direct_link_recv_pipe(mut hif_ce_state: *mut HIF_CE_state, mut pipe_num: i32) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ce_state) as *mut hif_softc);
    let mut tgt_svc_cfg: *mut service_to_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut service_to_pipe);
    let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
    let mut recv_bufs_needed: i32 = 0 as i32;
    let mut dma_addr: u64 = 0 as u64;
    let mut num_elem_per_page: u16 = 0 as u16;
    let mut i: u16 = 0 as u16;
    let mut is_found: bool = ((0 as i32)) != 0;
    tgt_svc_cfg = (*(hif_ce_state)).tgt_svc_map;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((*(hif_ce_state)).sz_tgt_svc_map))) { break '__kf_loop_1; }
            if ((((((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).service_id) != ((((1792 as i32)) as u32)))) || (((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).pipedir) != ((((1 as i32)) as u32)))))) || (((((*(tgt_svc_cfg).wrapping_offset((i) as isize))).pipenum) != (((pipe_num) as u32))))) {
                continue '__kf_loop_1;
            }
            pipe_info = (((((((&raw mut (*(hif_ce_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
            recv_bufs_needed = atomic_read((((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t)) as *const atomic_t));
            if (((!(((*(pipe_info)).buf_sz) != 0))) || ((!((recv_bufs_needed) != 0)))) {
                continue '__kf_loop_1;
            }
            is_found = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    if (!(is_found)) {
        return (((11 as i32)) as u32);
    }
    (*(scn)).dl_recv_pipe_num = pipe_num;
    hif_prealloc_get_multi_pages(scn, (((15 as i32)) as u32), (*(pipe_info)).buf_sz, ((recv_bufs_needed) as u16), (((&raw mut (*(scn)).dl_recv_pages)) as *mut qdf_mem_multi_page_t), ((0 as i32)) != 0);
    if (!((((*(scn)).dl_recv_pages).num_pages) != 0)) {
        return (((2 as i32)) as u32);
    }
    num_elem_per_page = ((*(scn)).dl_recv_pages).num_element_per_page;
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (recv_bufs_needed))) { break '__kf_loop_2; }
            dma_addr = ((*(((*(scn)).dl_recv_pages).dma_pages).wrapping_offset(({ let __a: i32 = ((i) as i32); let __b: i32 = ((num_elem_per_page) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as isize))).page_p_addr;
            { let __old = dma_addr; let __nv = __old.wrapping_add((((({ let __a: i32 = ((i) as i32); let __b: i32 = ((num_elem_per_page) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u64)).wrapping_mul((*(pipe_info)).buf_sz))); dma_addr = __nv; __nv };
            ce_recv_buf_enqueue((*(pipe_info)).ce_hdl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), dma_addr);
        }
    }
    return (0 as u32);
}

// source line 4277
unsafe extern "C" fn hif_free_pages_for_direct_link_recv_pipe(mut hif_ce_state: *mut HIF_CE_state, mut pipe_num: i32) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ce_state) as *mut hif_softc);
    if ((pipe_num) != ((*(scn)).dl_recv_pipe_num)) {
        return (((11 as i32)) as u32);
    }
    hif_prealloc_put_multi_pages(scn, (((15 as i32)) as u32), (((&raw mut (*(scn)).dl_recv_pages)) as *mut qdf_mem_multi_page_t), ((0 as i32)) != 0);
    return (0 as u32);
}

// source line 4313
unsafe extern "C" fn hif_post_recv_buffers(mut scn: *mut hif_softc) -> u32 {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut pipe_num: i32 = 0 as i32;
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut qdf_status: u32 = 0 as u32;
    {
        let mut unused: u64 = ((scn) as u64);
        unused = unused;
    }
    {
        pipe_num = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe_num; let __nv = (__old).wrapping_add(1); pipe_num = __nv; __old }; }
            if !(((((pipe_num) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
            if ((pipe_num) >= ((12 as i32))) {
                {
                    let mut unused: u64 = ((scn) as u64);
                    unused = unused;
                }
                return (((4 as i32)) as u32);
            }
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((pipe_num) as isize))) as *mut CE_state);
            pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
            if (!(!(ce_state).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((*(ce_state)).attr_flags) & ((((64 as i32)) as u32)))) != 0 {
                continue '__kf_loop_1;
            }
            if (((((((hif_is_nss_wifi_enabled(scn)) as i32)) != 0) && (!(ce_state).is_null()))) && (((((*(ce_state)).htt_rx_data) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            qdf_status = hif_alloc_pages_for_direct_link_recv_pipe(hif_state, pipe_num);
            if (((0 as u32)) == (qdf_status)) {
                continue '__kf_loop_1;
            }
            qdf_status = hif_post_recv_buffers_for_pipe(pipe_info);
            if (((((((!((((0 as u32)) == (qdf_status))))) && (!(ce_state).is_null()))) && (((((*(ce_state)).htt_rx_data) as i32)) != 0))) && (((((*(scn)).fastpath_mode_on) as i32)) != 0)) {
                {
                    let mut unused: u64 = ((scn) as u64);
                    unused = unused;
                }
                return qdf_status;
            }
        }
    }
    {
        let mut unused: u64 = ((scn) as u64);
        unused = unused;
    }
    return (0 as u32);
}

// source line 4363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_start(mut hif_ctx: *mut hif_opaque_softc) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut qdf_status: u32 = (0 as u32);
    hif_update_fastpath_recv_bufs_cnt(scn);
    hif_msg_callbacks_install(scn);
    if (hif_completion_thread_startup(hif_state)) != 0 {
        return (((16 as i32)) as u32);
    }
    hif_ce_rx_wbuff_register(scn);
    (*(hif_state)).started = ((1 as i32)) != 0;
    qdf_status = hif_post_recv_buffers(scn);
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post buffers\0".as_ptr()) as *const u8), ((b"hif_start\0".as_ptr()) as *const u8));
        return qdf_status;
    }
    return qdf_status;
}

// source line 4392
unsafe extern "C" fn hif_recv_buffer_cleanup_on_pipe(mut pipe_info: *mut HIF_CE_pipe_info) {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut ce_hdl: *mut CE_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
    let mut buf_sz: u32 = 0 as u32;
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut CE_data: u64 = 0 as u64;
    let mut per_CE_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    buf_sz = (((*(pipe_info)).buf_sz) as u32);
    if ((buf_sz) == ((0 as u32))) {
        return;
    }
    hif_state = (*(pipe_info)).HIF_CE_state;
    if (!((*(hif_state)).started)) {
        return;
    }
    scn = ((hif_state) as *mut hif_softc);
    ce_hdl = (*(pipe_info)).ce_hdl;
    if (!(!((*(scn)).qdf_dev).is_null())) {
        return;
    }
    status = hif_free_pages_for_direct_link_recv_pipe(hif_state, (((*(pipe_info)).pipe_num) as i32));
    if (((0 as u32)) == (status)) {
        return;
    }
    '__kf_loop_1: while ((ce_revoke_recv_next(ce_hdl, (((&raw mut (per_CE_context))) as *mut *mut core::ffi::c_void), (((((&raw mut (netbuf))) as *mut *mut sk_buff)) as *mut *mut core::ffi::c_void), (((&raw mut (CE_data))) as *mut u64))) == ((0 as u32))) {
        if !(netbuf).is_null() {
            qdf_nbuf_unmap_single((*(scn)).qdf_dev, netbuf, (((2 as i32)) as u32));
            hif_ce_rx_nbuf_free(netbuf);
        }
    }
}

// source line 4435
unsafe extern "C" fn hif_send_buffer_cleanup_on_pipe(mut pipe_info: *mut HIF_CE_pipe_info) {
    let mut ce_hdl: *mut CE_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut netbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut per_CE_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut CE_data: u64 = 0 as u64;
    let mut nbytes: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut buf_sz: u32 = 0 as u32;
    let mut toeplitz_hash_result: u32 = 0 as u32;
    buf_sz = (((*(pipe_info)).buf_sz) as u32);
    if ((buf_sz) == ((0 as u32))) {
        return;
    }
    hif_state = (*(pipe_info)).HIF_CE_state;
    if (!((*(hif_state)).started)) {
        return;
    }
    scn = ((hif_state) as *mut hif_softc);
    ce_hdl = (*(pipe_info)).ce_hdl;
    '__kf_loop_1: while ((ce_cancel_send_next(ce_hdl, (((&raw mut (per_CE_context))) as *mut *mut core::ffi::c_void), (((((&raw mut (netbuf))) as *mut *mut sk_buff)) as *mut *mut core::ffi::c_void), (((&raw mut (CE_data))) as *mut u64), (((&raw mut (nbytes))) as *mut u32), (((&raw mut (id))) as *mut u32), (((&raw mut (toeplitz_hash_result))) as *mut u32))) == ((0 as u32))) {
        if ((netbuf) != ((((((3469655791 as u32)) as *mut core::ffi::c_void)) as *mut sk_buff))) {
            if ((id) == ((((*(scn)).htc_htt_tx_endpoint) as u32))) {
                return;
            }
            if (((*(pipe_info)).pipe_callbacks).txCompletionHandler).is_some() {
                ((((*(pipe_info)).pipe_callbacks).txCompletionHandler).unwrap_unchecked())(((*(pipe_info)).pipe_callbacks).Context, netbuf, id, toeplitz_hash_result);
            }
        }
    }
}

// source line 4498
unsafe extern "C" fn hif_buffer_cleanup(mut hif_state: *mut HIF_CE_state) {
    let mut pipe_num: i32 = 0 as i32;
    let mut scn: *mut hif_softc = ((hif_state) as *mut hif_softc);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    {
        pipe_num = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe_num; let __nv = (__old).wrapping_add(1); pipe_num = __nv; __old }; }
            if !(((((pipe_num) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((pipe_num) as isize))) as *mut CE_state);
            if (((((((hif_is_nss_wifi_enabled(scn)) as i32)) != 0) && (!(ce_state).is_null()))) && (((((((*(ce_state)).htt_tx_data) as i32)) != 0) || (((((*(ce_state)).htt_rx_data) as i32)) != 0)))) {
                continue '__kf_loop_1;
            }
            pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
            hif_recv_buffer_cleanup_on_pipe(pipe_info);
            hif_send_buffer_cleanup_on_pipe(pipe_info);
        }
    }
}

// source line 4520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_flush_surprise_remove(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    hif_buffer_cleanup(hif_state);
}

// source line 4528
unsafe extern "C" fn hif_destroy_oom_work(mut scn: *mut hif_softc) {
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut ce_id: i32 = 0 as i32;
    {
        ce_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ce_id; let __nv = (__old).wrapping_add(1); ce_id = __nv; __old }; }
            if !(((((ce_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((ce_id) as isize))) as *mut CE_state);
            if !(ce_state).is_null() {
                qdf_destroy_work((((*(scn)).qdf_dev) as *mut core::ffi::c_void), (((&raw mut (*(ce_state)).oom_allocation_work)) as *mut __qdf_work_t));
            }
        }
    }
    qdf_atomic_set((((&raw mut (*(scn)).active_oom_work_cnt)) as *mut atomic_t), (0 as i32));
}

// source line 4542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_stop(mut scn: *mut hif_softc) {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut pipe_num: i32 = 0 as i32;
    hif_disable_isr((((&raw mut (*(scn)).osc)) as *mut hif_opaque_softc));
    hif_destroy_oom_work(scn);
    (*(scn)).hif_init_done = ((0 as i32)) != 0;
    if (*(scn)).athdiag_procfs_inited {
        athdiag_procfs_remove();
        (*(scn)).athdiag_procfs_inited = ((0 as i32)) != 0;
    }
    hif_buffer_cleanup(hif_state);
    {
        pipe_num = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe_num; let __nv = (__old).wrapping_add(1); pipe_num = __nv; __old }; }
            if !(((((pipe_num) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
            let mut attr: CE_attr = core::mem::zeroed::<CE_attr>();
            let mut ce_diag: *mut CE_handle = (*(hif_state)).ce_diag;
            pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
            if !((*(pipe_info)).ce_hdl).is_null() {
                if (((((*(pipe_info)).ce_hdl) != (ce_diag))) && (((((*(hif_state)).started) as i32)) != 0)) {
                    attr = (*((*(hif_state)).host_ce_config).wrapping_offset((pipe_num) as isize));
                    if ((attr).src_nentries) != 0 {
                        qdf_spinlock_destroy((((&raw mut (*(pipe_info)).completion_freeq_lock)) as *mut qdf_spinlock));
                    }
                }
                ce_fini((*(pipe_info)).ce_hdl);
                (*(pipe_info)).ce_hdl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
                (*(pipe_info)).buf_sz = (0 as u64);
                qdf_spinlock_destroy((((&raw mut (*(pipe_info)).recv_bufs_needed_lock)) as *mut qdf_spinlock));
            }
        }
    }
    hif_ce_rx_wbuff_deregister(scn);
    if (*(hif_state)).sleep_timer_init {
        qdf_timer_stop((((&raw mut (*(hif_state)).sleep_timer)) as *mut __qdf_timer_t));
        qdf_timer_free((((&raw mut (*(hif_state)).sleep_timer)) as *mut __qdf_timer_t));
        (*(hif_state)).sleep_timer_init = ((0 as i32)) != 0;
    }
    (*(hif_state)).started = ((0 as i32)) != 0;
}

// source line 4602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_preare_shadow_register_cfg_v3(mut scn: *mut hif_softc) {
    let mut shadow_cfg_idx: i32 = (*(scn)).num_shadow_registers_configured;
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(scn)).shadow_regs)) as *mut pld_shadow_reg_v3_cfg)).wrapping_offset((shadow_cfg_idx) as isize))).addr = (((((*((*(scn)).target_ce_def)).d_CE0_BASE_ADDRESS).wrapping_add((((((*((*(scn)).target_ce_def)).d_CE1_BASE_ADDRESS).wrapping_sub((*((*(scn)).target_ce_def)).d_CE0_BASE_ADDRESS))).wrapping_mul(((i) as u32)))))).wrapping_add((*((*(scn)).targetdef)).d_SR_WR_INDEX_ADDRESS));
            { let __old = shadow_cfg_idx; let __nv = (__old).wrapping_add(1); shadow_cfg_idx = __nv; __old };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_2; }
            ((*((((&raw mut (*(scn)).shadow_regs)) as *mut pld_shadow_reg_v3_cfg)).wrapping_offset((shadow_cfg_idx) as isize))).addr = (((((*((*(scn)).target_ce_def)).d_CE0_BASE_ADDRESS).wrapping_add((((((*((*(scn)).target_ce_def)).d_CE1_BASE_ADDRESS).wrapping_sub((*((*(scn)).target_ce_def)).d_CE0_BASE_ADDRESS))).wrapping_mul(((i) as u32)))))).wrapping_add((*((*(scn)).target_ce_def)).d_DST_WR_INDEX_ADDRESS));
            { let __old = shadow_cfg_idx; let __nv = (__old).wrapping_add(1); shadow_cfg_idx = __nv; __old };
        }
    }
    (*(scn)).num_shadow_registers_configured = shadow_cfg_idx;
}

// source line 4624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_shadow_reg_config_v3(mut scn: *mut hif_softc, mut shadow_config: *mut *mut pld_shadow_reg_v3_cfg, mut num_shadow_registers_configured: *mut i32) {
    (*(shadow_config)) = (((&raw mut (*(scn)).shadow_regs)) as *mut pld_shadow_reg_v3_cfg);
    (*(num_shadow_registers_configured)) = (*(scn)).num_shadow_registers_configured;
}

// source line 4634
unsafe extern "C" fn hif_get_shadow_reg_cfg(mut scn: *mut hif_softc, mut target_shadow_reg_cfg_ret: *mut *mut shadow_reg_cfg, mut shadow_cfg_sz_ret: *mut u32) {
    if !(target_shadow_reg_cfg_ret).is_null() {
        (*(target_shadow_reg_cfg_ret)) = target_shadow_reg_cfg;
    }
    if !(shadow_cfg_sz_ret).is_null() {
        (*(shadow_cfg_sz_ret)) = ((shadow_cfg_sz) as u32);
    }
}

// source line 4662
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_target_ce_config(mut scn: *mut hif_softc, mut target_ce_config_ret: *mut *mut CE_pipe_config, mut target_ce_config_sz_ret: *mut u32, mut target_service_to_ce_map_ret: *mut *mut service_to_pipe, mut target_service_to_ce_map_sz_ret: *mut u32, mut target_shadow_reg_cfg_ret: *mut *mut shadow_reg_cfg, mut shadow_cfg_sz_ret: *mut u32) {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    (*(target_ce_config_ret)) = (*(hif_state)).target_ce_config;
    (*(target_ce_config_sz_ret)) = (*(hif_state)).target_ce_config_sz;
    hif_select_service_to_pipe_map(scn, target_service_to_ce_map_ret, target_service_to_ce_map_sz_ret);
    hif_get_shadow_reg_cfg(scn, target_shadow_reg_cfg_ret, shadow_cfg_sz_ret);
}

// source line 4682
unsafe extern "C" fn hif_print_hal_shadow_register_cfg(mut cfg: *mut pld_wlan_enable_cfg) {
    let mut i: i32 = 0 as i32;
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: v3: num_config %d\0".as_ptr()) as *const u8), ((b"hif_print_hal_shadow_register_cfg\0".as_ptr()) as *const u8), (*(cfg)).num_shadow_reg_v3_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cfg)).num_shadow_reg_v3_cfg))) { break '__kf_loop_1; }
            qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: i %d, val %x\0".as_ptr()) as *const u8), ((b"hif_print_hal_shadow_register_cfg\0".as_ptr()) as *const u8), i, ((*((*(cfg)).shadow_reg_v3_cfg).wrapping_offset((i) as isize))).addr);
        }
    }
}

// source line 4886
#[inline(always)]
unsafe extern "C" fn hif_config_rri_on_ddr(mut scn: *mut hif_softc) {
}

// source line 4914
unsafe extern "C" fn hif_update_rri_over_ddr_config(mut scn: *mut hif_softc, mut cfg: *mut pld_wlan_enable_cfg) {
}

// source line 4929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_wlan_enable(mut scn: *mut hif_softc) -> i32 {
    let mut hif_hdl: *mut hif_opaque_softc = ((scn) as *mut hif_opaque_softc);
    let mut tgt_info: *mut hif_target_info = hif_get_target_info_handle(hif_hdl);
    let mut cfg: pld_wlan_enable_cfg = { let mut __init: pld_wlan_enable_cfg = core::mem::zeroed();
__init.num_ce_tgt_cfg = (0 as u32);
__init };
    let mut mode: u32 = 0 as u32;
    let mut con_mode: u32 = hif_get_conparam(scn);
    hif_get_target_ce_config(scn, (((((&raw mut (cfg).ce_tgt_cfg)) as *mut *mut pld_ce_tgt_pipe_cfg)) as *mut *mut CE_pipe_config), (((&raw mut (cfg).num_ce_tgt_cfg)) as *mut u32), (((((&raw mut (cfg).ce_svc_cfg)) as *mut *mut pld_ce_svc_pipe_cfg)) as *mut *mut service_to_pipe), (((&raw mut (cfg).num_ce_svc_pipe_cfg)) as *mut u32), (((((&raw mut (cfg).shadow_reg_cfg)) as *mut *mut pld_shadow_reg_cfg)) as *mut *mut shadow_reg_cfg), (((&raw mut (cfg).num_shadow_reg_cfg)) as *mut u32));
    { let __lp = ((&raw mut (cfg).num_ce_tgt_cfg)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((24u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    { let __lp = ((&raw mut (cfg).num_ce_svc_pipe_cfg)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((12u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    { let __lp = ((&raw mut (cfg).num_shadow_reg_cfg)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((4u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    match (((*(tgt_info)).target_type) as i128) {
        31 | 34 | 37 | 38 | 40 | 42 => '__kf_sw_1: {
            hif_prepare_hal_shadow_reg_cfg_v3(scn, (((&raw mut (cfg))) as *mut pld_wlan_enable_cfg));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            hif_prepare_hal_shadow_register_cfg(scn, (((&raw mut (cfg).shadow_reg_v2_cfg)) as *mut *mut pld_shadow_reg_v2_cfg), (((((&raw mut (cfg).num_shadow_reg_v2_cfg)) as *mut u32)) as *mut i32));
            break '__kf_sw_1;
        },
    }
    hif_print_hal_shadow_register_cfg((((&raw mut (cfg))) as *mut pld_wlan_enable_cfg));
    hif_update_rri_over_ddr_config(scn, (((&raw mut (cfg))) as *mut pld_wlan_enable_cfg));
    if (((((5 as i32)) as u32)) == (con_mode)) {
        mode = (((1 as i32)) as u32);
    } else {
        if (((((7 as i32)) as u32)) == (con_mode)) {
            mode = (((7 as i32)) as u32);
        } else {
            if (((((10 as i32)) as u32)) == (con_mode)) {
                mode = (((10 as i32)) as u32);
            } else {
                if ((con_mode) == ((((8 as i32)) as u32))) {
                    mode = (((2 as i32)) as u32);
                } else {
                    mode = (0 as u32);
                }
            }
        }
    }
    return pld_wlan_enable((*((*(scn)).qdf_dev)).dev, (((&raw mut (cfg))) as *mut pld_wlan_enable_cfg), mode);
}

// source line 4991
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_prepare_epping_config(mut scn: *mut hif_softc, mut hif_state: *mut HIF_CE_state) {
    (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_epping_irq))) as *mut CE_attr);
    (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_epping))) as *mut CE_pipe_config);
    (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
    target_shadow_reg_cfg = (((&raw mut (target_shadow_reg_cfg_epping))) as *mut shadow_reg_cfg);
    shadow_cfg_sz = (((36u64)) as i32);
    (*(scn)).ce_count = (((12 as i32)) as u32);
}

// source line 5021
#[inline(always)]
unsafe extern "C" fn hif_set_ce_config_qcn7605(mut scn: *mut hif_softc, mut hif_state: *mut HIF_CE_state) {
    qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCN7605 not supported\0".as_ptr()) as *const u8), ((b"hif_set_ce_config_qcn7605\0".as_ptr()) as *const u8));
}

// source line 5030
#[inline(always)]
unsafe extern "C" fn hif_ce_service_init() {
    ce_service_srng_init();
}

// source line 5055
#[inline(always)]
unsafe extern "C" fn hif_ce_select_config_kiwi(mut hif_state: *mut HIF_CE_state) {
    let mut hif_ctx: *mut hif_softc = ((hif_state) as *mut hif_softc);
    if pld_is_direct_link_supported((*((*(hif_ctx)).qdf_dev)).dev) {
        (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_kiwi_direct_link))) as *mut CE_attr);
        (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_kiwi_direct_link))) as *mut CE_pipe_config);
        (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
    } else {
        (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_kiwi))) as *mut CE_attr);
        (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_kiwi))) as *mut CE_pipe_config);
        (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
    }
}

// source line 5082
#[inline(always)]
unsafe extern "C" fn hif_ce_select_config_wcn7750(mut hif_state: *mut HIF_CE_state) {
    let mut hif_ctx: *mut hif_softc = ((hif_state) as *mut hif_softc);
    if pld_is_direct_link_supported((*((*(hif_ctx)).qdf_dev)).dev) {
        (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_wcn7750_direct_link))) as *mut CE_attr);
        (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_wcn7750_direct_link))) as *mut CE_pipe_config);
        (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
    } else {
        (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_wcn7750))) as *mut CE_attr);
        (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_wcn7750))) as *mut CE_pipe_config);
        (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
    }
}

// source line 5124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_prepare_config(mut scn: *mut hif_softc) {
    let mut mode: u32 = hif_get_conparam(scn);
    let mut hif_hdl: *mut hif_opaque_softc = ((scn) as *mut hif_opaque_softc);
    let mut tgt_info: *mut hif_target_info = hif_get_target_info_handle(hif_hdl);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut ret: i32 = 0 as i32;
    let mut msi_data_count: i32 = (0 as i32);
    let mut msi_data_start: i32 = (0 as i32);
    let mut msi_irq_start: i32 = (0 as i32);
    hif_ce_service_init();
    (*(hif_state)).ce_services = ce_services_attach(scn);
    ret = pld_get_user_msi_assignment((*((*(scn)).qdf_dev)).dev, ((b"CE\0".as_ptr()) as *mut u8), (((&raw mut (msi_data_count))) as *mut i32), (((((&raw mut (msi_data_start))) as *mut i32)) as *mut u32), (((((&raw mut (msi_irq_start))) as *mut i32)) as *mut u32));
    (*(scn)).ce_count = (*((*(scn)).hostdef)).d_HOST_CE_COUNT;
    (*(scn)).int_assignment = (((((((&raw mut (ce_int_context))) as *mut ce_int_assignment)).wrapping_offset((msi_data_count) as isize))) as *mut ce_int_assignment);
    (*(scn)).free_irq_done = ((0 as i32)) != 0;
    if ((mode) == ((((8 as i32)) as u32))) {
        hif_ce_prepare_epping_config(scn, hif_state);
        return;
    }
    match (((*(tgt_info)).target_type) as i128) {
        22 => '__kf_sw_1: {
            hif_set_ce_config_qcn7605(scn, hif_state);
            break '__kf_sw_1;
        },
        9 | 15 | 17 => '__kf_sw_1: {
            if (hif_is_attribute_set(scn, (((2 as i32)) as u32))) != 0 {
                (*(hif_state)).host_ce_config = (((&raw mut (host_lowdesc_ce_cfg_wlan_ar900b_nopktlog))) as *mut CE_attr);
            } else {
                if (hif_is_attribute_set(scn, (((1 as i32)) as u32))) != 0 {
                    (*(hif_state)).host_ce_config = (((&raw mut (host_lowdesc_ce_cfg_wlan_ar900b))) as *mut CE_attr);
                } else {
                    (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_ar900b))) as *mut CE_attr);
                }
            }
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_ar900b))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            break '__kf_sw_1;
        },
        7 | 10 => '__kf_sw_1: {
            if (hif_is_attribute_set(scn, (((1 as i32)) as u32))) != 0 {
                (*(hif_state)).host_ce_config = (((&raw mut (host_lowdesc_ce_cfg_wlan_ar9888))) as *mut CE_attr);
            } else {
                (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_ar9888))) as *mut CE_attr);
            }
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_ar9888))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((168u64)) as u32);
            break '__kf_sw_1;
        },
        20 | 24 | 25 => '__kf_sw_1: {
            if (((*(scn)).bus_type) == ((0 as i32))) {
                (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca8074_pci))) as *mut CE_attr);
                (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca8074_pci))) as *mut CE_pipe_config);
                (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
            } else {
                (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca8074))) as *mut CE_attr);
                (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca8074))) as *mut CE_pipe_config);
                (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
            }
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca6290))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca6290))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            (*(scn)).ce_count = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qcn9000))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qcn9000))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            (*(scn)).ce_count = (((6 as i32)) as u32);
            ((*(scn)).ini_cfg).disable_wake_irq = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            hif_set_ce_config_qcn9224(scn, hif_state);
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca5332))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca5332))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
            (*(scn)).ce_count = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qcn6122))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qcn6122))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            (*(scn)).ce_count = (((6 as i32)) as u32);
            ((*(scn)).ini_cfg).disable_wake_irq = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qcn9160))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qcn9160))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            (*(scn)).ce_count = (((6 as i32)) as u32);
            ((*(scn)).ini_cfg).disable_wake_irq = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        39 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qcn6432))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qcn6432))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
            (*(scn)).ce_count = (((12 as i32)) as u32);
            ((*(scn)).ini_cfg).disable_wake_irq = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        41 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca5424))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca5424))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
            (*(scn)).ce_count = (((12 as i32)) as u32);
            ((*(scn)).ini_cfg).disable_wake_irq = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca5018))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca5018))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            (*(scn)).ce_count = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca9574))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca9574))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca6390))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca6390))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            (*(scn)).ce_count = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca6490))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca6490))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            (*(scn)).ce_count = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qca6750))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qca6750))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            (*(scn)).ce_count = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            hif_ce_select_config_wcn7750(hif_state);
            (*(scn)).ce_count = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_qcc2072))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_qcc2072))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            (*(scn)).ce_count = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        31 | 34 | 37 => '__kf_sw_1: {
            hif_ce_select_config_kiwi(hif_state);
            (*(scn)).ce_count = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            if (hif_is_attribute_set(scn, (((2 as i32)) as u32))) != 0 {
                (*(hif_state)).host_ce_config = (((&raw mut (host_lowdesc_ce_config_wlan_adrastea_nopktlog))) as *mut CE_attr);
                (*(hif_state)).target_ce_config = (((&raw mut (target_lowdesc_ce_config_wlan_adrastea_nopktlog))) as *mut CE_pipe_config);
                (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
            } else {
                (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_adrastea))) as *mut CE_attr);
                (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_adrastea))) as *mut CE_pipe_config);
                (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
            }
            break '__kf_sw_1;
        },
        38 => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan_wcn6450))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan_wcn6450))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((288u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(hif_state)).host_ce_config = (((&raw mut (host_ce_config_wlan))) as *mut CE_attr);
            (*(hif_state)).target_ce_config = (((&raw mut (target_ce_config_wlan))) as *mut CE_pipe_config);
            (*(hif_state)).target_ce_config_sz = (((216u64)) as u32);
            break '__kf_sw_1;
        },
    }
    {
        if (!((((*(scn)).ce_count) <= ((((12 as i32)) as u32))))) {
        }
    }
}

// source line 5357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_unconfig_ce(mut hif_sc: *mut hif_softc) {
    let mut pipe_num: i32 = 0 as i32;
    let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
    let mut hif_state: *mut HIF_CE_state = ((hif_sc) as *mut HIF_CE_state);
    let mut hif_hdl: *mut hif_opaque_softc = ((hif_sc) as *mut hif_opaque_softc);
    {
        pipe_num = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe_num; let __nv = (__old).wrapping_add(1); pipe_num = __nv; __old }; }
            if !(((((pipe_num) as u32)) < ((*(hif_sc)).ce_count))) { break '__kf_loop_1; }
            pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
            if !((*(pipe_info)).ce_hdl).is_null() {
                ce_unregister_irq(hif_state, (((((1 as i32)) << ((pipe_num) as u32))) as u32));
            }
        }
    }
    deinit_tasklet_workers(hif_hdl);
    {
        pipe_num = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = pipe_num; let __nv = (__old).wrapping_add(1); pipe_num = __nv; __old }; }
            if !(((((pipe_num) as u32)) < ((*(hif_sc)).ce_count))) { break '__kf_loop_2; }
            pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
            if !((*(pipe_info)).ce_hdl).is_null() {
                ce_fini((*(pipe_info)).ce_hdl);
                (*(pipe_info)).ce_hdl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_handle);
                (*(pipe_info)).buf_sz = (0 as u64);
                qdf_spinlock_destroy((((&raw mut (*(pipe_info)).recv_bufs_needed_lock)) as *mut qdf_spinlock));
            }
        }
    }
    if (*(hif_sc)).athdiag_procfs_inited {
        athdiag_procfs_remove();
        (*(hif_sc)).athdiag_procfs_inited = ((0 as i32)) != 0;
    }
}

// source line 5510
#[inline(always)]
unsafe extern "C" fn hif_post_static_buf_to_target(mut scn: *mut hif_softc) {
}

// source line 5514
#[inline(always)]
unsafe extern "C" fn hif_cleanup_static_buf_to_target(mut scn: *mut hif_softc) {
}

// source line 5525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_open(mut hif_sc: *mut hif_softc) -> u32 {
    let mut hif_state: *mut HIF_CE_state = ((hif_sc) as *mut HIF_CE_state);
    qdf_spinlock_create((((&raw mut (*(hif_state)).irq_reg_lock)) as *mut qdf_spinlock), ((b"hif_ce_open\0".as_ptr()) as *const u8), (5529 as i32));
    qdf_spinlock_create((((&raw mut (*(hif_state)).keep_awake_lock)) as *mut qdf_spinlock), ((b"hif_ce_open\0".as_ptr()) as *const u8), (5530 as i32));
    return (0 as u32);
}

// source line 5538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ce_close(mut hif_sc: *mut hif_softc) {
    let mut hif_state: *mut HIF_CE_state = ((hif_sc) as *mut HIF_CE_state);
    hif_cleanup_static_buf_to_target(hif_sc);
    qdf_spinlock_destroy((((&raw mut (*(hif_state)).irq_reg_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (*(hif_state)).keep_awake_lock)) as *mut qdf_spinlock));
}

// source line 5548
unsafe extern "C" fn hif_srng_sleep_state_adjust(mut scn: *mut hif_softc, mut sleep_ok: bool, mut wait_for_it: bool) -> i32 {
    return (0 as i32);
}

// source line 5555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_config_ce_by_id(mut scn: *mut hif_softc, mut pipe_num: i32) -> i32 {
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut hif_hdl: *mut hif_opaque_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
    let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
    let mut ce_state: *mut CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
    let mut attr: *mut CE_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_attr);
    let mut rv: i32 = 0 as i32;
    let mut unused: u64 = 0 as u64;
    let mut unused__1: u64 = 0 as u64;
    '__lbl_err: {
        '__lbl_skip: {
            hif_state = ((scn) as *mut HIF_CE_state);
            hif_hdl = ((scn) as *mut hif_opaque_softc);
            ce_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_state);
            rv = (0 as i32);
            if ((pipe_num) >= ((12 as i32))) {
                return ((22 as i32)).wrapping_neg();
            }
            pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
            (*(pipe_info)).pipe_num = ((pipe_num) as u8);
            (*(pipe_info)).HIF_CE_state = hif_state;
            attr = (((((*(hif_state)).host_ce_config).wrapping_offset((pipe_num) as isize))) as *mut CE_attr);
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((pipe_num) as isize))) as *mut CE_state);
            if !(ce_state).is_null() {
                rv = (8 as i32);
                break '__lbl_err;
            }
            (*(pipe_info)).ce_hdl = ce_init(scn, ((pipe_num) as u32), attr);
            ce_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((pipe_num) as isize))) as *mut CE_state);
            if (!(!(ce_state).is_null())) {
                {
                    unused = ((scn) as u64);
                    unused = unused;
                }
                rv = (16 as i32);
                break '__lbl_err;
            }
            qdf_spinlock_create((((&raw mut (*(pipe_info)).recv_bufs_needed_lock)) as *mut qdf_spinlock), ((b"hif_config_ce_by_id\0".as_ptr()) as *const u8), (5586 as i32));
            {
                if (!(!((*(pipe_info)).ce_hdl).is_null())) {
                }
            }
            if (!(!((*(pipe_info)).ce_hdl).is_null())) {
                rv = (16 as i32);
                {
                    unused__1 = ((scn) as u64);
                    unused__1 = unused__1;
                }
                break '__lbl_err;
            }
            (*(ce_state)).lro_data = qdf_lro_init();
            if ((((*(attr)).flags) & ((((32 as i32)) as u32)))) != 0 {
                (*(hif_state)).ce_diag = (*(pipe_info)).ce_hdl;
                break '__lbl_skip;
            }
            if (((((((hif_is_nss_wifi_enabled(scn)) as i32)) != 0) && (!(ce_state).is_null()))) && (((((*(ce_state)).htt_rx_data) as i32)) != 0)) {
                break '__lbl_skip;
            }
            (*(pipe_info)).buf_sz = (((*(attr)).src_sz_max) as u64);
            if (((*(attr)).dest_nentries) > ((0 as u32))) {
                atomic_set((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t), ((init_buffer_count((((((*(attr)).dest_nentries).wrapping_sub((((1 as i32)) as u32)))) as u64))) as i32));
                if ce_srng_based(scn) {
                    atomic_dec((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t));
                }
            } else {
                atomic_set((((&raw mut (*(pipe_info)).recv_bufs_needed)) as *mut atomic_t), (0 as i32));
            }
            ce_tasklet_init(hif_state, (((((1 as i32)) << ((pipe_num) as u32))) as u32));
            ce_register_irq(hif_state, (((((1 as i32)) << ((pipe_num) as u32))) as u32));
            init_tasklet_worker_by_ceid(hif_hdl, pipe_num);
        } // label: skip
        return (0 as i32);
    } // label: err
    return rv;
    0 as i32
}

// source line 5643
#[inline(always)]
unsafe extern "C" fn hif_gen_ce_id_history_idx_mapping(mut scn: *mut hif_softc) {
}

// source line 5659
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_config_ce(mut scn: *mut hif_softc) -> i32 {
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
    let mut pipe_num: i32 = 0 as i32;
    let mut rv: u32 = 0 as u32;
    let mut attr: *mut CE_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_attr);
    let mut unused: u64 = 0 as u64;
    '__lbl_err: {
        hif_state = ((scn) as *mut HIF_CE_state);
        rv = (0 as u32);
        (*(scn)).notice_send = ((1 as i32)) != 0;
        (*(scn)).ce_service_max_rx_ind_flush = (((32 as i32)) as u8);
        hif_post_static_buf_to_target(scn);
        (*(hif_state)).fw_indicator_address = (*((*(scn)).targetdef)).d_FW_INDICATOR_ADDRESS;
        hif_config_rri_on_ddr(scn);
        if ce_srng_based(scn) {
            ((*(scn)).bus_ops).hif_target_sleep_state_adjust = Some(hif_srng_sleep_state_adjust);
        }
        reset_ce_debug_history(scn);
        hif_gen_ce_id_history_idx_mapping(scn);
        {
            pipe_num = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pipe_num; let __nv = (__old).wrapping_add(1); pipe_num = __nv; __old }; }
                if !(((((pipe_num) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
                pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
                attr = (((((*(hif_state)).host_ce_config).wrapping_offset((pipe_num) as isize))) as *mut CE_attr);
                if ((((*(attr)).flags) & ((((64 as i32)) as u32)))) != 0 {
                    continue '__kf_loop_1;
                }
                if (hif_config_ce_by_id(scn, pipe_num)) != 0 {
                    break '__lbl_err;
                }
            }
        }
        if ((athdiag_procfs_init(((scn) as *mut core::ffi::c_void))) != ((0 as i32))) {
            {
                unused = ((scn) as u64);
                unused = unused;
            }
            break '__lbl_err;
        }
        (*(scn)).athdiag_procfs_inited = ((1 as i32)) != 0;
        __qdf_trace_noop((((61 as i32)) as u32), ((b"ce_init done\0".as_ptr()) as *const u8));
        __qdf_trace_noop((((61 as i32)) as u32), ((b"X, ret = %d\0".as_ptr()) as *const u8), rv);
        return ((((rv) != ((0 as u32)))) as i32);
    } // label: err
    hif_unconfig_ce(scn);
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: X, ret = %d\0".as_ptr()) as *const u8), ((b"hif_config_ce\0".as_ptr()) as *const u8), rv);
    return ((true) as i32);
    0 as i32
}

// source line 5739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_config_ce_pktlog(mut hif_hdl: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut pipe_num: i32 = 0 as i32;
    let mut qdf_status: u32 = 0 as u32;
    let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
    '__lbl_err: {
        scn = ((hif_hdl) as *mut hif_softc);
        hif_state = ((scn) as *mut HIF_CE_state);
        qdf_status = (((16 as i32)) as u32);
        if (!(!(scn).is_null())) {
            break '__lbl_err;
        }
        if (*(scn)).pktlog_init {
            return (0 as i32);
        }
        pipe_num = hif_get_pktlog_ce_num(scn);
        if ((pipe_num) < ((0 as i32))) {
            qdf_status = (((16 as i32)) as u32);
            break '__lbl_err;
        }
        pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipe_num) as isize))) as *mut HIF_CE_pipe_info);
        qdf_status = ((hif_config_ce_by_id(scn, pipe_num)) as u32);
        if ((qdf_status) == ((((8 as i32)) as u32))) {
            return (0 as i32);
        }
        qdf_status = ((hif_config_irq_by_ceid(scn, pipe_num)) as u32);
        if ((qdf_status) < ((0 as u32))) {
            break '__lbl_err;
        }
        qdf_status = ((hif_completion_thread_startup_by_ceid(hif_state, pipe_num)) as u32);
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start hif thread\0".as_ptr()) as *const u8), ((b"hif_config_ce_pktlog\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        qdf_status = hif_post_recv_buffers_for_pipe(pipe_info);
        if (!((((0 as u32)) == (qdf_status)))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post buffers\0".as_ptr()) as *const u8), ((b"hif_config_ce_pktlog\0".as_ptr()) as *const u8));
            return ((qdf_status) as i32);
        }
        (*(scn)).pktlog_init = ((1 as i32)) != 0;
        return ((((qdf_status) != ((0 as u32)))) as i32);
    } // label: err
    __qdf_trace_noop((((61 as i32)) as u32), ((b"X, ret = %d\0".as_ptr()) as *const u8), qdf_status);
    return ((true) as i32);
    0 as i32
}

// source line 6058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_map_service_to_pipe(mut hif_hdl: *mut hif_opaque_softc, mut svc_id: u16, mut ul_pipe: *mut u8, mut dl_pipe: *mut u8, mut ul_is_polled: *mut i32, mut dl_is_polled: *mut i32) -> i32 {
    let mut status: i32 = ((22 as i32)).wrapping_neg();
    let mut i: u32 = 0 as u32;
    let mut element: service_to_pipe = core::mem::zeroed::<service_to_pipe>();
    let mut tgt_svc_map_to_use: *mut service_to_pipe = (core::ptr::null_mut::<core::ffi::c_void>() as *mut service_to_pipe);
    let mut sz_tgt_svc_map_to_use: u32 = 0 as u32;
    let mut scn: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut dl_updated: bool = ((0 as i32)) != 0;
    let mut ul_updated: bool = ((0 as i32)) != 0;
    hif_select_service_to_pipe_map(scn, (((&raw mut (tgt_svc_map_to_use))) as *mut *mut service_to_pipe), (((&raw mut (sz_tgt_svc_map_to_use))) as *mut u32));
    (*(dl_is_polled)) = (0 as i32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ({ let __a: u64 = ((sz_tgt_svc_map_to_use) as u64); let __b: u64 = (12u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            memcpy((((((&raw mut (element))) as *mut service_to_pipe)) as *mut core::ffi::c_void), ((((((tgt_svc_map_to_use).wrapping_offset((i) as isize))) as *mut service_to_pipe)) as *const core::ffi::c_void), (12u64));
            if (((element).service_id) == (((svc_id) as u32))) {
                if (((element).pipedir) == ((((2 as i32)) as u32))) {
                    (*(ul_pipe)) = (((element).pipenum) as u8);
                    (*(ul_is_polled)) = ((((((((*((*(hif_state)).host_ce_config).wrapping_offset(((*(ul_pipe))) as isize))).flags) & ((((8 as i32)) as u32)))) != ((0 as u32)))) as i32);
                    ul_updated = ((1 as i32)) != 0;
                } else {
                    if (((element).pipedir) == ((((1 as i32)) as u32))) {
                        (*(dl_pipe)) = (((element).pipenum) as u8);
                        dl_updated = ((1 as i32)) != 0;
                    }
                }
                status = (0 as i32);
            }
        }
    }
    if ((((ul_updated) as i32)) == ((0 as i32))) {
        __qdf_trace_noop((((61 as i32)) as u32), ((b"ul pipe is NOT updated for service %d\0".as_ptr()) as *const u8), ((svc_id) as i32));
    }
    if ((((dl_updated) as i32)) == ((0 as i32))) {
        __qdf_trace_noop((((61 as i32)) as u32), ((b"dl pipe is NOT updated for service %d\0".as_ptr()) as *const u8), ((svc_id) as i32));
    }
    return status;
}

// source line 6150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_dump_ce_registers(mut scn: *mut hif_softc) -> i32 {
    let mut hif_hdl: *mut hif_opaque_softc = ((scn) as *mut hif_opaque_softc);
    let mut ce_reg_address: u32 = (*((*(scn)).target_ce_def)).d_CE0_BASE_ADDRESS;
    let mut ce_reg_values: [u32; 22] = core::mem::zeroed::<[u32; 22]>();
    let mut ce_reg_word_size: u32 = (((22 as i32)) as u32);
    let mut i: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = ce_reg_address; let __nv = __old.wrapping_add((((1024 as i32)) as u32)); ce_reg_address = __nv; __nv } }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))).is_null())) {
                __qdf_trace_noop((((61 as i32)) as u32), ((b"CE%d not used\0".as_ptr()) as *const u8), ((i) as i32));
                continue '__kf_loop_1;
            }
            status = hif_diag_read_mem(hif_hdl, ce_reg_address, (((((((((&raw mut (ce_reg_values))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8), ((((((ce_reg_word_size) as u64)).wrapping_mul((4u64)))) as i32));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Dumping CE register failed!\0".as_ptr()) as *const u8), ((b"hif_dump_ce_registers\0".as_ptr()) as *const u8));
                return ((13 as i32)).wrapping_neg();
            }
            __qdf_trace_noop((((61 as i32)) as u32), ((b"CE%d=>\0".as_ptr()) as *const u8), ((i) as i32));
            qdf_trace_hex_dump((((61 as i32)) as u32), (((8 as i32)) as u32), (((((((((((&raw mut (ce_reg_values))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut u8)) as *mut core::ffi::c_void), ((((((ce_reg_word_size) as u64)).wrapping_mul((4u64)))) as i32));
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ADDR:[0x%08X], SR_WR_INDEX:%d\0".as_ptr()) as *const u8), ((b"hif_dump_ce_registers\0".as_ptr()) as *const u8), ((ce_reg_address).wrapping_add((*((*(scn)).targetdef)).d_SR_WR_INDEX_ADDRESS)), (*((((&raw mut (ce_reg_values))) as *mut u32)).wrapping_offset(({ let __a: u32 = (*((*(scn)).targetdef)).d_SR_WR_INDEX_ADDRESS; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)));
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ADDR:[0x%08X], CURRENT_SRRI:%d\0".as_ptr()) as *const u8), ((b"hif_dump_ce_registers\0".as_ptr()) as *const u8), ((ce_reg_address).wrapping_add((*((*(scn)).target_ce_def)).d_CURRENT_SRRI_ADDRESS)), (*((((&raw mut (ce_reg_values))) as *mut u32)).wrapping_offset(({ let __a: u32 = (*((*(scn)).target_ce_def)).d_CURRENT_SRRI_ADDRESS; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)));
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ADDR:[0x%08X], DST_WR_INDEX:%d\0".as_ptr()) as *const u8), ((b"hif_dump_ce_registers\0".as_ptr()) as *const u8), ((ce_reg_address).wrapping_add((*((*(scn)).target_ce_def)).d_DST_WR_INDEX_ADDRESS)), (*((((&raw mut (ce_reg_values))) as *mut u32)).wrapping_offset(({ let __a: u32 = (*((*(scn)).target_ce_def)).d_DST_WR_INDEX_ADDRESS; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)));
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ADDR:[0x%08X], CURRENT_DRRI:%d\0".as_ptr()) as *const u8), ((b"hif_dump_ce_registers\0".as_ptr()) as *const u8), ((ce_reg_address).wrapping_add((*((*(scn)).target_ce_def)).d_CURRENT_DRRI_ADDRESS)), (*((((&raw mut (ce_reg_values))) as *mut u32)).wrapping_offset(({ let __a: u32 = (*((*(scn)).target_ce_def)).d_CURRENT_DRRI_ADDRESS; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)));
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ---\0".as_ptr()) as *const u8), ((b"hif_dump_ce_registers\0".as_ptr()) as *const u8));
        }
    }
    return (0 as i32);
}

// source line 6249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_attribute(mut osc: *mut hif_opaque_softc, mut hif_attrib: u8) {
    let mut scn: *mut hif_softc = ((osc) as *mut hif_softc);
    (*(scn)).hif_attribute = ((hif_attrib) as u32);
}

// source line 6257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_disable_interrupt(mut osc: *mut hif_opaque_softc, mut pipe_num: u32) {
    let mut scn: *mut hif_softc = ((osc) as *mut hif_softc);
    let mut CE_state: *mut CE_state = (((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((pipe_num) as isize))) as *mut CE_state);
    let mut ctrl_addr: u32 = (*(CE_state)).ctrl_addr;
    hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0);
    iowrite32(((ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((!((*((*(scn)).target_ce_def)).d_HOST_IE_COPY_COMPLETE_MASK)))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((((ctrl_addr).wrapping_add((*((*(scn)).target_ce_def)).d_HOST_IE_ADDRESS))) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0);
}

// source line 6277
#[inline(always)]
unsafe extern "C" fn hif_fw_event_handler(mut hif_state: *mut HIF_CE_state) {
    let mut msg_callbacks: *mut hif_msg_callbacks = (((&raw mut (*(hif_state)).msg_callbacks_current)) as *mut hif_msg_callbacks);
    if (!(((*(msg_callbacks)).fwEventHandler).is_some())) {
        return;
    }
    (((*(msg_callbacks)).fwEventHandler).unwrap_unchecked())((*(msg_callbacks)).Context, (((16 as i32)) as u32));
}

// source line 6302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_fw_interrupt_handler(mut irq: i32, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut scn: *mut hif_softc = ((arg) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut fw_indicator_address: u32 = 0 as u32;
    let mut fw_indicator: u32 = 0 as u32;
    if ((hif_target_sleep_state_adjust(scn, ((0 as i32)) != 0, ((1 as i32)) != 0)) < ((0 as i32))) {
        return (0 as u32);
    }
    fw_indicator_address = (*(hif_state)).fw_indicator_address;
    fw_indicator = ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((fw_indicator_address) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if ((((fw_indicator) != ((((!((0 as i32)))) as u32)))) && ((((fw_indicator) & ((*((*(scn)).hostdef)).d_FW_IND_EVENT_PENDING))) != 0)) {
        iowrite32(((fw_indicator) & ((!((*((*(scn)).hostdef)).d_FW_IND_EVENT_PENDING)))), ((((((*(scn)).mem) as *mut u8).wrapping_offset((fw_indicator_address) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        if ((hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0)) < ((0 as i32))) {
            return (((1 as i32)) as u32);
        }
        if (*(hif_state)).started {
            hif_fw_event_handler(hif_state);
        } else {
            {
                if ((((debug_hif).CurrentMask) & ((((1 as i32)) as u32)))) != 0 {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: Early firmware event indicated 0x%x\n\0".as_ptr()) as *const u8), ((b"hif_fw_interrupt_handler\0".as_ptr()) as *const u8), ((b"hif_fw_interrupt_handler\0".as_ptr()) as *const u8), fw_indicator);
                }
            }
        }
    } else {
        if ((hif_target_sleep_state_adjust(scn, ((1 as i32)) != 0, ((0 as i32)) != 0)) < ((0 as i32))) {
            return (((1 as i32)) as u32);
        }
    }
    return (((1 as i32)) as u32);
}

// source line 6361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_wlan_disable(mut scn: *mut hif_softc) {
    let mut mode: u32 = 0 as u32;
    let mut con_mode: u32 = hif_get_conparam(scn);
    if (((*(scn)).target_status) == ((((1 as i32)) as u32))) {
        return;
    }
    if (((((5 as i32)) as u32)) == (con_mode)) {
        mode = (((1 as i32)) as u32);
    } else {
        if ((con_mode) == ((((8 as i32)) as u32))) {
            mode = (((2 as i32)) as u32);
        } else {
            mode = (0 as u32);
        }
    }
    pld_wlan_disable((*((*(scn)).qdf_dev)).dev, mode);
}

// source line 6379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_wake_ce_id(mut scn: *mut hif_softc, mut ce_id: *mut u8) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut ul_pipe: u8 = 0 as u8;
    let mut dl_pipe: u8 = 0 as u8;
    let mut ul_is_polled: i32 = 0 as i32;
    let mut dl_is_polled: i32 = 0 as i32;
    status = hif_map_service_to_pipe(((scn) as *mut hif_opaque_softc), (((1 as i32)) as u16), (((&raw mut (ul_pipe))) as *mut u8), (((&raw mut (dl_pipe))) as *mut u8), (((&raw mut (ul_is_polled))) as *mut i32), (((&raw mut (dl_is_polled))) as *mut i32));
    if (status) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to map pipe: %d\0".as_ptr()) as *const u8), ((b"hif_get_wake_ce_id\0".as_ptr()) as *const u8), status);
        return status;
    }
    (*(ce_id)) = dl_pipe;
    return (0 as i32);
}

// source line 6400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_fw_diag_ce_id(mut scn: *mut hif_softc, mut ce_id: *mut u8) -> i32 {
    let mut status: i32 = 0 as i32;
    let mut ul_pipe: u8 = 0 as u8;
    let mut dl_pipe: u8 = 0 as u8;
    let mut ul_is_polled: i32 = 0 as i32;
    let mut dl_is_polled: i32 = 0 as i32;
    status = hif_map_service_to_pipe(((scn) as *mut hif_opaque_softc), (((263 as i32)) as u16), (((&raw mut (ul_pipe))) as *mut u8), (((&raw mut (dl_pipe))) as *mut u8), (((&raw mut (ul_is_polled))) as *mut i32), (((&raw mut (dl_is_polled))) as *mut i32));
    if (status) != 0 {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to map pipe: %d\0".as_ptr()) as *const u8), ((b"hif_get_fw_diag_ce_id\0".as_ptr()) as *const u8), status);
        return status;
    }
    (*(ce_id)) = dl_pipe;
    return (0 as i32);
}

// source line 6431
unsafe extern "C" fn ce_get_index_info(mut scn: *mut hif_softc, mut ce_state: *mut core::ffi::c_void, mut info: *mut ce_index) -> i32 {
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    return (((*((*(hif_state)).ce_services)).ce_get_index_info).unwrap_unchecked())(scn, ce_state, info);
}

// source line 6439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_log_ce_info(mut scn: *mut hif_softc, mut data: *mut u8, mut offset: *mut u32) {
    let mut info: hang_event_info = { let mut __init: hang_event_info = core::mem::zeroed();
__init.tlv_header = (0 as u16);
__init };
    static mut tracked_ce: u32 = (((1566 as u64)) as u32);
    let mut curr_index: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    let mut size: u16 = 0 as u16;
    core::ptr::write_unaligned(((&raw mut (info).active_tasklet_count)) as *mut u8, ((qdf_atomic_read((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t))) as u8));
    core::ptr::write_unaligned(((&raw mut (info).active_grp_tasklet_cnt)) as *mut u8, ((qdf_atomic_read((((&raw mut (*(scn)).active_grp_tasklet_cnt)) as *mut atomic_t))) as u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            if (((!((((((tracked_ce) as u64)) & ((((1 as u64)) << ((((i) as i32)) as u32))))) != 0))) || ((!(!((*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))).is_null())))) {
                continue '__kf_loop_1;
            }
            if (ce_get_index_info(scn, (*((((&raw mut (*(scn)).ce_id_to_state)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)), (((((((&raw mut (info).ce_info)) as *mut ce_index)).wrapping_offset((curr_index) as isize))) as *mut ce_index))) != 0 {
                continue '__kf_loop_1;
            }
            { let __old = curr_index; let __nv = (__old).wrapping_add(1); curr_index = __nv; __old };
        }
    }
    core::ptr::write_unaligned(((&raw mut (info).ce_count)) as *mut u8, curr_index);
    size = (((((113u64)).wrapping_sub((((((((12 as i32)).wrapping_sub(((core::ptr::read_unaligned(((&raw mut (info).ce_count)) as *const u8)) as i32)))) as u64)).wrapping_mul((9u64)))))) as u16);
    if (((((*(offset))).wrapping_add(((size) as u32)))) > ((((195 as i32)) as u32))) {
        return;
    }
    (*((((&raw mut (info).tlv_header)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((((((2048 as i32)) as u64)) | (((((((size) as u64)).wrapping_sub((2u64)))) & ((((255 as i32)) as u64)))))) as u16);
    qdf_mem_copy((((data).wrapping_offset(((*(offset))) as isize)) as *mut core::ffi::c_void), (((((&raw mut (info))) as *mut hang_event_info)) as *const core::ffi::c_void), ((size) as u32));
    (*(offset)) = (((*(offset))).wrapping_add(((size) as u32)));
}

// source line 6481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_irq_config_by_ceid(mut scn: *mut hif_opaque_softc, mut ce_id: u8, mut addr: u64, mut data: u32) -> u32 {
    let mut hif_ctx: *mut hif_softc = ((scn) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    if ((*((*(hif_state)).ce_services)).ce_set_irq_config_by_ceid).is_some() {
        return (((*((*(hif_state)).ce_services)).ce_set_irq_config_by_ceid).unwrap_unchecked())(hif_ctx, ce_id, addr, data);
    }
    return (((11 as i32)) as u32);
}

// source line 6497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_direct_link_ce_dest_srng_buffers(mut scn: *mut hif_opaque_softc, mut dma_addr: *mut *mut u64, mut buf_size: *mut u32) -> u16 {
    let mut hif_ctx: *mut hif_softc = ((scn) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut ce_services: *mut ce_ops = (*(hif_state)).ce_services;
    if ((*(ce_services)).ce_get_direct_link_dest_buffers).is_some() {
        return (((*(ce_services)).ce_get_direct_link_dest_buffers).unwrap_unchecked())(hif_ctx, dma_addr, buf_size);
    }
    return (0 as u16);
}

// source line 6514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_direct_link_ce_srng_info(mut scn: *mut hif_opaque_softc, mut info: *mut hif_direct_link_ce_info, mut max_ce_info_len: u8) -> u32 {
    let mut hif_ctx: *mut hif_softc = ((scn) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut ce_services: *mut ce_ops = (*(hif_state)).ce_services;
    if ((*(ce_services)).ce_get_direct_link_ring_info).is_some() {
        return (((*(ce_services)).ce_get_direct_link_ring_info).unwrap_unchecked())(hif_ctx, info, max_ce_info_len);
    }
    return (((11 as i32)) as u32);
}

