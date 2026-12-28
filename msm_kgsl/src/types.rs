// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum a5xx_rbbm_debbus_id
pub const A5XX_RBBM_DBGBUS_CP: u32 = 1 as u32;
pub const A5XX_RBBM_DBGBUS_RBBM: u32 = 2 as u32;
pub const A5XX_RBBM_DBGBUS_VBIF: u32 = 3 as u32;
pub const A5XX_RBBM_DBGBUS_HLSQ: u32 = 4 as u32;
pub const A5XX_RBBM_DBGBUS_UCHE: u32 = 5 as u32;
pub const A5XX_RBBM_DBGBUS_DPM: u32 = 6 as u32;
pub const A5XX_RBBM_DBGBUS_TESS: u32 = 7 as u32;
pub const A5XX_RBBM_DBGBUS_PC: u32 = 8 as u32;
pub const A5XX_RBBM_DBGBUS_VFDP: u32 = 9 as u32;
pub const A5XX_RBBM_DBGBUS_VPC: u32 = 10 as u32;
pub const A5XX_RBBM_DBGBUS_TSE: u32 = 11 as u32;
pub const A5XX_RBBM_DBGBUS_RAS: u32 = 12 as u32;
pub const A5XX_RBBM_DBGBUS_VSC: u32 = 13 as u32;
pub const A5XX_RBBM_DBGBUS_COM: u32 = 14 as u32;
pub const A5XX_RBBM_DBGBUS_DCOM: u32 = 15 as u32;
pub const A5XX_RBBM_DBGBUS_LRZ: u32 = 16 as u32;
pub const A5XX_RBBM_DBGBUS_A2D_DSP: u32 = 17 as u32;
pub const A5XX_RBBM_DBGBUS_CCUFCHE: u32 = 18 as u32;
pub const A5XX_RBBM_DBGBUS_GPMU: u32 = 19 as u32;
pub const A5XX_RBBM_DBGBUS_RBP: u32 = 20 as u32;
pub const A5XX_RBBM_DBGBUS_HM: u32 = 21 as u32;
pub const A5XX_RBBM_DBGBUS_RBBM_CFG: u32 = 22 as u32;
pub const A5XX_RBBM_DBGBUS_VBIF_CX: u32 = 23 as u32;
pub const A5XX_RBBM_DBGBUS_GPC: u32 = 29 as u32;
pub const A5XX_RBBM_DBGBUS_LARC: u32 = 30 as u32;
pub const A5XX_RBBM_DBGBUS_HLSQ_SPTP: u32 = 31 as u32;
pub const A5XX_RBBM_DBGBUS_RB_0: u32 = 32 as u32;
pub const A5XX_RBBM_DBGBUS_RB_1: u32 = 33 as u32;
pub const A5XX_RBBM_DBGBUS_RB_2: u32 = 34 as u32;
pub const A5XX_RBBM_DBGBUS_RB_3: u32 = 35 as u32;
pub const A5XX_RBBM_DBGBUS_CCU_0: u32 = 40 as u32;
pub const A5XX_RBBM_DBGBUS_CCU_1: u32 = 41 as u32;
pub const A5XX_RBBM_DBGBUS_CCU_2: u32 = 42 as u32;
pub const A5XX_RBBM_DBGBUS_CCU_3: u32 = 43 as u32;
pub const A5XX_RBBM_DBGBUS_A2D_RAS_0: u32 = 48 as u32;
pub const A5XX_RBBM_DBGBUS_A2D_RAS_1: u32 = 49 as u32;
pub const A5XX_RBBM_DBGBUS_A2D_RAS_2: u32 = 50 as u32;
pub const A5XX_RBBM_DBGBUS_A2D_RAS_3: u32 = 51 as u32;
pub const A5XX_RBBM_DBGBUS_VFD_0: u32 = 56 as u32;
pub const A5XX_RBBM_DBGBUS_VFD_1: u32 = 57 as u32;
pub const A5XX_RBBM_DBGBUS_VFD_2: u32 = 58 as u32;
pub const A5XX_RBBM_DBGBUS_VFD_3: u32 = 59 as u32;
pub const A5XX_RBBM_DBGBUS_SP_0: u32 = 64 as u32;
pub const A5XX_RBBM_DBGBUS_SP_1: u32 = 65 as u32;
pub const A5XX_RBBM_DBGBUS_SP_2: u32 = 66 as u32;
pub const A5XX_RBBM_DBGBUS_SP_3: u32 = 67 as u32;
pub const A5XX_RBBM_DBGBUS_TPL1_0: u32 = 72 as u32;
pub const A5XX_RBBM_DBGBUS_TPL1_1: u32 = 73 as u32;
pub const A5XX_RBBM_DBGBUS_TPL1_2: u32 = 74 as u32;
pub const A5XX_RBBM_DBGBUS_TPL1_3: u32 = 75 as u32;

// enum a5xx_shader_obj
pub const A5XX_TP_W_MEMOBJ: u32 = 1 as u32;
pub const A5XX_TP_W_SAMPLER: u32 = 2 as u32;
pub const A5XX_TP_W_MIPMAP_BASE: u32 = 3 as u32;
pub const A5XX_TP_W_MEMOBJ_TAG: u32 = 4 as u32;
pub const A5XX_TP_W_SAMPLER_TAG: u32 = 5 as u32;
pub const A5XX_TP_S_3D_MEMOBJ: u32 = 6 as u32;
pub const A5XX_TP_S_3D_SAMPLER: u32 = 7 as u32;
pub const A5XX_TP_S_3D_MEMOBJ_TAG: u32 = 8 as u32;
pub const A5XX_TP_S_3D_SAMPLER_TAG: u32 = 9 as u32;
pub const A5XX_TP_S_CS_MEMOBJ: u32 = 10 as u32;
pub const A5XX_TP_S_CS_SAMPLER: u32 = 11 as u32;
pub const A5XX_TP_S_CS_MEMOBJ_TAG: u32 = 12 as u32;
pub const A5XX_TP_S_CS_SAMPLER_TAG: u32 = 13 as u32;
pub const A5XX_SP_W_INSTR: u32 = 14 as u32;
pub const A5XX_SP_W_CONST: u32 = 15 as u32;
pub const A5XX_SP_W_UAV_SIZE: u32 = 16 as u32;
pub const A5XX_SP_W_CB_SIZE: u32 = 17 as u32;
pub const A5XX_SP_W_UAV_BASE: u32 = 18 as u32;
pub const A5XX_SP_W_CB_BASE: u32 = 19 as u32;
pub const A5XX_SP_W_INST_TAG: u32 = 20 as u32;
pub const A5XX_SP_W_STATE: u32 = 21 as u32;
pub const A5XX_SP_S_3D_INSTR: u32 = 22 as u32;
pub const A5XX_SP_S_3D_CONST: u32 = 23 as u32;
pub const A5XX_SP_S_3D_CB_BASE: u32 = 24 as u32;
pub const A5XX_SP_S_3D_CB_SIZE: u32 = 25 as u32;
pub const A5XX_SP_S_3D_UAV_BASE: u32 = 26 as u32;
pub const A5XX_SP_S_3D_UAV_SIZE: u32 = 27 as u32;
pub const A5XX_SP_S_CS_INSTR: u32 = 28 as u32;
pub const A5XX_SP_S_CS_CONST: u32 = 29 as u32;
pub const A5XX_SP_S_CS_CB_BASE: u32 = 30 as u32;
pub const A5XX_SP_S_CS_CB_SIZE: u32 = 31 as u32;
pub const A5XX_SP_S_CS_UAV_BASE: u32 = 32 as u32;
pub const A5XX_SP_S_CS_UAV_SIZE: u32 = 33 as u32;
pub const A5XX_SP_S_3D_INSTR_DIRTY: u32 = 34 as u32;
pub const A5XX_SP_S_3D_CONST_DIRTY: u32 = 35 as u32;
pub const A5XX_SP_S_3D_CB_BASE_DIRTY: u32 = 36 as u32;
pub const A5XX_SP_S_3D_CB_SIZE_DIRTY: u32 = 37 as u32;
pub const A5XX_SP_S_3D_UAV_BASE_DIRTY: u32 = 38 as u32;
pub const A5XX_SP_S_3D_UAV_SIZE_DIRTY: u32 = 39 as u32;
pub const A5XX_SP_S_CS_INSTR_DIRTY: u32 = 40 as u32;
pub const A5XX_SP_S_CS_CONST_DIRTY: u32 = 41 as u32;
pub const A5XX_SP_S_CS_CB_BASE_DIRTY: u32 = 42 as u32;
pub const A5XX_SP_S_CS_CB_SIZE_DIRTY: u32 = 43 as u32;
pub const A5XX_SP_S_CS_UAV_BASE_DIRTY: u32 = 44 as u32;
pub const A5XX_SP_S_CS_UAV_SIZE_DIRTY: u32 = 45 as u32;
pub const A5XX_HLSQ_ICB: u32 = 46 as u32;
pub const A5XX_HLSQ_ICB_DIRTY: u32 = 47 as u32;
pub const A5XX_HLSQ_ICB_CB_BASE_DIRTY: u32 = 48 as u32;
pub const A5XX_SP_POWER_RESTORE_RAM: u32 = 64 as u32;
pub const A5XX_SP_POWER_RESTORE_RAM_TAG: u32 = 65 as u32;
pub const A5XX_TP_POWER_RESTORE_RAM: u32 = 66 as u32;
pub const A5XX_TP_POWER_RESTORE_RAM_TAG: u32 = 67 as u32;

// enum a6xx_debugbus_id
pub const A6XX_DBGBUS_CP: u32 = 1 as u32;
pub const A6XX_DBGBUS_RBBM: u32 = 2 as u32;
pub const A6XX_DBGBUS_VBIF: u32 = 3 as u32;
pub const A6XX_DBGBUS_HLSQ: u32 = 4 as u32;
pub const A6XX_DBGBUS_UCHE: u32 = 5 as u32;
pub const A6XX_DBGBUS_DPM: u32 = 6 as u32;
pub const A6XX_DBGBUS_TESS: u32 = 7 as u32;
pub const A6XX_DBGBUS_PC: u32 = 8 as u32;
pub const A6XX_DBGBUS_VFDP: u32 = 9 as u32;
pub const A6XX_DBGBUS_VPC: u32 = 10 as u32;
pub const A6XX_DBGBUS_TSE: u32 = 11 as u32;
pub const A6XX_DBGBUS_RAS: u32 = 12 as u32;
pub const A6XX_DBGBUS_VSC: u32 = 13 as u32;
pub const A6XX_DBGBUS_COM: u32 = 14 as u32;
pub const A6XX_DBGBUS_LRZ: u32 = 16 as u32;
pub const A6XX_DBGBUS_A2D: u32 = 17 as u32;
pub const A6XX_DBGBUS_CCUFCHE: u32 = 18 as u32;
pub const A6XX_DBGBUS_GMU_CX: u32 = 19 as u32;
pub const A6XX_DBGBUS_RBP: u32 = 20 as u32;
pub const A6XX_DBGBUS_DCS: u32 = 21 as u32;
pub const A6XX_DBGBUS_RBBM_CFG: u32 = 22 as u32;
pub const A6XX_DBGBUS_CX: u32 = 23 as u32;
pub const A6XX_DBGBUS_GMU_GX: u32 = 24 as u32;
pub const A6XX_DBGBUS_TPFCHE: u32 = 25 as u32;
pub const A6XX_DBGBUS_GBIF_GX: u32 = 26 as u32;
pub const A6XX_DBGBUS_GPC: u32 = 29 as u32;
pub const A6XX_DBGBUS_LARC: u32 = 30 as u32;
pub const A6XX_DBGBUS_HLSQ_SPTP: u32 = 31 as u32;
pub const A6XX_DBGBUS_RB_0: u32 = 32 as u32;
pub const A6XX_DBGBUS_RB_1: u32 = 33 as u32;
pub const A6XX_DBGBUS_RB_2: u32 = 34 as u32;
pub const A6XX_DBGBUS_UCHE_WRAPPER: u32 = 36 as u32;
pub const A6XX_DBGBUS_CCU_0: u32 = 40 as u32;
pub const A6XX_DBGBUS_CCU_1: u32 = 41 as u32;
pub const A6XX_DBGBUS_CCU_2: u32 = 42 as u32;
pub const A6XX_DBGBUS_VFD_0: u32 = 56 as u32;
pub const A6XX_DBGBUS_VFD_1: u32 = 57 as u32;
pub const A6XX_DBGBUS_VFD_2: u32 = 58 as u32;
pub const A6XX_DBGBUS_VFD_3: u32 = 59 as u32;
pub const A6XX_DBGBUS_VFD_4: u32 = 60 as u32;
pub const A6XX_DBGBUS_VFD_5: u32 = 61 as u32;
pub const A6XX_DBGBUS_SP_0: u32 = 64 as u32;
pub const A6XX_DBGBUS_SP_1: u32 = 65 as u32;
pub const A6XX_DBGBUS_SP_2: u32 = 66 as u32;
pub const A6XX_DBGBUS_TPL1_0: u32 = 72 as u32;
pub const A6XX_DBGBUS_TPL1_1: u32 = 73 as u32;
pub const A6XX_DBGBUS_TPL1_2: u32 = 74 as u32;
pub const A6XX_DBGBUS_TPL1_3: u32 = 75 as u32;
pub const A6XX_DBGBUS_TPL1_4: u32 = 76 as u32;
pub const A6XX_DBGBUS_TPL1_5: u32 = 77 as u32;
pub const A6XX_DBGBUS_SPTP_0: u32 = 88 as u32;
pub const A6XX_DBGBUS_SPTP_1: u32 = 89 as u32;
pub const A6XX_DBGBUS_SPTP_2: u32 = 90 as u32;
pub const A6XX_DBGBUS_SPTP_3: u32 = 91 as u32;
pub const A6XX_DBGBUS_SPTP_4: u32 = 92 as u32;
pub const A6XX_DBGBUS_SPTP_5: u32 = 93 as u32;

// enum a6xx_shader_obj
pub const A6XX_TP0_TMO_DATA: u32 = 9 as u32;
pub const A6XX_TP0_SMO_DATA: u32 = 10 as u32;
pub const A6XX_TP0_MIPMAP_BASE_DATA: u32 = 11 as u32;
pub const A6XX_TP1_TMO_DATA: u32 = 25 as u32;
pub const A6XX_TP1_SMO_DATA: u32 = 26 as u32;
pub const A6XX_TP1_MIPMAP_BASE_DATA: u32 = 27 as u32;
pub const A6XX_SP_INST_DATA: u32 = 41 as u32;
pub const A6XX_SP_LB_0_DATA: u32 = 42 as u32;
pub const A6XX_SP_LB_1_DATA: u32 = 43 as u32;
pub const A6XX_SP_LB_2_DATA: u32 = 44 as u32;
pub const A6XX_SP_LB_3_DATA: u32 = 45 as u32;
pub const A6XX_SP_LB_4_DATA: u32 = 46 as u32;
pub const A6XX_SP_LB_5_DATA: u32 = 47 as u32;
pub const A6XX_SP_CB_BINDLESS_DATA: u32 = 48 as u32;
pub const A6XX_SP_CB_LEGACY_DATA: u32 = 49 as u32;
pub const A6XX_SP_UAV_DATA: u32 = 50 as u32;
pub const A6XX_SP_INST_TAG: u32 = 51 as u32;
pub const A6XX_SP_CB_BINDLESS_TAG: u32 = 52 as u32;
pub const A6XX_SP_TMO_UMO_TAG: u32 = 53 as u32;
pub const A6XX_SP_SMO_TAG: u32 = 54 as u32;
pub const A6XX_SP_STATE_DATA: u32 = 55 as u32;
pub const A6XX_HLSQ_CHUNK_CVS_RAM: u32 = 73 as u32;
pub const A6XX_HLSQ_CHUNK_CPS_RAM: u32 = 74 as u32;
pub const A6XX_HLSQ_CHUNK_CVS_RAM_TAG: u32 = 75 as u32;
pub const A6XX_HLSQ_CHUNK_CPS_RAM_TAG: u32 = 76 as u32;
pub const A6XX_HLSQ_ICB_CVS_CB_BASE_TAG: u32 = 77 as u32;
pub const A6XX_HLSQ_ICB_CPS_CB_BASE_TAG: u32 = 78 as u32;
pub const A6XX_HLSQ_CVS_MISC_RAM: u32 = 80 as u32;
pub const A6XX_HLSQ_CPS_MISC_RAM: u32 = 81 as u32;
pub const A6XX_HLSQ_INST_RAM: u32 = 82 as u32;
pub const A6XX_HLSQ_GFX_CVS_CONST_RAM: u32 = 83 as u32;
pub const A6XX_HLSQ_GFX_CPS_CONST_RAM: u32 = 84 as u32;
pub const A6XX_HLSQ_CVS_MISC_RAM_TAG: u32 = 85 as u32;
pub const A6XX_HLSQ_CPS_MISC_RAM_TAG: u32 = 86 as u32;
pub const A6XX_HLSQ_INST_RAM_TAG: u32 = 87 as u32;
pub const A6XX_HLSQ_GFX_CVS_CONST_RAM_TAG: u32 = 88 as u32;
pub const A6XX_HLSQ_GFX_CPS_CONST_RAM_TAG: u32 = 89 as u32;
pub const A6XX_HLSQ_PWR_REST_RAM: u32 = 90 as u32;
pub const A6XX_HLSQ_PWR_REST_TAG: u32 = 91 as u32;
pub const A6XX_HLSQ_DATAPATH_META: u32 = 96 as u32;
pub const A6XX_HLSQ_FRONTEND_META: u32 = 97 as u32;
pub const A6XX_HLSQ_INDIRECT_META: u32 = 98 as u32;
pub const A6XX_HLSQ_BACKEND_META: u32 = 99 as u32;
pub const A6XX_SP_LB_6_DATA: u32 = 112 as u32;
pub const A6XX_SP_LB_7_DATA: u32 = 113 as u32;
pub const A6XX_HLSQ_INST_RAM_1: u32 = 115 as u32;

// enum adreno_gpurev
pub const ADRENO_REV_UNKNOWN: u32 = 0 as u32;
pub const ADRENO_REV_A304: u32 = 304 as u32;
pub const ADRENO_REV_A305: u32 = 305 as u32;
pub const ADRENO_REV_A305C: u32 = 306 as u32;
pub const ADRENO_REV_A306: u32 = 307 as u32;
pub const ADRENO_REV_A306A: u32 = 308 as u32;
pub const ADRENO_REV_A310: u32 = 310 as u32;
pub const ADRENO_REV_A320: u32 = 320 as u32;
pub const ADRENO_REV_A330: u32 = 330 as u32;
pub const ADRENO_REV_A305B: u32 = 335 as u32;
pub const ADRENO_REV_A405: u32 = 405 as u32;
pub const ADRENO_REV_A418: u32 = 418 as u32;
pub const ADRENO_REV_A420: u32 = 420 as u32;
pub const ADRENO_REV_A430: u32 = 430 as u32;
pub const ADRENO_REV_A505: u32 = 505 as u32;
pub const ADRENO_REV_A506: u32 = 506 as u32;
pub const ADRENO_REV_A508: u32 = 508 as u32;
pub const ADRENO_REV_A510: u32 = 510 as u32;
pub const ADRENO_REV_A512: u32 = 512 as u32;
pub const ADRENO_REV_A530: u32 = 530 as u32;
pub const ADRENO_REV_A540: u32 = 540 as u32;
pub const ADRENO_REV_A610: u32 = 610 as u32;
pub const ADRENO_REV_A611: u32 = 611 as u32;
pub const ADRENO_REV_A612: u32 = 612 as u32;
pub const ADRENO_REV_A615: u32 = 615 as u32;
pub const ADRENO_REV_A616: u32 = 616 as u32;
pub const ADRENO_REV_A618: u32 = 618 as u32;
pub const ADRENO_REV_A619: u32 = 619 as u32;
pub const ADRENO_REV_A620: u32 = 620 as u32;
pub const ADRENO_REV_A621: u32 = 621 as u32;
pub const ADRENO_REV_A630: u32 = 630 as u32;
pub const ADRENO_REV_A635: u32 = 635 as u32;
pub const ADRENO_REV_A640: u32 = 640 as u32;
pub const ADRENO_REV_A650: u32 = 650 as u32;
pub const ADRENO_REV_A660: u32 = 660 as u32;
pub const ADRENO_REV_A662: u32 = 662 as u32;
pub const ADRENO_REV_A663: u32 = 663 as u32;
pub const ADRENO_REV_A680: u32 = 680 as u32;
pub const ADRENO_REV_A702: u32 = 702 as u32;
pub const ADRENO_REV_GEN6_3_26_0: u32 = 203264 as u32;
pub const ADRENO_REV_GEN7_0_0: u32 = 458752 as u32;
pub const ADRENO_REV_GEN7_0_1: u32 = 458753 as u32;
pub const ADRENO_REV_GEN7_2_0: u32 = 459264 as u32;
pub const ADRENO_REV_GEN7_2_1: u32 = 459265 as u32;
pub const ADRENO_REV_GEN7_3_0: u32 = 459520 as u32;
pub const ADRENO_REV_GEN7_4_0: u32 = 459776 as u32;
pub const ADRENO_REV_GEN7_6_0: u32 = 460288 as u32;
pub const ADRENO_REV_GEN7_9_0: u32 = 461056 as u32;
pub const ADRENO_REV_GEN7_9_1: u32 = 461057 as u32;
pub const ADRENO_REV_GEN7_14_0: u32 = 462336 as u32;
pub const ADRENO_REV_GEN7_11_0: u32 = 461568 as u32;
pub const ADRENO_REV_GEN7_17_0: u32 = 463104 as u32;
pub const ADRENO_REV_GEN8_0_0: u32 = 524288 as u32;
pub const ADRENO_REV_GEN8_0_1: u32 = 524289 as u32;
pub const ADRENO_REV_GEN8_3_0: u32 = 525056 as u32;
pub const ADRENO_REV_GEN8_4_0: u32 = 525312 as u32;
pub const ADRENO_REV_GEN8_6_0: u32 = 525824 as u32;

// enum adreno_preempt_states
pub const ADRENO_PREEMPT_NONE: u32 = 0 as u32;
pub const ADRENO_PREEMPT_START: u32 = 1 as u32;
pub const ADRENO_PREEMPT_TRIGGERED: u32 = 2 as u32;
pub const ADRENO_PREEMPT_FAULTED: u32 = 3 as u32;
pub const ADRENO_PREEMPT_PENDING: u32 = 4 as u32;
pub const ADRENO_PREEMPT_COMPLETE: u32 = 5 as u32;

// enum adreno_regs
pub const ADRENO_REG_CP_RB_BASE: u32 = 0 as u32;
pub const ADRENO_REG_CP_RB_BASE_HI: u32 = 1 as u32;
pub const ADRENO_REG_CP_LPAC_RB_BASE: u32 = 2 as u32;
pub const ADRENO_REG_CP_LPAC_RB_BASE_HI: u32 = 3 as u32;
pub const ADRENO_REG_CP_RB_RPTR: u32 = 4 as u32;
pub const ADRENO_REG_CP_RB_WPTR: u32 = 5 as u32;
pub const ADRENO_REG_CP_ME_CNTL: u32 = 6 as u32;
pub const ADRENO_REG_CP_RB_CNTL: u32 = 7 as u32;
pub const ADRENO_REG_CP_IB1_BASE: u32 = 8 as u32;
pub const ADRENO_REG_CP_IB1_BASE_HI: u32 = 9 as u32;
pub const ADRENO_REG_CP_IB1_BUFSZ: u32 = 10 as u32;
pub const ADRENO_REG_CP_IB2_BASE: u32 = 11 as u32;
pub const ADRENO_REG_CP_IB2_BASE_HI: u32 = 12 as u32;
pub const ADRENO_REG_CP_IB2_BUFSZ: u32 = 13 as u32;
pub const ADRENO_REG_RBBM_STATUS: u32 = 14 as u32;
pub const ADRENO_REG_RBBM_STATUS3: u32 = 15 as u32;
pub const ADRENO_REG_RBBM_INT_0_MASK: u32 = 16 as u32;
pub const ADRENO_REG_RBBM_SW_RESET_CMD: u32 = 17 as u32;
pub const ADRENO_REG_GMU_AO_HOST_INTERRUPT_MASK: u32 = 18 as u32;
pub const ADRENO_REG_GMU_GMU2HOST_INTR_MASK: u32 = 19 as u32;
pub const ADRENO_REG_REGISTER_MAX: u32 = 20 as u32;

// enum dcvs_hw_type
pub const DCVS_DDR: u32 = 0 as u32;
pub const DCVS_LLCC: u32 = 1 as u32;
pub const DCVS_L3: u32 = 2 as u32;
pub const DCVS_DDRQOS: u32 = 3 as u32;
pub const DCVS_UBWCP: u32 = 4 as u32;
pub const NUM_DCVS_HW_TYPES: u32 = 5 as u32;

// enum dcvs_path_type
pub const DCVS_SLOW_PATH: u32 = 0 as u32;
pub const DCVS_FAST_PATH: u32 = 1 as u32;
pub const DCVS_PERCPU_PATH: u32 = 2 as u32;
pub const NUM_DCVS_PATHS: u32 = 3 as u32;

// enum dev_pm_qos_req_type
pub const DEV_PM_QOS_RESUME_LATENCY: u32 = 1 as u32;
pub const DEV_PM_QOS_LATENCY_TOLERANCE: u32 = 2 as u32;
pub const DEV_PM_QOS_MIN_FREQUENCY: u32 = 3 as u32;
pub const DEV_PM_QOS_MAX_FREQUENCY: u32 = 4 as u32;
pub const DEV_PM_QOS_FLAGS: u32 = 5 as u32;

// enum dma_data_direction
pub const DMA_BIDIRECTIONAL: u32 = 0 as u32;
pub const DMA_TO_DEVICE: u32 = 1 as u32;
pub const DMA_FROM_DEVICE: u32 = 2 as u32;
pub const DMA_NONE: u32 = 3 as u32;

// enum evt_update_t
pub const MSM_PERF_GFX: u32 = 0 as u32;

// enum gfx_evt_t
pub const MSM_PERF_INVAL: u32 = 0 as u32;
pub const MSM_PERF_QUEUE: u32 = 1 as u32;
pub const MSM_PERF_SUBMIT: u32 = 2 as u32;
pub const MSM_PERF_RETIRED: u32 = 3 as u32;

// enum gmu_fault_panic_policy
pub const GMU_FAULT_DEVICE_START: u32 = 1 as u32;
pub const GMU_FAULT_HFI_INIT: u32 = 2 as u32;
pub const GMU_FAULT_OOB_SET: u32 = 3 as u32;
pub const GMU_FAULT_HFI_RECIVE_ACK: u32 = 4 as u32;
pub const GMU_FAULT_SEND_CMD_WAIT_INLINE: u32 = 5 as u32;
pub const GMU_FAULT_HFI_SEND_GENERIC_REQ: u32 = 6 as u32;
pub const GMU_FAULT_F2H_MSG_ERR: u32 = 7 as u32;
pub const GMU_FAULT_H2F_MSG_START: u32 = 8 as u32;
pub const GMU_FAULT_WAIT_ACK_COMPLETION: u32 = 9 as u32;
pub const GMU_FAULT_HFI_ACK: u32 = 10 as u32;
pub const GMU_FAULT_CTX_UNREGISTER: u32 = 11 as u32;
pub const GMU_FAULT_WAIT_FOR_LOWEST_IDLE: u32 = 12 as u32;
pub const GMU_FAULT_WAIT_FOR_IDLE: u32 = 13 as u32;
pub const GMU_FAULT_HW_FENCE: u32 = 14 as u32;
pub const GMU_FAULT_MAX: u32 = 15 as u32;

// enum gpd_status
pub const GENPD_STATE_ON: u32 = 0 as u32;
pub const GENPD_STATE_OFF: u32 = 1 as u32;

// enum io_pgtable_fmt
pub const ARM_32_LPAE_S1: u32 = 0 as u32;
pub const ARM_32_LPAE_S2: u32 = 1 as u32;
pub const ARM_64_LPAE_S1: u32 = 2 as u32;
pub const ARM_64_LPAE_S2: u32 = 3 as u32;
pub const ARM_V7S: u32 = 4 as u32;
pub const ARM_MALI_LPAE: u32 = 5 as u32;
pub const APPLE_DART: u32 = 6 as u32;
pub const APPLE_DART2: u32 = 7 as u32;
pub const IO_PGTABLE_NUM_FMTS: u32 = 8 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// enum kgsl_bus_vote
pub const KGSL_BUS_VOTE_OFF: u32 = 0 as u32;
pub const KGSL_BUS_VOTE_ON: u32 = 1 as u32;
pub const KGSL_BUS_VOTE_MINIMUM: u32 = 2 as u32;
pub const KGSL_BUS_VOTE_RT_HINT_OFF: u32 = 3 as u32;
pub const KGSL_BUS_VOTE_RT_HINT_ON: u32 = 4 as u32;

// enum kgsl_ft_policy_bits
pub const KGSL_FT_OFF: u32 = 0 as u32;
pub const KGSL_FT_REPLAY: u32 = 1 as u32;
pub const KGSL_FT_SKIPIB: u32 = 2 as u32;
pub const KGSL_FT_SKIPFRAME: u32 = 3 as u32;
pub const KGSL_FT_DISABLE: u32 = 4 as u32;
pub const KGSL_FT_TEMP_DISABLE: u32 = 5 as u32;
pub const KGSL_FT_THROTTLE: u32 = 6 as u32;
pub const KGSL_FT_SKIPCMD: u32 = 7 as u32;
pub const KGSL_FT_MAX_BITS: u32 = 8 as u32;
pub const KGSL_FT_SKIP_PMDUMP: u32 = 31 as u32;

// enum kgsl_mmu_feature
pub const KGSL_MMU_64BIT: u32 = 0 as u32;
pub const KGSL_MMU_PAGED: u32 = 1 as u32;
pub const KGSL_MMU_NEED_GUARD_PAGE: u32 = 2 as u32;
pub const KGSL_MMU_IO_COHERENT: u32 = 3 as u32;
pub const KGSL_MMU_LLCC_ENABLE: u32 = 4 as u32;
pub const KGSL_MMU_SMMU_APERTURE: u32 = 5 as u32;
pub const KGSL_MMU_IOPGTABLE: u32 = 6 as u32;
pub const KGSL_MMU_SUPPORT_VBO: u32 = 7 as u32;
pub const KGSL_MMU_PAGEFAULT_TERMINATE: u32 = 8 as u32;
pub const KGSL_MMU_FORCE_LLCC_NWA: u32 = 9 as u32;

// enum kgsl_mmutype
pub const KGSL_MMU_TYPE_IOMMU: u32 = 0 as u32;
pub const KGSL_MMU_TYPE_NONE: u32 = 1 as u32;

// enum kgsl_timestamp_type
pub const KGSL_TIMESTAMP_CONSUMED: u32 = 1 as u32;
pub const KGSL_TIMESTAMP_RETIRED: u32 = 2 as u32;
pub const KGSL_TIMESTAMP_QUEUED: u32 = 3 as u32;

// enum kgsl_user_mem_type
pub const KGSL_USER_MEM_TYPE_PMEM: u32 = 0 as u32;
pub const KGSL_USER_MEM_TYPE_ASHMEM: u32 = 1 as u32;
pub const KGSL_USER_MEM_TYPE_ADDR: u32 = 2 as u32;
pub const KGSL_USER_MEM_TYPE_ION: u32 = 3 as u32;
pub const KGSL_USER_MEM_TYPE_DMABUF: u32 = 3 as u32;
pub const KGSL_USER_MEM_TYPE_MAX: u32 = 7 as u32;

// enum kobject_action
pub const KOBJ_ADD: u32 = 0 as u32;
pub const KOBJ_REMOVE: u32 = 1 as u32;
pub const KOBJ_CHANGE: u32 = 2 as u32;
pub const KOBJ_MOVE: u32 = 3 as u32;
pub const KOBJ_ONLINE: u32 = 4 as u32;
pub const KOBJ_OFFLINE: u32 = 5 as u32;
pub const KOBJ_BIND: u32 = 6 as u32;
pub const KOBJ_UNBIND: u32 = 7 as u32;

// enum oob_request
pub const oob_gpu: u32 = 0 as u32;
pub const oob_perfcntr: u32 = 1 as u32;
pub const oob_boot_slumber: u32 = 6 as u32;
pub const oob_dcvs: u32 = 7 as u32;
pub const oob_max: u32 = 8 as u32;

// enum pid_type
pub const PIDTYPE_PID: u32 = 0 as u32;
pub const PIDTYPE_TGID: u32 = 1 as u32;
pub const PIDTYPE_PGID: u32 = 2 as u32;
pub const PIDTYPE_SID: u32 = 3 as u32;
pub const PIDTYPE_MAX: u32 = 4 as u32;

// enum synx_client_id
pub const SYNX_CLIENT_NATIVE: u32 = 0 as u32;
pub const SYNX_CLIENT_GFX_CTX0: u32 = 1 as u32;
pub const SYNX_CLIENT_DPU_CTL0: u32 = 2 as u32;
pub const SYNX_CLIENT_DPU_CTL1: u32 = 3 as u32;
pub const SYNX_CLIENT_DPU_CTL2: u32 = 4 as u32;
pub const SYNX_CLIENT_DPU_CTL3: u32 = 5 as u32;
pub const SYNX_CLIENT_DPU_CTL4: u32 = 6 as u32;
pub const SYNX_CLIENT_DPU_CTL5: u32 = 7 as u32;
pub const SYNX_CLIENT_EVA_CTX0: u32 = 8 as u32;
pub const SYNX_CLIENT_VID_CTX0: u32 = 9 as u32;
pub const SYNX_CLIENT_NSP_CTX0: u32 = 10 as u32;
pub const SYNX_CLIENT_IFE_CTX0: u32 = 11 as u32;
pub const SYNX_CLIENT_ICP_CTX0: u32 = 12 as u32;
pub const SYNX_CLIENT_END: u32 = 13 as u32;
pub const SYNX_CLIENT_HW_FENCE_GFX_CTX0: u32 = 1024 as u32;
pub const SYNX_CLIENT_HW_FENCE_IPE_CTX0: u32 = 1088 as u32;
pub const SYNX_CLIENT_HW_FENCE_VID_CTX0: u32 = 1152 as u32;
pub const SYNX_CLIENT_HW_FENCE_DPU0_CTL0: u32 = 1216 as u32;
pub const SYNX_CLIENT_HW_FENCE_DPU1_CTL0: u32 = 1280 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE0_CTX0: u32 = 1344 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE1_CTX0: u32 = 1408 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE2_CTX0: u32 = 1472 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE3_CTX0: u32 = 1536 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE4_CTX0: u32 = 1600 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE5_CTX0: u32 = 1664 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE6_CTX0: u32 = 1728 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE7_CTX0: u32 = 1792 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE8_CTX0: u32 = 1856 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE9_CTX0: u32 = 1920 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE10_CTX0: u32 = 1984 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE11_CTX0: u32 = 2048 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE12_CTX0: u32 = 2112 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE13_CTX0: u32 = 2176 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE14_CTX0: u32 = 2240 as u32;
pub const SYNX_CLIENT_HW_FENCE_IFE15_CTX0: u32 = 2304 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST_CTX0: u32 = 2368 as u32;
pub const SYNX_CLIENT_HW_FENCE_IPA_CTX0: u32 = 2432 as u32;
pub const SYNX_CLIENT_HW_FENCE_LSR0_CTX0: u32 = 2496 as u32;
pub const SYNX_CLIENT_HW_FENCE_LSR1_CTX0: u32 = 2560 as u32;
pub const SYNX_CLIENT_HW_FENCE_DCP0_CTX0: u32 = 2624 as u32;
pub const SYNX_CLIENT_HW_FENCE_DCP1_CTX0: u32 = 2688 as u32;
pub const SYNX_CLIENT_HW_FENCE_GFX1_CTX0: u32 = 2752 as u32;
pub const SYNX_CLIENT_HW_FENCE_VID1_CTX0: u32 = 2816 as u32;
pub const SYNX_CLIENT_HW_FENCE_IPA1_CTX0: u32 = 2880 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST1_CTX0: u32 = 2944 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST2_CTX0: u32 = 3008 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST3_CTX0: u32 = 3072 as u32;
pub const SYNX_CLIENT_HW_FENCE_TEST4_CTX0: u32 = 3136 as u32;
pub const SYNX_CLIENT_MAX: u32 = 4096 as u32;

// enum synx_create_flags
pub const SYNX_CREATE_LOCAL_FENCE: u32 = 1 as u32;
pub const SYNX_CREATE_GLOBAL_FENCE: u32 = 2 as u32;
pub const SYNX_CREATE_DMA_FENCE: u32 = 4 as u32;
pub const SYNX_CREATE_CSL_FENCE: u32 = 8 as u32;
pub const SYNX_CREATE_MAX_FLAGS: u32 = 16 as u32;

// enum synx_import_flags
pub const SYNX_IMPORT_LOCAL_FENCE: u32 = 1 as u32;
pub const SYNX_IMPORT_GLOBAL_FENCE: u32 = 2 as u32;
pub const SYNX_IMPORT_SYNX_FENCE: u32 = 4 as u32;
pub const SYNX_IMPORT_DMA_FENCE: u32 = 8 as u32;
pub const SYNX_IMPORT_EX_RELEASE: u32 = 16 as u32;
pub const SYNX_IMPORT_REUSABLE: u32 = 32 as u32;

// enum synx_import_type
pub const SYNX_IMPORT_INDV_PARAMS: u32 = 1 as u32;
pub const SYNX_IMPORT_ARR_PARAMS: u32 = 2 as u32;
pub const SYNX_IMPORT_INDV_PARAMS_V2: u32 = 3 as u32;
pub const SYNX_IMPORT_ARR_PARAMS_V2: u32 = 4 as u32;

// enum synx_signal_status
pub const SYNX_STATE_SIGNALED_SUCCESS: u32 = 2 as u32;
pub const SYNX_STATE_SIGNALED_CANCEL: u32 = 4 as u32;
pub const SYNX_STATE_SIGNALED_MAX: u32 = 64 as u32;

// enum vmid
pub const VMID_TZ: i32 = 1 as i32;
pub const VMID_HLOS: i32 = 3 as i32;
pub const VMID_CP_TOUCH: i32 = 8 as i32;
pub const VMID_CP_BITSTREAM: i32 = 9 as i32;
pub const VMID_CP_PIXEL: i32 = 10 as i32;
pub const VMID_CP_NON_PIXEL: i32 = 11 as i32;
pub const VMID_CP_CAMERA: i32 = 13 as i32;
pub const VMID_HLOS_FREE: i32 = 14 as i32;
pub const VMID_MSS_MSA: i32 = 15 as i32;
pub const VMID_MSS_NONMSA: i32 = 16 as i32;
pub const VMID_CP_SEC_DISPLAY: i32 = 17 as i32;
pub const VMID_CP_APP: i32 = 18 as i32;
pub const VMID_LPASS: i32 = 22 as i32;
pub const VMID_WLAN: i32 = 24 as i32;
pub const VMID_WLAN_CE: i32 = 25 as i32;
pub const VMID_CP_SPSS_SP: i32 = 26 as i32;
pub const VMID_CP_CAMERA_PREVIEW: i32 = 29 as i32;
pub const VMID_CP_SPSS_SP_SHARED: i32 = 34 as i32;
pub const VMID_CP_SPSS_HLOS_SHARED: i32 = 36 as i32;
pub const VMID_ADSP_HEAP: i32 = 37 as i32;
pub const VMID_CP_CDSP: i32 = 42 as i32;
pub const VMID_NAV: i32 = 43 as i32;
pub const VMID_TVM: i32 = 45 as i32;
pub const VMID_OEMVM: i32 = 49 as i32;
pub const VMID_GVM1: i32 = 52 as i32;
pub const VMID_LAST: i32 = 53 as i32;
pub const VMID_INVAL: i32 = -1 as i32;

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_00ac74eef622 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_00ac74eef622 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_00ac74eef622>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_00ac74eef622>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_00ac74f2def9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_00ac74f2def9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_00ac74f2def9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_00ac74f2def9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_00ac74f74aa7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_00ac74f74aa7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_00ac74f74aa7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_00ac74f74aa7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0280a9d3ad95 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0280a9d3ad95 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0280a9d3ad95>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0280a9d3ad95>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_02dd85ce538d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_02dd85ce538d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_02dd85ce538d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_02dd85ce538d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_02dd85d2bf3b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_02dd85d2bf3b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_02dd85d2bf3b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_02dd85d2bf3b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_02dd85d6a812 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_02dd85d6a812 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_02dd85d6a812>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_02dd85d6a812>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_02dd85da90e9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_02dd85da90e9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_02dd85da90e9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_02dd85da90e9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_02dd85db13c0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_02dd85db13c0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_02dd85db13c0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_02dd85db13c0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_02dd85defc97 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_02dd85defc97 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_02dd85defc97>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_02dd85defc97>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_02dd85eb39f3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_02dd85eb39f3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_02dd85eb39f3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_02dd85eb39f3>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_039215458037 {
    pub ttbr: u64, // offset=0
    _pad_0: [u8; 16],
}
unsafe impl Sync for __anon_rec_039215458037 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_039215458037>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_039215458037>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_039215458037, ttbr)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_07e64cf33a57 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_07e64cf33a57 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_07e64cf33a57>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_07e64cf33a57>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_07e64cf3bd2e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_07e64cf3bd2e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_07e64cf3bd2e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_07e64cf3bd2e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_07e64cfb8edc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_07e64cfb8edc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_07e64cfb8edc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_07e64cfb8edc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_09ec38b043f4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_09ec38b043f4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_09ec38b043f4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_09ec38b043f4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_09ec38b815a2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_09ec38b815a2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_09ec38b815a2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_09ec38b815a2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_09ec38bc8150 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_09ec38bc8150 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_09ec38bc8150>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_09ec38bc8150>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_09ec38c0ecfe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_09ec38c0ecfe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_09ec38c0ecfe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_09ec38c0ecfe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_09ec38d4fc08 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_09ec38d4fc08 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_09ec38d4fc08>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_09ec38d4fc08>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0cd6d942d084 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0cd6d942d084 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0cd6d942d084>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0cd6d942d084>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0cd6d94b2509 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0cd6d94b2509 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0cd6d94b2509>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0cd6d94b2509>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0cd6d952f6b7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0cd6d952f6b7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0cd6d952f6b7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0cd6d952f6b7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0cd6d953798e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0cd6d953798e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0cd6d953798e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0cd6d953798e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0cd6d9680b6f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0cd6d9680b6f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0cd6d9680b6f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0cd6d9680b6f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0cdd697f398b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0cdd697f398b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0cdd697f398b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0cdd697f398b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0cdd6993cb6c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0cdd6993cb6c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0cdd6993cb6c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0cdd6993cb6c>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_0d538a804098 {
    pub arg: *mut core::ffi::c_void,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_0d538a804098 {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_0d538a804098>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_0d538a804098>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0e45579fbd6c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0e45579fbd6c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0e45579fbd6c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0e45579fbd6c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0e4557a4291a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0e4557a4291a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0e4557a4291a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0e4557a4291a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0e4557a811f1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0e4557a811f1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0e4557a811f1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0e4557a811f1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0fd20c0a7403 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0fd20c0a7403 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0fd20c0a7403>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0fd20c0a7403>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0fd20c0e5cda {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_0fd20c0e5cda {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_0fd20c0e5cda>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0fd20c0e5cda>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11cdf46742bd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11cdf46742bd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11cdf46742bd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11cdf46742bd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11cdf467c594 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11cdf467c594 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11cdf467c594>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11cdf467c594>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11cdf46bae6b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11cdf46bae6b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11cdf46bae6b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11cdf46bae6b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11cdf47402f0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11cdf47402f0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11cdf47402f0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11cdf47402f0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11cdf48d007f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11cdf48d007f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11cdf48d007f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11cdf48d007f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_11cdf490e956 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_11cdf490e956 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_11cdf490e956>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_11cdf490e956>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_133ec5c52fdd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_133ec5c52fdd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_133ec5c52fdd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_133ec5c52fdd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_133ec5cd018b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_133ec5cd018b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_133ec5cd018b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_133ec5cd018b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_133ec5d16d39 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_133ec5d16d39 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_133ec5d16d39>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_133ec5d16d39>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_133ec5d55610 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_133ec5d55610 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_133ec5d55610>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_133ec5d55610>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1505591a85f7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1505591a85f7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1505591a85f7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1505591a85f7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1505591e6ece {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1505591e6ece {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1505591e6ece>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1505591e6ece>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_15055922da7c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_15055922da7c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_15055922da7c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_15055922da7c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_15055926c353 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_15055926c353 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_15055926c353>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_15055926c353>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1505592b2f01 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1505592b2f01 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1505592b2f01>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1505592b2f01>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1505592f17d8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1505592f17d8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1505592f17d8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1505592f17d8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1505592f9aaf {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1505592f9aaf {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1505592f9aaf>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1505592f9aaf>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_150559338386 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_150559338386 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_150559338386>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_150559338386>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_17adaa05c4fc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_17adaa05c4fc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_17adaa05c4fc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_17adaa05c4fc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_17adaa09add3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_17adaa09add3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_17adaa09add3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_17adaa09add3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1815e234ee80 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1815e234ee80 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1815e234ee80>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1815e234ee80>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1815e238d757 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1815e238d757 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1815e238d757>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1815e238d757>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1815e2395a2e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1815e2395a2e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1815e2395a2e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1815e2395a2e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_183ed86f6e62 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_183ed86f6e62 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_183ed86f6e62>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_183ed86f6e62>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_183ed8837d6c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_183ed8837d6c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_183ed8837d6c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_183ed8837d6c>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_18bc5087d746 {
    pub begin: u64, // offset=0
    pub end: u64, // offset=8
}
unsafe impl Sync for __anon_rec_18bc5087d746 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_18bc5087d746>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_18bc5087d746>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_18bc5087d746, begin)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_18bc5087d746, end)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1cdffd92b86a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1cdffd92b86a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1cdffd92b86a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1cdffd92b86a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_1cdffd933b41 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_1cdffd933b41 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_1cdffd933b41>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_1cdffd933b41>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2180cb504514 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2180cb504514 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2180cb504514>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2180cb504514>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2180cb589999 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2180cb589999 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2180cb589999>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2180cb589999>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_21d718a31b99 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_21d718a31b99 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_21d718a31b99>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_21d718a31b99>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_21d718a70470 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_21d718a70470 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_21d718a70470>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_21d718a70470>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_21d718afdbcc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_21d718afdbcc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_21d718afdbcc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_21d718afdbcc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_21d718b7ad7a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_21d718b7ad7a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_21d718b7ad7a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_21d718b7ad7a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_21d718c3ead6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_21d718c3ead6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_21d718c3ead6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_21d718c3ead6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_21dda8d7b2f2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_21dda8d7b2f2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_21dda8d7b2f2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_21dda8d7b2f2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_21dda8f8822f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_21dda8f8822f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_21dda8f8822f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_21dda8f8822f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2201f1ae0464 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2201f1ae0464 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2201f1ae0464>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2201f1ae0464>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2201f1b5d612 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2201f1b5d612 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2201f1b5d612>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2201f1b5d612>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2201f1ba41c0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2201f1ba41c0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2201f1ba41c0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2201f1ba41c0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2201f1c2136e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2201f1c2136e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2201f1c2136e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2201f1c2136e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26dfdfc4198c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26dfdfc4198c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26dfdfc4198c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26dfdfc4198c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26dfdfcbeb3a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26dfdfcbeb3a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26dfdfcbeb3a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26dfdfcbeb3a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26dfdfd056e8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26dfdfd056e8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26dfdfd056e8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26dfdfd056e8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26dfdfd4c296 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26dfdfd4c296 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26dfdfd4c296>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26dfdfd4c296>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26e45ded6387 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26e45ded6387 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26e45ded6387>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26e45ded6387>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26e45dede65e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26e45dede65e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26e45dede65e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26e45dede65e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26e45df1cf35 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26e45df1cf35 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26e45df1cf35>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26e45df1cf35>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26e45df5b80c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26e45df5b80c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26e45df5b80c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26e45df5b80c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26e45df63ae3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26e45df63ae3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26e45df63ae3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26e45df63ae3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26e45dfa23ba {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26e45dfa23ba {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26e45dfa23ba>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26e45dfa23ba>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26e45dfe0c91 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26e45dfe0c91 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26e45dfe0c91>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26e45dfe0c91>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26e45e01f568 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26e45e01f568 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26e45e01f568>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26e45e01f568>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_26e45e066116 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_26e45e066116 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_26e45e066116>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_26e45e066116>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_270ce0f637ad {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_270ce0f637ad {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_270ce0f637ad>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_270ce0f637ad>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_270ce0fa2084 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_270ce0fa2084 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_270ce0fa2084>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_270ce0fa2084>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_270ce10a46b7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_270ce10a46b7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_270ce10a46b7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_270ce10a46b7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_29ac78c97885 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_29ac78c97885 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_29ac78c97885>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_29ac78c97885>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_29ac78cde433 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_29ac78cde433 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_29ac78cde433>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_29ac78cde433>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_29ac78d24fe1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_29ac78d24fe1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_29ac78d24fe1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_29ac78d24fe1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_29ac78daa466 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_29ac78daa466 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_29ac78daa466>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_29ac78daa466>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2bdd8b10e5c2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2bdd8b10e5c2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2bdd8b10e5c2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2bdd8b10e5c2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2bdd8b18b770 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2bdd8b18b770 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2bdd8b18b770>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2bdd8b18b770>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2bdd8b193a47 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2bdd8b193a47 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2bdd8b193a47>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2bdd8b193a47>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2bdd8b2d4951 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_2bdd8b2d4951 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_2bdd8b2d4951>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2bdd8b2d4951>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_2c174160e6f2 {
    pub cnts: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_2c174160e6f2 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_2c174160e6f2>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_2c174160e6f2>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2ea7bfa1e2f8 {
    pub list: *mut memfree_entry, // offset=0
    pub head: i32, // offset=8
    pub tail: i32, // offset=12
}
unsafe impl Sync for __anon_rec_2ea7bfa1e2f8 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_2ea7bfa1e2f8>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_2ea7bfa1e2f8>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_2ea7bfa1e2f8, list)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_2ea7bfa1e2f8, head)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_2ea7bfa1e2f8, tail)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30e6521ccefd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30e6521ccefd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30e6521ccefd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30e6521ccefd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30e65220b7d4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30e65220b7d4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30e65220b7d4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30e65220b7d4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30e652252382 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30e652252382 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30e652252382>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30e652252382>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30e652298f30 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30e652298f30 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30e652298f30>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30e652298f30>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30e6523160de {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30e6523160de {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30e6523160de>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30e6523160de>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_30e65239b563 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_30e65239b563 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_30e65239b563>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_30e65239b563>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_32ec3c7a1d4d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_32ec3c7a1d4d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_32ec3c7a1d4d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_32ec3c7a1d4d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_32ec3c7e88fb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_32ec3c7e88fb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_32ec3c7e88fb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_32ec3c7e88fb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_32ec3c82f4a9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_32ec3c82f4a9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_32ec3c82f4a9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_32ec3c82f4a9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_32ec3c8ac657 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_32ec3c8ac657 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_32ec3c8ac657>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_32ec3c8ac657>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_32ec3c9fdb0f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_32ec3c9fdb0f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_32ec3c9fdb0f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_32ec3c9fdb0f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_33ac5c65cca2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_33ac5c65cca2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_33ac5c65cca2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_33ac5c65cca2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_33ac5c664f79 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_33ac5c664f79 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_33ac5c664f79>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_33ac5c664f79>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_33ac5c6e2127 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_33ac5c6e2127 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_33ac5c6e2127>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_33ac5c6e2127>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35d6de7c8b5d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35d6de7c8b5d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35d6de7c8b5d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35d6de7c8b5d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35d6de807434 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35d6de807434 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35d6de807434>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35d6de807434>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35d6de91a015 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35d6de91a015 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35d6de91a015>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35d6de91a015>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35d6de9971c3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35d6de9971c3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35d6de9971c3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35d6de9971c3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35d6de9d5a9a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35d6de9d5a9a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35d6de9d5a9a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35d6de9d5a9a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35d6de9ddd71 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35d6de9ddd71 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35d6de9ddd71>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35d6de9ddd71>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35d6dea1c648 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35d6dea1c648 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35d6dea1c648>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35d6dea1c648>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35d6dea5af1f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35d6dea5af1f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35d6dea5af1f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35d6dea5af1f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35d6dea631f6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35d6dea631f6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35d6dea631f6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35d6dea631f6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35dd6d41c40d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35dd6d41c40d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35dd6d41c40d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35dd6d41c40d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35dd6d45ace4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35dd6d45ace4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35dd6d45ace4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35dd6d45ace4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35dd6d4a1892 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35dd6d4a1892 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35dd6d4a1892>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35dd6d4a1892>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35dd6d4e0169 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35dd6d4e0169 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35dd6d4e0169>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35dd6d4e0169>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35dd6d51ea40 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35dd6d51ea40 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35dd6d51ea40>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35dd6d51ea40>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35dd6d5655ee {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35dd6d5655ee {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35dd6d5655ee>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35dd6d5655ee>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35dd6d5eaa73 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35dd6d5eaa73 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35dd6d5eaa73>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35dd6d5eaa73>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_35dd6d62934a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_35dd6d62934a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_35dd6d62934a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_35dd6d62934a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_37455b5ddc40 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_37455b5ddc40 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_37455b5ddc40>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_37455b5ddc40>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_37455b6a199c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_37455b6a199c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_37455b6a199c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_37455b6a199c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_37455b6e854a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_37455b6e854a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_37455b6e854a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_37455b6e854a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_37455b7ac2a6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_37455b7ac2a6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_37455b7ac2a6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_37455b7ac2a6>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __anon_rec_387ed8600246 {
    _pad_0: [u8; 16],
    pub ctxt_aware_target_pwrlevel: u32, // offset=16
    pub ctxt_aware_busy_penalty: u32, // offset=20
}
unsafe impl Sync for __anon_rec_387ed8600246 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_387ed8600246>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_387ed8600246>()];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_387ed8600246, ctxt_aware_target_pwrlevel)];
const _: [(); 20] = [(); core::mem::offset_of!(__anon_rec_387ed8600246, ctxt_aware_busy_penalty)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38e811f6c687 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38e811f6c687 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38e811f6c687>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38e811f6c687>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38e811fb3235 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38e811fb3235 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38e811fb3235>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38e811fb3235>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38e811ff1b0c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38e811ff1b0c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38e811ff1b0c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38e811ff1b0c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38e811ff9de3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38e811ff9de3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38e811ff9de3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38e811ff9de3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38e8120386ba {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38e8120386ba {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38e8120386ba>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38e8120386ba>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38e812076f91 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38e812076f91 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38e812076f91>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38e812076f91>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38e8120b5868 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38e8120b5868 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38e8120b5868>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38e8120b5868>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38e8120bdb3f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38e8120bdb3f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38e8120bdb3f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38e8120bdb3f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_38e8120fc416 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_38e8120fc416 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_38e8120fc416>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_38e8120fc416>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9a1806d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9a1806d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9a1806d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9a1806d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9a56944 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9a56944 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9a56944>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9a56944>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9b9fb25 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9b9fb25 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9b9fb25>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9b9fb25>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9ba7dfc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9ba7dfc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9ba7dfc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9ba7dfc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9be66d3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9be66d3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9be66d3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9be66d3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9c24faa {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9c24faa {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9c24faa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9c24faa>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9c63881 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9c63881 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9c63881>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9c63881>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9c6bb58 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9c6bb58 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9c6bb58>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9c6bb58>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9caa42f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9caa42f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9caa42f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9caa42f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3acdf9ce8d06 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3acdf9ce8d06 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3acdf9ce8d06>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3acdf9ce8d06>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3e055e1af6db {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_3e055e1af6db {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_3e055e1af6db>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_3e055e1af6db>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_3f1863e40745 {
    pub r#type: i32, // offset=0
    _pad_0: [u8; 4],
    pub func: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_device_getproperty) -> i32>, // offset=8
}
unsafe impl Sync for __anon_rec_3f1863e40745 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_3f1863e40745>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_3f1863e40745>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_3f1863e40745, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_3f1863e40745, func)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c07fabd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c07fabd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c07fabd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c07fabd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c087d94 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c087d94 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c087d94>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c087d94>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c0c666b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c0c666b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c0c666b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c0c666b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c104f42 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c104f42 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c104f42>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c104f42>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c10d219 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c10d219 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c10d219>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c10d219>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c14baf0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c14baf0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c14baf0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c14baf0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c18a3c7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c18a3c7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c18a3c7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c18a3c7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c1c8c9e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c1c8c9e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c1c8c9e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c1c8c9e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c1d0f75 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c1d0f75 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c1d0f75>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c1d0f75>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_40b83c20f84c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_40b83c20f84c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_40b83c20f84c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_40b83c20f84c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_413edc355ee4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_413edc355ee4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_413edc355ee4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_413edc355ee4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_413edc39ca92 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_413edc39ca92 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_413edc39ca92>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_413edc39ca92>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_413edc4607ee {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_413edc4607ee {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_413edc4607ee>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_413edc4607ee>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_430c4a2e4580 {
    pub core: u32, // offset=0
    pub core_dev: u32, // offset=4
    pub pwr: u32, // offset=8
    pub pwr_dev: u32, // offset=12
    pub hfi: u32, // offset=16
}
unsafe impl Sync for __anon_rec_430c4a2e4580 {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_430c4a2e4580>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_430c4a2e4580>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_430c4a2e4580, core)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_430c4a2e4580, core_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_430c4a2e4580, pwr)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_430c4a2e4580, pwr_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_430c4a2e4580, hfi)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_44cee0cf001a {
    pub ptr: *mut core::ffi::c_void, // offset=0
    pub dma_handle: u64, // offset=8
    pub size: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for __anon_rec_44cee0cf001a {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_44cee0cf001a>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_44cee0cf001a>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_44cee0cf001a, ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_44cee0cf001a, dma_handle)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_44cee0cf001a, size)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_45e69179313b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_45e69179313b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_45e69179313b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_45e69179313b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_45e69189da45 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_45e69189da45 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_45e69189da45>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_45e69189da45>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_45e69191abf3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_45e69191abf3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_45e69191abf3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_45e69191abf3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_45e6919617a1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_45e6919617a1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_45e6919617a1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_45e6919617a1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_45e6919de94f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_45e6919de94f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_45e6919de94f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_45e6919de94f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_45e6919e6c26 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_45e6919e6c26 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_45e6919e6c26>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_45e6919e6c26>()];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4a555a08889e {
    pub lock: spinlock, // offset=0
    pub unack_count: u32, // offset=4
    pub unack_wq: wait_queue_head, // offset=8
    pub defer_drawctxt: *mut adreno_context, // offset=32
    pub defer_ts: u32, // offset=40
    _pad_0: [u8; 4],
    pub flags: u64, // offset=48
    pub seqnum: atomic_t, // offset=56
    _pad_1: [u8; 4],
    pub soccp_rproc: *mut rproc, // offset=64
}
unsafe impl Sync for __anon_rec_4a555a08889e {}
const _: [(); 72] = [(); core::mem::size_of::<__anon_rec_4a555a08889e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_4a555a08889e>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_4a555a08889e, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_4a555a08889e, unack_count)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_4a555a08889e, unack_wq)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_4a555a08889e, defer_drawctxt)];
const _: [(); 40] = [(); core::mem::offset_of!(__anon_rec_4a555a08889e, defer_ts)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_4a555a08889e, flags)];
const _: [(); 56] = [(); core::mem::offset_of!(__anon_rec_4a555a08889e, seqnum)];
const _: [(); 64] = [(); core::mem::offset_of!(__anon_rec_4a555a08889e, soccp_rproc)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4b01f6eba814 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4b01f6eba814 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4b01f6eba814>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4b01f6eba814>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4b01f6f013c2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4b01f6f013c2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4b01f6f013c2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4b01f6f013c2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4b01f6fc511e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4b01f6fc511e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4b01f6fc511e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4b01f6fc511e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4f99a1f5e491 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4f99a1f5e491 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4f99a1f5e491>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4f99a1f5e491>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fdfe4f968b7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fdfe4f968b7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fdfe4f968b7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fdfe4f968b7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fdfe4f9eb8e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fdfe4f9eb8e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fdfe4f9eb8e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fdfe4f9eb8e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fdfe4fdd465 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fdfe4fdd465 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fdfe4fdd465>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fdfe4fdd465>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fdfe50628ea {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fdfe50628ea {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fdfe50628ea>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fdfe50628ea>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fe462e968bd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fe462e968bd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fe462e968bd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fe462e968bd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fe462e9eb94 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fe462e9eb94 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fe462e9eb94>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fe462e9eb94>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fe462edd46b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fe462edd46b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fe462edd46b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fe462edd46b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fe462f1bd42 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fe462f1bd42 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fe462f1bd42>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fe462f1bd42>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fe462f24019 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fe462f24019 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fe462f24019>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fe462f24019>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fe462fa11c7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fe462fa11c7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fe462fa11c7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fe462fa11c7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fe462fdfa9e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fe462fdfa9e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fe462fdfa9e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fe462fdfa9e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_4fe463064f23 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_4fe463064f23 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_4fe463064f23>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_4fe463064f23>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_52ac7df6f602 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_52ac7df6f602 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_52ac7df6f602>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_52ac7df6f602>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_52ac7e0821e3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_52ac7e0821e3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_52ac7e0821e3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_52ac7e0821e3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_52ac7e13dc68 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_52ac7e13dc68 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_52ac7e13dc68>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_52ac7e13dc68>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59e657570cad {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59e657570cad {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59e657570cad>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59e657570cad>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59e6575af584 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59e6575af584 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59e6575af584>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59e6575af584>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59e6575ede5b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59e6575ede5b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59e6575ede5b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59e6575ede5b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59e6575f6132 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59e6575f6132 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59e6575f6132>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59e6575f6132>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59e657634a09 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59e657634a09 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59e657634a09>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59e657634a09>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59e6576732e0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59e6576732e0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59e6576732e0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59e6576732e0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59e6576b9e8e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59e6576b9e8e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59e6576b9e8e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59e6576b9e8e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_59e65780306f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_59e65780306f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_59e65780306f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_59e65780306f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5bec41bcaf82 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5bec41bcaf82 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5bec41bcaf82>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5bec41bcaf82>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5cac60285724 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5cac60285724 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5cac60285724>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5cac60285724>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5cac604d0f38 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5cac604d0f38 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5cac604d0f38>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5cac604d0f38>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5cac60517ae6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5cac60517ae6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5cac60517ae6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5cac60517ae6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5ed6e253a7c0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5ed6e253a7c0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5ed6e253a7c0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5ed6e253a7c0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5ed6e25fe51c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5ed6e25fe51c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5ed6e25fe51c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5ed6e25fe51c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5ed6e26450ca {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5ed6e26450ca {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5ed6e26450ca>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5ed6e26450ca>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5ed6e2700b4f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5ed6e2700b4f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5ed6e2700b4f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5ed6e2700b4f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5edd727fea94 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5edd727fea94 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5edd727fea94>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5edd727fea94>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5edd7287bc42 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5edd7287bc42 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5edd7287bc42>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5edd7287bc42>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5edd72883f19 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5edd72883f19 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5edd72883f19>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5edd72883f19>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5edd728c27f0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5edd728c27f0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5edd728c27f0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5edd728c27f0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5edd729010c7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5edd729010c7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5edd729010c7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5edd729010c7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5edd7293f99e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5edd7293f99e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5edd7293f99e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5edd7293f99e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5edd72a5257f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5edd72a5257f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5edd72a5257f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5edd72a5257f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5edd72a90e56 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5edd72a90e56 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5edd72a90e56>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5edd72a90e56>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5f01bcd1d80b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5f01bcd1d80b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5f01bcd1d80b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5f01bcd1d80b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5f01bcd9a9b9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5f01bcd9a9b9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5f01bcd9a9b9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5f01bcd9a9b9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5f01bcde1567 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5f01bcde1567 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5f01bcde1567>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5f01bcde1567>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5f01bce28115 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_5f01bce28115 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_5f01bce28115>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_5f01bce28115>()];

// module-local | clang sizeof=80 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_5fc4c0f2d0ba {
    pub id: u32, // offset=0
    pub name: [u8; 74], // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for __anon_rec_5fc4c0f2d0ba {}
const _: [(); 80] = [(); core::mem::size_of::<__anon_rec_5fc4c0f2d0ba>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_5fc4c0f2d0ba>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_5fc4c0f2d0ba, id)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_5fc4c0f2d0ba, name)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_610d16162b99 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_610d16162b99 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_610d16162b99>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_610d16162b99>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_610d162268f5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_610d162268f5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_610d162268f5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_610d162268f5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_610d1626d4a3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_610d1626d4a3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_610d1626d4a3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_610d1626d4a3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_610d162abd7a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_610d162abd7a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_610d162abd7a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_610d162abd7a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_61e816f2cbbd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_61e816f2cbbd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_61e816f2cbbd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_61e816f2cbbd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_61e816fb2042 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_61e816fb2042 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_61e816fb2042>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_61e816fb2042>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_61e816fba319 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_61e816fba319 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_61e816fba319>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_61e816fba319>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_61e816ff8bf0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_61e816ff8bf0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_61e816ff8bf0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_61e816ff8bf0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_61e8170374c7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_61e8170374c7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_61e8170374c7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_61e8170374c7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_61e817075d9e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_61e817075d9e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_61e817075d9e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_61e817075d9e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_61e81707e075 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_61e81707e075 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_61e81707e075>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_61e81707e075>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_61e8170bc94c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_61e8170bc94c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_61e8170bc94c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_61e8170bc94c>()];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_649f6a196a3a {
    pub id: u32, // offset=0
    pub ts: u32, // offset=4
    pub r#type: u32, // offset=8
    pub age: u32, // offset=12
}
unsafe impl Sync for __anon_rec_649f6a196a3a {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_649f6a196a3a>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_649f6a196a3a>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_649f6a196a3a, id)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_649f6a196a3a, ts)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_649f6a196a3a, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_649f6a196a3a, age)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6615a9a962de {
    pub id: u32, // offset=0
    pub ts: u32, // offset=4
    pub prio: u32, // offset=8
    _pad_0: [u8; 4],
    pub flags: u64, // offset=16
    pub start: u64, // offset=24
    pub retire: u64, // offset=32
}
unsafe impl Sync for __anon_rec_6615a9a962de {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_6615a9a962de>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6615a9a962de>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_6615a9a962de, id)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_6615a9a962de, ts)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_6615a9a962de, prio)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_6615a9a962de, flags)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_6615a9a962de, start)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_6615a9a962de, retire)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_67056350c8dd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_67056350c8dd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_67056350c8dd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_67056350c8dd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_67056354b1b4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_67056354b1b4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_67056354b1b4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_67056354b1b4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_670563591d62 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_670563591d62 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_670563591d62>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_670563591d62>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6705635d0639 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6705635d0639 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6705635d0639>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6705635d0639>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_67056360ef10 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_67056360ef10 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_67056360ef10>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_67056360ef10>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_670563655abe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_670563655abe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_670563655abe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_670563655abe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6705637580f1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6705637580f1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6705637580f1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6705637580f1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6705637603c8 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6705637603c8 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6705637603c8>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6705637603c8>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_69b84142386d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_69b84142386d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_69b84142386d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_69b84142386d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_69b841462144 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_69b841462144 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_69b841462144>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_69b841462144>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_69b8414a0a1b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_69b8414a0a1b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_69b8414a0a1b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_69b8414a0a1b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_69b8414a8cf2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_69b8414a8cf2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_69b8414a8cf2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_69b8414a8cf2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_69b841525ea0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_69b841525ea0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_69b841525ea0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_69b841525ea0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_69b84152e177 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_69b84152e177 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_69b84152e177>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_69b84152e177>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_69b84156ca4e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_69b84156ca4e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_69b84156ca4e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_69b84156ca4e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6a3ee16f9c94 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6a3ee16f9c94 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6a3ee16f9c94>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6a3ee16f9c94>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6a3ee1776e42 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6a3ee1776e42 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6a3ee1776e42>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6a3ee1776e42>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6a3ee17bd9f0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6a3ee17bd9f0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6a3ee17bd9f0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6a3ee17bd9f0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6a3ee183ab9e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6a3ee183ab9e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6a3ee183ab9e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6a3ee183ab9e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6c7e967f13f1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6c7e967f13f1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6c7e967f13f1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6c7e967f13f1>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6d15d658d076 {
    pub entries: atomic_t, // offset=0
    _pad_0: [u8; 4],
    pub mapped: atomic64_t, // offset=8
    pub max_mapped: atomic64_t, // offset=16
}
unsafe impl Sync for __anon_rec_6d15d658d076 {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_6d15d658d076>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_6d15d658d076>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_6d15d658d076, entries)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_6d15d658d076, mapped)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_6d15d658d076, max_mapped)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6eb67b4fc2cb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6eb67b4fc2cb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6eb67b4fc2cb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6eb67b4fc2cb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ee696bb4099 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6ee696bb4099 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6ee696bb4099>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6ee696bb4099>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ee696bf2970 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6ee696bf2970 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6ee696bf2970>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6ee696bf2970>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ee696c77df5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6ee696c77df5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6ee696c77df5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6ee696c77df5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ee696c800cc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6ee696c800cc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6ee696c800cc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6ee696c800cc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ee696cbe9a3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6ee696cbe9a3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6ee696cbe9a3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6ee696cbe9a3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ee696cfd27a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6ee696cfd27a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6ee696cfd27a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6ee696cfd27a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ee696d3bb51 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6ee696d3bb51 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6ee696d3bb51>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6ee696d3bb51>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ee696d43e28 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6ee696d43e28 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6ee696d43e28>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6ee696d43e28>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6ee696d826ff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_6ee696d826ff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_6ee696d826ff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6ee696d826ff>()];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_71e2944c9f56 {
    pub lock: spinlock, // offset=0
    pub unack_count: u32, // offset=4
    pub unack_wq: wait_queue_head, // offset=8
    pub defer_drawctxt: *mut adreno_context, // offset=32
    pub defer_ts: u32, // offset=40
    _pad_0: [u8; 4],
    pub flags: u64, // offset=48
    pub seqnum: atomic_t, // offset=56
    _pad_1: [u8; 4],
}
unsafe impl Sync for __anon_rec_71e2944c9f56 {}
const _: [(); 64] = [(); core::mem::size_of::<__anon_rec_71e2944c9f56>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_71e2944c9f56>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_71e2944c9f56, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_71e2944c9f56, unack_count)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_71e2944c9f56, unack_wq)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_71e2944c9f56, defer_drawctxt)];
const _: [(); 40] = [(); core::mem::offset_of!(__anon_rec_71e2944c9f56, defer_ts)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_71e2944c9f56, flags)];
const _: [(); 56] = [(); core::mem::offset_of!(__anon_rec_71e2944c9f56, seqnum)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7401fc25e5c4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7401fc25e5c4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7401fc25e5c4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7401fc25e5c4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7401fc39f4ce {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7401fc39f4ce {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7401fc39f4ce>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7401fc39f4ce>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7401fc4f0986 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7401fc4f0986 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7401fc4f0986>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7401fc4f0986>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78899cfdb648 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78899cfdb648 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78899cfdb648>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78899cfdb648>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78899d019f1f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78899d019f1f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78899d019f1f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78899d019f1f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7899a723e4e5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7899a723e4e5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7899a723e4e5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7899a723e4e5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7899a72f9f6a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7899a72f9f6a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7899a72f9f6a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7899a72f9f6a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfe9f56ded {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfe9f56ded {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfe9f56ded>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfe9f56ded>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfe9f5f0c4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfe9f5f0c4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfe9f5f0c4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfe9f5f0c4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfe9f9d99b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfe9f9d99b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfe9f9d99b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfe9f9d99b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfe9fdc272 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfe9fdc272 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfe9fdc272>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfe9fdc272>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfe9fe4549 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfe9fe4549 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfe9fe4549>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfe9fe4549>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfea022e20 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfea022e20 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfea022e20>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfea022e20>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfea0616f7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfea0616f7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfea0616f7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfea0616f7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfea09ffce {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfea09ffce {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfea09ffce>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfea09ffce>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfea0a82a5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfea0a82a5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfea0a82a5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfea0a82a5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78dfea0e6b7c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78dfea0e6b7c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78dfea0e6b7c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78dfea0e6b7c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78e46823a66d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78e46823a66d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78e46823a66d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78e46823a66d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78e4682b781b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78e4682b781b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78e4682b781b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78e4682b781b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78e46838384e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78e46838384e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78e46838384e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78e46838384e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_78e468485e81 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_78e468485e81 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_78e468485e81>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_78e468485e81>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7ff52be21e55 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7ff52be21e55 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7ff52be21e55>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7ff52be21e55>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7ff52be68a03 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7ff52be68a03 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7ff52be68a03>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7ff52be68a03>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_7ff52bf2c75f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_7ff52bf2c75f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_7ff52bf2c75f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_7ff52bf2c75f>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_81c312f35e02 {
    pub vm_end: u64,
    pub vm_start: u64,
    pub _kforge_size_pad: [u8; 16],
}
unsafe impl Sync for __anon_rec_81c312f35e02 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_81c312f35e02>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_81c312f35e02>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82e65c94b05d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82e65c94b05d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82e65c94b05d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82e65c94b05d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82e65c989934 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82e65c989934 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82e65c989934>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82e65c989934>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82e65cb60271 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82e65cb60271 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82e65cb60271>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82e65cb60271>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82e65cb9eb48 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82e65cb9eb48 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82e65cb9eb48>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82e65cb9eb48>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_82e65cbdd41f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_82e65cbdd41f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_82e65cbdd41f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_82e65cbdd41f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_85ac656ed230 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_85ac656ed230 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_85ac656ed230>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_85ac656ed230>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_85ac657b0f8c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_85ac657b0f8c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_85ac657b0f8c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_85ac657b0f8c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_85ac6582e13a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_85ac6582e13a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_85ac6582e13a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_85ac6582e13a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_85ac65836411 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_85ac65836411 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_85ac65836411>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_85ac65836411>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_86abb796bede {
    pub id: u32, // offset=0
    pub ts: u32, // offset=4
    pub prio: u32, // offset=8
    _pad_0: [u8; 4],
    pub flags: u64, // offset=16
}
unsafe impl Sync for __anon_rec_86abb796bede {}
const _: [(); 24] = [(); core::mem::size_of::<__anon_rec_86abb796bede>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_86abb796bede>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_86abb796bede, id)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_86abb796bede, ts)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_86abb796bede, prio)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_86abb796bede, flags)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87d6e791ce47 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87d6e791ce47 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87d6e791ce47>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87d6e791ce47>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87d6e7999ff5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87d6e7999ff5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87d6e7999ff5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87d6e7999ff5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87d6e79a22cc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87d6e79a22cc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87d6e79a22cc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87d6e79a22cc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87d6e79e0ba3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87d6e79e0ba3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87d6e79e0ba3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87d6e79e0ba3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87d6e7a1f47a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87d6e7a1f47a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87d6e7a1f47a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87d6e7a1f47a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87d6e7a5dd51 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87d6e7a5dd51 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87d6e7a5dd51>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87d6e7a5dd51>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87d6e7a66028 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87d6e7a66028 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87d6e7a66028>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87d6e7a66028>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87d6e7aa48ff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87d6e7aa48ff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87d6e7aa48ff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87d6e7aa48ff>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87d6e7ae31d6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87d6e7ae31d6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87d6e7ae31d6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87d6e7ae31d6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87dd77d22025 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87dd77d22025 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87dd77d22025>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87dd77d22025>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87dd77dee058 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87dd77dee058 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87dd77dee058>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87dd77dee058>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_87dd77e2c92f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_87dd77e2c92f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_87dd77e2c92f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_87dd77e2c92f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8801c0a405e9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8801c0a405e9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8801c0a405e9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8801c0a405e9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8801c0a87197 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8801c0a87197 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8801c0a87197>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8801c0a87197>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8801c0b4aef3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_8801c0b4aef3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_8801c0b4aef3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8801c0b4aef3>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8a85a660593a {
    pub id: u32, // offset=0
    _pad_0: [u8; 4],
    pub seqno: u64, // offset=8
}
unsafe impl Sync for __anon_rec_8a85a660593a {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_8a85a660593a>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_8a85a660593a>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_8a85a660593a, id)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_8a85a660593a, seqno)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8e9b142a9546 {
    _pad_0: [u8; 32],
    pub num: u32, // offset=32
    pub max: u32, // offset=36
    pub width: u32, // offset=40
    _pad_1: [u8; 36],
    pub ib_kbps: *mut u32, // offset=80
    pub floating: bool, // offset=88
    _pad_2: [u8; 7],
}
unsafe impl Sync for __anon_rec_8e9b142a9546 {}
const _: [(); 96] = [(); core::mem::size_of::<__anon_rec_8e9b142a9546>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_8e9b142a9546>()];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_8e9b142a9546, num)];
const _: [(); 36] = [(); core::mem::offset_of!(__anon_rec_8e9b142a9546, max)];
const _: [(); 40] = [(); core::mem::offset_of!(__anon_rec_8e9b142a9546, width)];
const _: [(); 80] = [(); core::mem::offset_of!(__anon_rec_8e9b142a9546, ib_kbps)];
const _: [(); 88] = [(); core::mem::offset_of!(__anon_rec_8e9b142a9546, floating)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_8edb91cd69fe {
    pub val: atomic_t,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_8edb91cd69fe {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_8edb91cd69fe>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_8edb91cd69fe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_933ee6ca26aa {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_933ee6ca26aa {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_933ee6ca26aa>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_933ee6ca26aa>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_933ee6d27b2f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_933ee6d27b2f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_933ee6d27b2f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_933ee6d27b2f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_98ec0b797905 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_98ec0b797905 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_98ec0b797905>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_98ec0b797905>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_98ec0b7de4b3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_98ec0b7de4b3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_98ec0b7de4b3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_98ec0b7de4b3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9a054af0c31f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9a054af0c31f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9a054af0c31f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9a054af0c31f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9a054af145f6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9a054af145f6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9a054af145f6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9a054af145f6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9caee8a612d4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9caee8a612d4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9caee8a612d4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9caee8a612d4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9caee8b2d307 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9caee8b2d307 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9caee8b2d307>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9caee8b2d307>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9caee8b6bbde {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9caee8b6bbde {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9caee8b6bbde>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9caee8b6bbde>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9d020167f522 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9d020167f522 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9d020167f522>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9d020167f522>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9d0201781b55 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9d0201781b55 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9d0201781b55>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9d0201781b55>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9d02017c8703 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9d02017c8703 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9d02017c8703>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9d02017c8703>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9d3ec8e28a3d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9d3ec8e28a3d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9d3ec8e28a3d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9d3ec8e28a3d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9d3ec9074251 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9d3ec9074251 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9d3ec9074251>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9d3ec9074251>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_9d3ec90badff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_9d3ec90badff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_9d3ec90badff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_9d3ec90badff>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a1e46d61ccf4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a1e46d61ccf4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a1e46d61ccf4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a1e46d61ccf4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a1e46d7a47ac {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a1e46d7a47ac {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a1e46d7a47ac>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a1e46d7a47ac>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a1e46d7eb35a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a1e46d7eb35a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a1e46d7eb35a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a1e46d7eb35a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a1e46d868508 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a1e46d868508 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a1e46d868508>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a1e46d868508>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a1e46d8af0b6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a1e46d8af0b6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a1e46d8af0b6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a1e46d8af0b6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a3defd37ab9d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a3defd37ab9d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a3defd37ab9d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a3defd37ab9d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a3defd400022 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a3defd400022 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a3defd400022>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a3defd400022>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a3defd4854a7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a3defd4854a7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a3defd4854a7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a3defd4854a7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a3defd502655 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a3defd502655 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a3defd502655>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a3defd502655>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a475990264c9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a475990264c9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a475990264c9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a475990264c9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a73eab27fa69 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a73eab27fa69 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a73eab27fa69>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a73eab27fa69>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a73eab2c6617 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a73eab2c6617 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a73eab2c6617>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a73eab2c6617>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_a73eab48c9a6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_a73eab48c9a6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_a73eab48c9a6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_a73eab48c9a6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ab7bd214d4d9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ab7bd214d4d9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ab7bd214d4d9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ab7bd214d4d9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ab7bd218bdb0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ab7bd218bdb0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ab7bd218bdb0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ab7bd218bdb0>()];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ab9de8a11436 {
    pub idx: u32, // offset=0
    pub pri: u32, // offset=4
    pub status: u32, // offset=8
}
unsafe impl Sync for __anon_rec_ab9de8a11436 {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_ab9de8a11436>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_ab9de8a11436>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_ab9de8a11436, idx)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_ab9de8a11436, pri)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_ab9de8a11436, status)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_abce257d7e94 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_abce257d7e94 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_abce257d7e94>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_abce257d7e94>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_abce2585d319 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_abce2585d319 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_abce2585d319>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_abce2585d319>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_abce258da4c7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_abce258da4c7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_abce258da4c7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_abce258da4c7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_abce259e4dd1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_abce259e4dd1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_abce259e4dd1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_abce259e4dd1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ac0cd17de569 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ac0cd17de569 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ac0cd17de569>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ac0cd17de569>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ac0cd18e0b9c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ac0cd18e0b9c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ac0cd18e0b9c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ac0cd18e0b9c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ac0cd18e8e73 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ac0cd18e8e73 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ac0cd18e8e73>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ac0cd18e8e73>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ac0cd192774a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ac0cd192774a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ac0cd192774a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ac0cd192774a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aeac6ab0e18e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aeac6ab0e18e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aeac6ab0e18e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aeac6ab0e18e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aeac6ab8b33c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aeac6ab8b33c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aeac6ab8b33c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aeac6ab8b33c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aeac6abd1eea {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aeac6abd1eea {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aeac6abd1eea>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aeac6abd1eea>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aeac6ac18a98 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aeac6ac18a98 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aeac6ac18a98>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aeac6ac18a98>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aeac6ac95c46 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aeac6ac95c46 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aeac6ac95c46>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aeac6ac95c46>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aeea5170ac0c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aeea5170ac0c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aeea5170ac0c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aeea5170ac0c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aeea517d6c3f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aeea517d6c3f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aeea517d6c3f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aeea517d6c3f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aeea51815516 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_aeea51815516 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_aeea51815516>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_aeea51815516>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_aeeacf3ca928 {
    pub quirk: u32, // offset=0
    _pad_0: [u8; 4],
    pub prop: *const u8, // offset=8
}
unsafe impl Sync for __anon_rec_aeeacf3ca928 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_aeeacf3ca928>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_aeeacf3ca928>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_aeeacf3ca928, quirk)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_aeeacf3ca928, prop)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0d6ec91bc54 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0d6ec91bc54 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0d6ec91bc54>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0d6ec91bc54>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0d6ec95a52b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0d6ec95a52b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0d6ec95a52b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0d6ec95a52b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0d6ec998e02 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0d6ec998e02 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0d6ec998e02>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0d6ec998e02>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0d6ec9a10d9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0d6ec9a10d9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0d6ec9a10d9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0d6ec9a10d9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0d6ec9df9b0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0d6ec9df9b0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0d6ec9df9b0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0d6ec9df9b0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0d6eca1e287 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0d6eca1e287 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0d6eca1e287>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0d6eca1e287>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0d6eca2655e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0d6eca2655e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0d6eca2655e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0d6eca2655e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0d6ecaab9e3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0d6ecaab9e3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0d6ecaab9e3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0d6ecaab9e3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0d6ecaea2ba {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0d6ecaea2ba {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0d6ecaea2ba>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0d6ecaea2ba>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0dd7d002079 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0dd7d002079 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0dd7d002079>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0dd7d002079>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0dd7d040950 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0dd7d040950 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0dd7d040950>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0dd7d040950>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b0dd7d1c8408 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b0dd7d1c8408 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b0dd7d1c8408>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b0dd7d1c8408>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b42b83be5eef {
    pub lru: list_head, // offset=0
    _pad_0: [u8; 24],
}
unsafe impl Sync for __anon_rec_b42b83be5eef {}
const _: [(); 40] = [(); core::mem::size_of::<__anon_rec_b42b83be5eef>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_b42b83be5eef>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_b42b83be5eef, lru)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b563c50e0fda {
    pub idx: u32, // offset=0
    pub pri: u32, // offset=4
    pub status: u32, // offset=8
}
unsafe impl Sync for __anon_rec_b563c50e0fda {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_b563c50e0fda>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_b563c50e0fda>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_b563c50e0fda, idx)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_b563c50e0fda, pri)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_b563c50e0fda, status)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b9cf26cf91fb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b9cf26cf91fb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b9cf26cf91fb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b9cf26cf91fb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b9cf26d3fda9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b9cf26d3fda9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b9cf26d3fda9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b9cf26d3fda9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b9cf26dbcf57 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b9cf26dbcf57 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b9cf26dbcf57>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b9cf26dbcf57>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_b9cf26e03b05 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_b9cf26e03b05 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_b9cf26e03b05>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_b9cf26e03b05>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bad6ceca6c4d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bad6ceca6c4d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bad6ceca6c4d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bad6ceca6c4d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bad6cecaef24 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bad6cecaef24 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bad6cecaef24>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bad6cecaef24>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bad6ceced7fb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bad6ceced7fb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bad6ceced7fb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bad6ceced7fb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bad6ced2c0d2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bad6ced2c0d2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bad6ced2c0d2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bad6ced2c0d2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bad6ced343a9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bad6ced343a9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bad6ced343a9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bad6ced343a9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bad6cedb1557 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bad6cedb1557 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bad6cedb1557>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bad6cedb1557>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bad6cee369dc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bad6cee369dc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bad6cee369dc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bad6cee369dc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc3eebefd279 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc3eebefd279 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc3eebefd279>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc3eebefd279>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc3eec03e183 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc3eec03e183 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc3eec03e183>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc3eec03e183>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc3eec0c3608 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc3eec0c3608 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc3eec0c3608>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc3eec0c3608>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc454d0f6154 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc454d0f6154 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc454d0f6154>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc454d0f6154>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc454d173302 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc454d173302 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc454d173302>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc454d173302>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_bc454d341968 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_bc454d341968 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_bc454d341968>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_bc454d341968>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c22aa226c348 {
    pub core: u32, // offset=0
    pub core_dev: u32, // offset=4
    pub pwr: u32, // offset=8
    pub pwr_dev: u32, // offset=12
    pub hfi: u32, // offset=16
}
unsafe impl Sync for __anon_rec_c22aa226c348 {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_c22aa226c348>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_c22aa226c348>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_c22aa226c348, core)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_c22aa226c348, core_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_c22aa226c348, pwr)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_c22aa226c348, pwr_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_c22aa226c348, hfi)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c602054acc0a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c602054acc0a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c602054acc0a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c602054acc0a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c602054b4ee1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c602054b4ee1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c602054b4ee1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c602054b4ee1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c6020553208f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c6020553208f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c6020553208f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c6020553208f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c63ece288272 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c63ece288272 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c63ece288272>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c63ece288272>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c63ece3542a5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c63ece3542a5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c63ece3542a5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c63ece3542a5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c63ece3d1453 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c63ece3d1453 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c63ece3d1453>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c63ece3d1453>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_c63ece45ebaf {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_c63ece45ebaf {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_c63ece45ebaf>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_c63ece45ebaf>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ca4274045f57 {
    pub r#type: i32, // offset=0
    _pad_0: [u8; 4],
    pub func: Option<unsafe extern "C" fn(*mut kgsl_device_private, *mut kgsl_device_getproperty) -> i64>, // offset=8
}
unsafe impl Sync for __anon_rec_ca4274045f57 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_ca4274045f57>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_ca4274045f57>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_ca4274045f57, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_ca4274045f57, func)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cae47151640f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cae47151640f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cae47151640f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cae47151640f>()];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_caf2e3eb701e {
    pub idx: u32, // offset=0
    pub pri: u32, // offset=4
    pub status: u32, // offset=8
}
unsafe impl Sync for __anon_rec_caf2e3eb701e {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_caf2e3eb701e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_caf2e3eb701e>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_caf2e3eb701e, idx)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_caf2e3eb701e, pri)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_caf2e3eb701e, status)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ccdf010207cd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ccdf010207cd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ccdf010207cd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ccdf010207cd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ccdf0105f0a4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ccdf0105f0a4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ccdf0105f0a4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ccdf0105f0a4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ccdf010a5c52 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ccdf010a5c52 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ccdf010a5c52>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ccdf010a5c52>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ccdf010e4529 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ccdf010e4529 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ccdf010e4529>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ccdf010e4529>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ccdf010ec800 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ccdf010ec800 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ccdf010ec800>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ccdf010ec800>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ccdf0112b0d7 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ccdf0112b0d7 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ccdf0112b0d7>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ccdf0112b0d7>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ccdf011699ae {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ccdf011699ae {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ccdf011699ae>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ccdf011699ae>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ccdf011eee33 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ccdf011eee33 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ccdf011eee33>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ccdf011eee33>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ccdf0122d70a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ccdf0122d70a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ccdf0122d70a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ccdf0122d70a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cd759e33cb1d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cd759e33cb1d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cd759e33cb1d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cd759e33cb1d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cd759e5d71b6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cd759e5d71b6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cd759e5d71b6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cd759e5d71b6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cf1d339aae20 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cf1d339aae20 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cf1d339aae20>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cf1d339aae20>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cf1d33a302a5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cf1d33a302a5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cf1d33a302a5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cf1d33a302a5>()];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cfa950253fe5 {
    _pad_0: [u8; 8],
    pub lru: list_head, // offset=8
    _pad_1: [u8; 40],
}
unsafe impl Sync for __anon_rec_cfa950253fe5 {}
const _: [(); 64] = [(); core::mem::size_of::<__anon_rec_cfa950253fe5>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_cfa950253fe5>()];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_cfa950253fe5, lru)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_cfad83320967 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_cfad83320967 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_cfad83320967>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_cfad83320967>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d03eb059e394 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d03eb059e394 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d03eb059e394>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d03eb059e394>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d03eb0725e4c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d03eb0725e4c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d03eb0725e4c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d03eb0725e4c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d03eb0830756 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d03eb0830756 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d03eb0830756>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d03eb0830756>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4ce2ab7396d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4ce2ab7396d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4ce2ab7396d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4ce2ab7396d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4ce2abb2244 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4ce2abb2244 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4ce2abb2244>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4ce2abb2244>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4ce2abf0b1b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4ce2abf0b1b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4ce2abf0b1b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4ce2abf0b1b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4ce2abf8df2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4ce2abf8df2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4ce2abf8df2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4ce2abf8df2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4ce2ac75fa0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4ce2ac75fa0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4ce2ac75fa0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4ce2ac75fa0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4ce2acbcb4e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4ce2acbcb4e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4ce2acbcb4e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4ce2acbcb4e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4ce2ae05d2f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4ce2ae05d2f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4ce2ae05d2f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4ce2ae05d2f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d4ce2ae44606 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d4ce2ae44606 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d4ce2ae44606>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d4ce2ae44606>()];

// module-local | clang sizeof=44 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5841939a3ae {
    pub submit_cmd: hfi_submit_cmd, // offset=0
    pub issue_ib: hfi_issue_ib, // offset=32
}
unsafe impl Sync for __anon_rec_d5841939a3ae {}
const _: [(); 44] = [(); core::mem::size_of::<__anon_rec_d5841939a3ae>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5841939a3ae>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_d5841939a3ae, submit_cmd)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_d5841939a3ae, issue_ib)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c15236f727 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c15236f727 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c15236f727>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c15236f727>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c1523779fe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c1523779fe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c1523779fe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c1523779fe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c1523b62d5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c1523b62d5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c1523b62d5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c1523b62d5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c1523f4bac {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c1523f4bac {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c1523f4bac>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c1523f4bac>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c152433483 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c152433483 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c152433483>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c152433483>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c15243b75a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c15243b75a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c15243b75a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c15243b75a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c15247a031 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c15247a031 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c15247a031>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c15247a031>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c1524b8908 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c1524b8908 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c1524b8908>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c1524b8908>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c1524c0bdf {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c1524c0bdf {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c1524c0bdf>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c1524c0bdf>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d5c1524ff4b6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d5c1524ff4b6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d5c1524ff4b6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d5c1524ff4b6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d7ac6face6c4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d7ac6face6c4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d7ac6face6c4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d7ac6face6c4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d7ac6fb4b872 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d7ac6fb4b872 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d7ac6fb4b872>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d7ac6fb4b872>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d7ac6fb92420 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d7ac6fb92420 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d7ac6fb92420>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d7ac6fb92420>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d7ac6fc0f5ce {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d7ac6fc0f5ce {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d7ac6fc0f5ce>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d7ac6fc0f5ce>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d7ac6fc9cd2a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d7ac6fc9cd2a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d7ac6fc9cd2a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d7ac6fc9cd2a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9d6f1cb772d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9d6f1cb772d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9d6f1cb772d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9d6f1cb772d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9d6f1cf6004 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9d6f1cf6004 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9d6f1cf6004>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9d6f1cf6004>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9d6f1d7b489 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9d6f1d7b489 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9d6f1d7b489>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9d6f1d7b489>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9d6f1d83760 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9d6f1d83760 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9d6f1d83760>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9d6f1d83760>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9d6f1dc2037 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9d6f1dc2037 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9d6f1dc2037>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9d6f1dc2037>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9d6f1e0090e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9d6f1e0090e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9d6f1e0090e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9d6f1e0090e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9dd80d24e57 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9dd80d24e57 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9dd80d24e57>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9dd80d24e57>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9dd80d2d12e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9dd80d2d12e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9dd80d2d12e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9dd80d2d12e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9dd80d6ba05 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9dd80d6ba05 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9dd80d6ba05>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9dd80d6ba05>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9dd80daa2dc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9dd80daa2dc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9dd80daa2dc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9dd80daa2dc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9dd80db25b3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9dd80db25b3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9dd80db25b3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9dd80db25b3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9dd80e2f761 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9dd80e2f761 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9dd80e2f761>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9dd80e2f761>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9dd80e6e038 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9dd80e6e038 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9dd80e6e038>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9dd80e6e038>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_d9dd80e7630f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_d9dd80e7630f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_d9dd80e7630f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_d9dd80e7630f>()];

// module-local | clang sizeof=80 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_dd89a55e89ba {
    pub id: u32, // offset=0
    pub name: [u8; 74], // offset=4
    _pad_0: [u8; 2],
}
unsafe impl Sync for __anon_rec_dd89a55e89ba {}
const _: [(); 80] = [(); core::mem::size_of::<__anon_rec_dd89a55e89ba>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_dd89a55e89ba>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_dd89a55e89ba, id)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_dd89a55e89ba, name)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_def2dea1cf0e {
    pub ptr: *mut core::ffi::c_void, // offset=0
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for __anon_rec_def2dea1cf0e {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_def2dea1cf0e>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_def2dea1cf0e>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_def2dea1cf0e, ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_def2dea1cf0e, size)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e2cf2c094cd4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e2cf2c094cd4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e2cf2c094cd4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e2cf2c094cd4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e2cf2c0db882 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e2cf2c0db882 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e2cf2c0db882>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e2cf2c0db882>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d404a9fd {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d404a9fd {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d404a9fd>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d404a9fd>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d40892d4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d40892d4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d40892d4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d40892d4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d40915ab {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d40915ab {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d40915ab>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d40915ab>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d40cfe82 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d40cfe82 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d40cfe82>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d40cfe82>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d410e759 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d410e759 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d410e759>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d410e759>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d4116a30 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d4116a30 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d4116a30>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d4116a30>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d4155307 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d4155307 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d4155307>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d4155307>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d4193bde {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d4193bde {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d4193bde>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d4193bde>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d4219063 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d4219063 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d4219063>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d4219063>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e3d6d425793a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e3d6d425793a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e3d6d425793a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e3d6d425793a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_e5455255dc60 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_e5455255dc60 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_e5455255dc60>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_e5455255dc60>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ea3ec097b260 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ea3ec097b260 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ea3ec097b260>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ea3ec097b260>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ea3ec09f840e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ea3ec09f840e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ea3ec09f840e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ea3ec09f840e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ea3ec0a3efbc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ea3ec0a3efbc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ea3ec0a3efbc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ea3ec0a3efbc>()];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ea5c9d9de5b8 {
    pub vmalloc: atomic64_t, // offset=0
    pub vmalloc_max: atomic64_t, // offset=8
    pub page_alloc: atomic64_t, // offset=16
    pub page_alloc_max: atomic64_t, // offset=24
    pub coherent: atomic64_t, // offset=32
    pub coherent_max: atomic64_t, // offset=40
    pub secure: atomic64_t, // offset=48
    pub secure_max: atomic64_t, // offset=56
    pub mapped: atomic64_t, // offset=64
    pub mapped_max: atomic64_t, // offset=72
}
unsafe impl Sync for __anon_rec_ea5c9d9de5b8 {}
const _: [(); 80] = [(); core::mem::size_of::<__anon_rec_ea5c9d9de5b8>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_ea5c9d9de5b8>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, vmalloc)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, vmalloc_max)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, page_alloc)];
const _: [(); 24] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, page_alloc_max)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, coherent)];
const _: [(); 40] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, coherent_max)];
const _: [(); 48] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, secure)];
const _: [(); 56] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, secure_max)];
const _: [(); 64] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, mapped)];
const _: [(); 72] = [(); core::mem::offset_of!(__anon_rec_ea5c9d9de5b8, mapped_max)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_eaca0bba397b {
    pub reg: u32, // offset=0
    pub base: u32, // offset=4
    pub count: u32, // offset=8
}
unsafe impl Sync for __anon_rec_eaca0bba397b {}
const _: [(); 12] = [(); core::mem::size_of::<__anon_rec_eaca0bba397b>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_eaca0bba397b>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_eaca0bba397b, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_eaca0bba397b, base)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_eaca0bba397b, count)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553d87699 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553d87699 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553d87699>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553d87699>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553dc5f70 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553dc5f70 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553dc5f70>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553dc5f70>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553e4b3f5 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553e4b3f5 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553e4b3f5>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553e4b3f5>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553e536cc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553e536cc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553e536cc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553e536cc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553e91fa3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553e91fa3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553e91fa3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553e91fa3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553ed087a {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553ed087a {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553ed087a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553ed087a>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553f0f151 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553f0f151 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553f0f151>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553f0f151>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553f17428 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553f17428 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553f17428>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553f17428>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553f55cff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553f55cff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553f55cff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553f55cff>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ec0553f945d6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ec0553f945d6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ec0553f945d6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ec0553f945d6>()];

// module-local | clang sizeof=44 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_edcb068ab868 {
    pub submit_cmd: hfi_submit_cmd, // offset=0
    pub issue_ib: hfi_issue_ib, // offset=32
}
unsafe impl Sync for __anon_rec_edcb068ab868 {}
const _: [(); 44] = [(); core::mem::size_of::<__anon_rec_edcb068ab868>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_edcb068ab868>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_edcb068ab868, submit_cmd)];
const _: [(); 32] = [(); core::mem::offset_of!(__anon_rec_edcb068ab868, issue_ib)];

// module-local | clang sizeof=4 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_eed0022bbcfe {
    pub list_length: u16,
    pub list_offset: u16,
    pub ifpc_list_len: u8,
    pub preemption_list_len: u8,
    pub dynamic_list_len: u16,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_eed0022bbcfe {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_eed0022bbcfe>()];
const _: [(); 2] = [(); core::mem::align_of::<__anon_rec_eed0022bbcfe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef15de5dd21d {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef15de5dd21d {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef15de5dd21d>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef15de5dd21d>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef15de5e54f4 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef15de5e54f4 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef15de5e54f4>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef15de5e54f4>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef15de623dcb {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef15de623dcb {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef15de623dcb>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef15de623dcb>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef15de6626a2 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef15de6626a2 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef15de6626a2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef15de6626a2>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef15de6e7b27 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef15de6e7b27 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef15de6e7b27>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef15de6e7b27>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef15de6efdfe {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef15de6efdfe {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef15de6efdfe>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef15de6efdfe>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef15de7f2431 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef15de7f2431 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef15de7f2431>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef15de7f2431>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef15de830d08 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef15de830d08 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef15de830d08>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef15de830d08>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef3ed3775203 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef3ed3775203 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef3ed3775203>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef3ed3775203>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef3ed37bbdb1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef3ed37bbdb1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef3ed37bbdb1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef3ed37bbdb1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ef3ed3838f5f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_ef3ed3838f5f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_ef3ed3838f5f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_ef3ed3838f5f>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_efd52644ded6 {
    pub rlock: raw_spinlock,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_efd52644ded6 {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_efd52644ded6>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_efd52644ded6>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f0e69463cffa {
    pub cur: atomic64_t, // offset=0
    pub max: u64, // offset=8
}
unsafe impl Sync for __anon_rec_f0e69463cffa {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_f0e69463cffa>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_f0e69463cffa>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_f0e69463cffa, cur)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_f0e69463cffa, max)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f17e86feefff {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f17e86feefff {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f17e86feefff>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f17e86feefff>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f3dff85514ba {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f3dff85514ba {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f3dff85514ba>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f3dff85514ba>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f3dff858fd91 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f3dff858fd91 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f3dff858fd91>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f3dff858fd91>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f5df064882d9 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f5df064882d9 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f5df064882d9>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f5df064882d9>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f5df064c6bb0 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f5df064c6bb0 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f5df064c6bb0>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f5df064c6bb0>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f5df06505487 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f5df06505487 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f5df06505487>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f5df06505487>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f5df0650d75e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f5df0650d75e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f5df0650d75e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f5df0650d75e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f5df0665693f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f5df0665693f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f5df0665693f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f5df0665693f>()];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f71b46e9ad7e {
    pub core: u32, // offset=0
    pub core_dev: u32, // offset=4
    pub pwr: u32, // offset=8
    pub pwr_dev: u32, // offset=12
    pub hfi: u32, // offset=16
}
unsafe impl Sync for __anon_rec_f71b46e9ad7e {}
const _: [(); 20] = [(); core::mem::size_of::<__anon_rec_f71b46e9ad7e>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_f71b46e9ad7e>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_f71b46e9ad7e, core)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_f71b46e9ad7e, core_dev)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_f71b46e9ad7e, pwr)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_f71b46e9ad7e, pwr_dev)];
const _: [(); 16] = [(); core::mem::offset_of!(__anon_rec_f71b46e9ad7e, hfi)];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8ad8714e04f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8ad8714e04f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8ad8714e04f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8ad8714e04f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d713610c3b {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d713610c3b {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d713610c3b>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d713610c3b>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d71364f512 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d71364f512 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d71364f512>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d71364f512>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d71371b545 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d71371b545 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d71371b545>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d71371b545>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d713759e1c {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d713759e1c {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d713759e1c>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d713759e1c>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d7137986f3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d7137986f3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d7137986f3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d7137986f3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d7137a09ca {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d7137a09ca {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d7137a09ca>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d7137a09ca>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d7137df2a1 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d7137df2a1 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d7137df2a1>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d7137df2a1>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d71381db78 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d71381db78 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d71381db78>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d71381db78>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d71385c44f {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d71385c44f {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d71385c44f>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d71385c44f>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8d713864726 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8d713864726 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8d713864726>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8d713864726>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8dda39df819 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8dda39df819 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8dda39df819>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8dda39df819>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_f8dda3a9b29e {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_f8dda3a9b29e {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_f8dda3a9b29e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_f8dda3a9b29e>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fddfda85f305 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fddfda85f305 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fddfda85f305>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fddfda85f305>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fddfda89dbdc {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fddfda89dbdc {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fddfda89dbdc>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fddfda89dbdc>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fddfda8a5eb3 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fddfda8a5eb3 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fddfda8a5eb3>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fddfda8a5eb3>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fddfda923061 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fddfda923061 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fddfda923061>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fddfda923061>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fddfda9a84e6 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fddfda9a84e6 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fddfda9a84e6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fddfda9a84e6>()];

// module-local | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_fde458abd700 {
    _empty: [u8; 0],
}
unsafe impl Sync for __anon_rec_fde458abd700 {}
const _: [(); 0] = [(); core::mem::size_of::<__anon_rec_fde458abd700>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_fde458abd700>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct __anon_rec_ff049c5e31fe {
    pub id: u32, // offset=0
    _pad_0: [u8; 4],
    pub seqno: u64, // offset=8
}
unsafe impl Sync for __anon_rec_ff049c5e31fe {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_ff049c5e31fe>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_ff049c5e31fe>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_ff049c5e31fe, id)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_ff049c5e31fe, seqno)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct __va_list {
    _pad_0: [u8; 32],
}
unsafe impl Sync for __va_list {}
const _: [(); 32] = [(); core::mem::size_of::<__va_list>()];
const _: [(); 8] = [(); core::mem::align_of::<__va_list>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a5xx_hlsq_sp_tp_regs {
    pub statetype: u32, // offset=0
    pub ahbaddr: u32, // offset=4
    pub size: u32, // offset=8
    _pad_0: [u8; 4],
    pub offset: u64, // offset=16
}
unsafe impl Sync for a5xx_hlsq_sp_tp_regs {}
const _: [(); 24] = [(); core::mem::size_of::<a5xx_hlsq_sp_tp_regs>()];
const _: [(); 8] = [(); core::mem::align_of::<a5xx_hlsq_sp_tp_regs>()];
const _: [(); 0] = [(); core::mem::offset_of!(a5xx_hlsq_sp_tp_regs, statetype)];
const _: [(); 4] = [(); core::mem::offset_of!(a5xx_hlsq_sp_tp_regs, ahbaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(a5xx_hlsq_sp_tp_regs, size)];
const _: [(); 16] = [(); core::mem::offset_of!(a5xx_hlsq_sp_tp_regs, offset)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a5xx_shader_block {
    pub statetype: u32, // offset=0
    pub sz: u32, // offset=4
    pub offset: u64, // offset=8
}
unsafe impl Sync for a5xx_shader_block {}
const _: [(); 16] = [(); core::mem::size_of::<a5xx_shader_block>()];
const _: [(); 8] = [(); core::mem::align_of::<a5xx_shader_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(a5xx_shader_block, statetype)];
const _: [(); 4] = [(); core::mem::offset_of!(a5xx_shader_block, sz)];
const _: [(); 8] = [(); core::mem::offset_of!(a5xx_shader_block, offset)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a5xx_shader_block_info {
    pub block: *mut a5xx_shader_block, // offset=0
    pub bank: u32, // offset=8
    _pad_0: [u8; 4],
    pub offset: u64, // offset=16
}
unsafe impl Sync for a5xx_shader_block_info {}
const _: [(); 24] = [(); core::mem::size_of::<a5xx_shader_block_info>()];
const _: [(); 8] = [(); core::mem::align_of::<a5xx_shader_block_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(a5xx_shader_block_info, block)];
const _: [(); 8] = [(); core::mem::offset_of!(a5xx_shader_block_info, bank)];
const _: [(); 16] = [(); core::mem::offset_of!(a5xx_shader_block_info, offset)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_cluster_dbgahb_registers {
    pub id: u32, // offset=0
    pub regbase: u32, // offset=4
    pub statetype: u32, // offset=8
    _pad_0: [u8; 4],
    pub regs: *const u32, // offset=16
    pub num_sets: u32, // offset=24
    pub offset0: u32, // offset=28
    pub offset1: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for a6xx_cluster_dbgahb_registers {}
const _: [(); 40] = [(); core::mem::size_of::<a6xx_cluster_dbgahb_registers>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_cluster_dbgahb_registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_cluster_dbgahb_registers, id)];
const _: [(); 4] = [(); core::mem::offset_of!(a6xx_cluster_dbgahb_registers, regbase)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_cluster_dbgahb_registers, statetype)];
const _: [(); 16] = [(); core::mem::offset_of!(a6xx_cluster_dbgahb_registers, regs)];
const _: [(); 24] = [(); core::mem::offset_of!(a6xx_cluster_dbgahb_registers, num_sets)];
const _: [(); 28] = [(); core::mem::offset_of!(a6xx_cluster_dbgahb_registers, offset0)];
const _: [(); 32] = [(); core::mem::offset_of!(a6xx_cluster_dbgahb_registers, offset1)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_cluster_dbgahb_regs_info {
    pub cluster: *mut a6xx_cluster_dbgahb_registers, // offset=0
    pub ctxt_id: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for a6xx_cluster_dbgahb_regs_info {}
const _: [(); 16] = [(); core::mem::size_of::<a6xx_cluster_dbgahb_regs_info>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_cluster_dbgahb_regs_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_cluster_dbgahb_regs_info, cluster)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_cluster_dbgahb_regs_info, ctxt_id)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_cluster_registers {
    pub id: u32, // offset=0
    _pad_0: [u8; 4],
    pub regs: *const u32, // offset=8
    pub num_sets: u32, // offset=16
    _pad_1: [u8; 4],
    pub sel: *const sel_reg, // offset=24
    pub offset0: u32, // offset=32
    pub offset1: u32, // offset=36
}
unsafe impl Sync for a6xx_cluster_registers {}
const _: [(); 40] = [(); core::mem::size_of::<a6xx_cluster_registers>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_cluster_registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_cluster_registers, id)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_cluster_registers, regs)];
const _: [(); 16] = [(); core::mem::offset_of!(a6xx_cluster_registers, num_sets)];
const _: [(); 24] = [(); core::mem::offset_of!(a6xx_cluster_registers, sel)];
const _: [(); 32] = [(); core::mem::offset_of!(a6xx_cluster_registers, offset0)];
const _: [(); 36] = [(); core::mem::offset_of!(a6xx_cluster_registers, offset1)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_cluster_regs_info {
    pub cluster: *mut a6xx_cluster_registers, // offset=0
    pub ctxt_id: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for a6xx_cluster_regs_info {}
const _: [(); 16] = [(); core::mem::size_of::<a6xx_cluster_regs_info>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_cluster_regs_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_cluster_regs_info, cluster)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_cluster_regs_info, ctxt_id)];

// module-local | clang sizeof=19584 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_device {
    pub gmu: a6xx_gmu_device, // offset=0
    pub rgmu: a6xx_rgmu_device, // offset=4928
    pub adreno_dev: adreno_device, // offset=5024
}
unsafe impl Sync for a6xx_device {}
const _: [(); 19584] = [(); core::mem::size_of::<a6xx_device>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_device, gmu)];
const _: [(); 4928] = [(); core::mem::offset_of!(a6xx_device, rgmu)];
const _: [(); 5024] = [(); core::mem::offset_of!(a6xx_device, adreno_dev)];

// module-local | clang sizeof=4928 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_gmu_device {
    pub ver: __anon_rec_c22aa226c348, // offset=0
    pub irq: i32, // offset=20
    pub fw_image: *const firmware, // offset=24
    pub dump_mem: *mut kgsl_memdesc, // offset=32
    pub gmu_log: *mut kgsl_memdesc, // offset=40
    pub vrb: *mut kgsl_memdesc, // offset=48
    pub trace: kgsl_gmu_trace, // offset=56
    pub hfi: a6xx_hfi, // offset=72
    pub clks: *mut clk_bulk_data, // offset=1240
    pub num_clks: i32, // offset=1248
    pub idle_level: u32, // offset=1252
    pub freqs: [u32; 2], // offset=1256
    pub vlvls: [u32; 2], // offset=1264
    pub mailbox: kgsl_mailbox, // offset=1272
    pub preallocations: bool, // offset=1336
    _pad_0: [u8; 7],
    pub gmu_globals: [kgsl_memdesc; 16], // offset=1344
    pub global_entries: u32, // offset=4672
    _pad_1: [u8; 4],
    pub vma: *mut gmu_vma_entry, // offset=4680
    pub num_vmas: u32, // offset=4688
    pub log_wptr_retention: u32, // offset=4692
    pub cm3_fault: atomic_t, // offset=4696
    _pad_2: [u8; 4],
    pub itcm_shadow: *mut core::ffi::c_void, // offset=4704
    pub flags: u64, // offset=4712
    pub rscc_virt: *mut core::ffi::c_void, // offset=4720
    pub rdpm_cx_virt: *mut core::ffi::c_void, // offset=4728
    pub rdpm_mx_virt: *mut core::ffi::c_void, // offset=4736
    pub log_stream_enable: bool, // offset=4744
    _pad_3: [u8; 3],
    pub log_group_mask: u32, // offset=4748
    pub log_kobj: kobject, // offset=4752
    pub perf_ddr_bw: u32, // offset=4816
    pub num_oob_perfcntr: u32, // offset=4820
    pub pdc_cfg_base: *mut core::ffi::c_void, // offset=4824
    pub pdc_seq_base: *mut core::ffi::c_void, // offset=4832
    pub stats_enable: bool, // offset=4840
    _pad_4: [u8; 3],
    pub stats_mask: u32, // offset=4844
    pub stats_interval: u32, // offset=4848
    _pad_5: [u8; 4],
    pub stats_kobj: kobject, // offset=4856
    pub cur_freq: u32, // offset=4920
    _pad_6: [u8; 4],
}
unsafe impl Sync for a6xx_gmu_device {}
const _: [(); 4928] = [(); core::mem::size_of::<a6xx_gmu_device>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_gmu_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_gmu_device, ver)];
const _: [(); 20] = [(); core::mem::offset_of!(a6xx_gmu_device, irq)];
const _: [(); 24] = [(); core::mem::offset_of!(a6xx_gmu_device, fw_image)];
const _: [(); 32] = [(); core::mem::offset_of!(a6xx_gmu_device, dump_mem)];
const _: [(); 40] = [(); core::mem::offset_of!(a6xx_gmu_device, gmu_log)];
const _: [(); 48] = [(); core::mem::offset_of!(a6xx_gmu_device, vrb)];
const _: [(); 56] = [(); core::mem::offset_of!(a6xx_gmu_device, trace)];
const _: [(); 72] = [(); core::mem::offset_of!(a6xx_gmu_device, hfi)];
const _: [(); 1240] = [(); core::mem::offset_of!(a6xx_gmu_device, clks)];
const _: [(); 1248] = [(); core::mem::offset_of!(a6xx_gmu_device, num_clks)];
const _: [(); 1252] = [(); core::mem::offset_of!(a6xx_gmu_device, idle_level)];
const _: [(); 1256] = [(); core::mem::offset_of!(a6xx_gmu_device, freqs)];
const _: [(); 1264] = [(); core::mem::offset_of!(a6xx_gmu_device, vlvls)];
const _: [(); 1272] = [(); core::mem::offset_of!(a6xx_gmu_device, mailbox)];
const _: [(); 1336] = [(); core::mem::offset_of!(a6xx_gmu_device, preallocations)];
const _: [(); 1344] = [(); core::mem::offset_of!(a6xx_gmu_device, gmu_globals)];
const _: [(); 4672] = [(); core::mem::offset_of!(a6xx_gmu_device, global_entries)];
const _: [(); 4680] = [(); core::mem::offset_of!(a6xx_gmu_device, vma)];
const _: [(); 4688] = [(); core::mem::offset_of!(a6xx_gmu_device, num_vmas)];
const _: [(); 4692] = [(); core::mem::offset_of!(a6xx_gmu_device, log_wptr_retention)];
const _: [(); 4696] = [(); core::mem::offset_of!(a6xx_gmu_device, cm3_fault)];
const _: [(); 4704] = [(); core::mem::offset_of!(a6xx_gmu_device, itcm_shadow)];
const _: [(); 4712] = [(); core::mem::offset_of!(a6xx_gmu_device, flags)];
const _: [(); 4720] = [(); core::mem::offset_of!(a6xx_gmu_device, rscc_virt)];
const _: [(); 4728] = [(); core::mem::offset_of!(a6xx_gmu_device, rdpm_cx_virt)];
const _: [(); 4736] = [(); core::mem::offset_of!(a6xx_gmu_device, rdpm_mx_virt)];
const _: [(); 4744] = [(); core::mem::offset_of!(a6xx_gmu_device, log_stream_enable)];
const _: [(); 4748] = [(); core::mem::offset_of!(a6xx_gmu_device, log_group_mask)];
const _: [(); 4752] = [(); core::mem::offset_of!(a6xx_gmu_device, log_kobj)];
const _: [(); 4816] = [(); core::mem::offset_of!(a6xx_gmu_device, perf_ddr_bw)];
const _: [(); 4820] = [(); core::mem::offset_of!(a6xx_gmu_device, num_oob_perfcntr)];
const _: [(); 4824] = [(); core::mem::offset_of!(a6xx_gmu_device, pdc_cfg_base)];
const _: [(); 4832] = [(); core::mem::offset_of!(a6xx_gmu_device, pdc_seq_base)];
const _: [(); 4840] = [(); core::mem::offset_of!(a6xx_gmu_device, stats_enable)];
const _: [(); 4844] = [(); core::mem::offset_of!(a6xx_gmu_device, stats_mask)];
const _: [(); 4848] = [(); core::mem::offset_of!(a6xx_gmu_device, stats_interval)];
const _: [(); 4856] = [(); core::mem::offset_of!(a6xx_gmu_device, stats_kobj)];
const _: [(); 4920] = [(); core::mem::offset_of!(a6xx_gmu_device, cur_freq)];

// module-local | clang sizeof=328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_gpudev {
    pub base: adreno_gpudev, // offset=0
    pub hfi_probe: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=304
    pub hfi_remove: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=312
    pub handle_watchdog: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=320
}
unsafe impl Sync for a6xx_gpudev {}
const _: [(); 328] = [(); core::mem::size_of::<a6xx_gpudev>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_gpudev>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_gpudev, base)];
const _: [(); 304] = [(); core::mem::offset_of!(a6xx_gpudev, hfi_probe)];
const _: [(); 312] = [(); core::mem::offset_of!(a6xx_gpudev, hfi_remove)];
const _: [(); 320] = [(); core::mem::offset_of!(a6xx_gpudev, handle_watchdog)];

// module-local | clang sizeof=1168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_hfi {
    pub irq: i32, // offset=0
    pub seqnum: atomic_t, // offset=4
    pub hfi_mem: *mut kgsl_memdesc, // offset=8
    pub bw_table: hfi_bwtable_cmd, // offset=16
    pub acd_table: hfi_acd_table_cmd, // offset=656
    pub dcvs_table: hfi_dcvstable_cmd, // offset=932
}
unsafe impl Sync for a6xx_hfi {}
const _: [(); 1168] = [(); core::mem::size_of::<a6xx_hfi>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_hfi>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_hfi, irq)];
const _: [(); 4] = [(); core::mem::offset_of!(a6xx_hfi, seqnum)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_hfi, hfi_mem)];
const _: [(); 16] = [(); core::mem::offset_of!(a6xx_hfi, bw_table)];
const _: [(); 656] = [(); core::mem::offset_of!(a6xx_hfi, acd_table)];
const _: [(); 932] = [(); core::mem::offset_of!(a6xx_hfi, dcvs_table)];

// module-local | clang sizeof=21232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_hwsched_device {
    pub a6xx_dev: a6xx_device, // offset=0
    pub hwsched_hfi: a6xx_hwsched_hfi, // offset=19584
}
unsafe impl Sync for a6xx_hwsched_device {}
const _: [(); 21232] = [(); core::mem::size_of::<a6xx_hwsched_device>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_hwsched_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_hwsched_device, a6xx_dev)];
const _: [(); 19584] = [(); core::mem::offset_of!(a6xx_hwsched_device, hwsched_hfi)];

// module-local | clang sizeof=1648 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_hwsched_hfi {
    pub mem_alloc_table: [hfi_mem_alloc_entry; 32], // offset=0
    pub mem_alloc_entries: u32, // offset=1536
    pub irq_mask: u32, // offset=1540
    pub msglock: rwlock, // offset=1544
    pub msglist: list_head, // offset=1552
    pub f2h_task: *mut task_struct, // offset=1568
    pub f2h_wq: wait_queue_head, // offset=1576
    pub big_ib: *mut kgsl_memdesc, // offset=1600
    pub big_ib_recurring: *mut kgsl_memdesc, // offset=1608
    pub perfctr_scratch: *mut kgsl_memdesc, // offset=1616
    pub msgq_mutex: mutex, // offset=1624
}
unsafe impl Sync for a6xx_hwsched_hfi {}
const _: [(); 1648] = [(); core::mem::size_of::<a6xx_hwsched_hfi>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_hwsched_hfi>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, mem_alloc_table)];
const _: [(); 1536] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, mem_alloc_entries)];
const _: [(); 1540] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, irq_mask)];
const _: [(); 1544] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, msglock)];
const _: [(); 1552] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, msglist)];
const _: [(); 1568] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, f2h_task)];
const _: [(); 1576] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, f2h_wq)];
const _: [(); 1600] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, big_ib)];
const _: [(); 1608] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, big_ib_recurring)];
const _: [(); 1616] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, perfctr_scratch)];
const _: [(); 1624] = [(); core::mem::offset_of!(a6xx_hwsched_hfi, msgq_mutex)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_non_ctx_dbgahb_registers {
    pub regbase: u32, // offset=0
    pub statetype: u32, // offset=4
    pub regs: *const u32, // offset=8
    pub num_sets: u32, // offset=16
    pub offset: u32, // offset=20
}
unsafe impl Sync for a6xx_non_ctx_dbgahb_registers {}
const _: [(); 24] = [(); core::mem::size_of::<a6xx_non_ctx_dbgahb_registers>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_non_ctx_dbgahb_registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_non_ctx_dbgahb_registers, regbase)];
const _: [(); 4] = [(); core::mem::offset_of!(a6xx_non_ctx_dbgahb_registers, statetype)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_non_ctx_dbgahb_registers, regs)];
const _: [(); 16] = [(); core::mem::offset_of!(a6xx_non_ctx_dbgahb_registers, num_sets)];
const _: [(); 20] = [(); core::mem::offset_of!(a6xx_non_ctx_dbgahb_registers, offset)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_reglist_list {
    pub regs: *mut u32, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for a6xx_reglist_list {}
const _: [(); 16] = [(); core::mem::size_of::<a6xx_reglist_list>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_reglist_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_reglist_list, regs)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_reglist_list, count)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_rgmu_device {
    pub ver: u32, // offset=0
    _pad_0: [u8; 4],
    pub pdev: *mut platform_device, // offset=8
    pub rgmu_interrupt_num: u32, // offset=16
    pub oob_interrupt_num: u32, // offset=20
    pub fw_hostptr: *mut u32, // offset=24
    pub fw_size: u32, // offset=32
    _pad_1: [u8; 4],
    pub clks: *mut clk_bulk_data, // offset=40
    pub num_clks: i32, // offset=48
    _pad_2: [u8; 4],
    pub gpu_clk: *mut clk, // offset=56
    pub rgmu_clk: *mut clk, // offset=64
    pub idle_level: u32, // offset=72
    pub fault_count: u32, // offset=76
    pub flags: u64, // offset=80
    pub num_oob_perfcntr: u32, // offset=88
    _pad_3: [u8; 4],
}
unsafe impl Sync for a6xx_rgmu_device {}
const _: [(); 96] = [(); core::mem::size_of::<a6xx_rgmu_device>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_rgmu_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_rgmu_device, ver)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_rgmu_device, pdev)];
const _: [(); 16] = [(); core::mem::offset_of!(a6xx_rgmu_device, rgmu_interrupt_num)];
const _: [(); 20] = [(); core::mem::offset_of!(a6xx_rgmu_device, oob_interrupt_num)];
const _: [(); 24] = [(); core::mem::offset_of!(a6xx_rgmu_device, fw_hostptr)];
const _: [(); 32] = [(); core::mem::offset_of!(a6xx_rgmu_device, fw_size)];
const _: [(); 40] = [(); core::mem::offset_of!(a6xx_rgmu_device, clks)];
const _: [(); 48] = [(); core::mem::offset_of!(a6xx_rgmu_device, num_clks)];
const _: [(); 56] = [(); core::mem::offset_of!(a6xx_rgmu_device, gpu_clk)];
const _: [(); 64] = [(); core::mem::offset_of!(a6xx_rgmu_device, rgmu_clk)];
const _: [(); 72] = [(); core::mem::offset_of!(a6xx_rgmu_device, idle_level)];
const _: [(); 76] = [(); core::mem::offset_of!(a6xx_rgmu_device, fault_count)];
const _: [(); 80] = [(); core::mem::offset_of!(a6xx_rgmu_device, flags)];
const _: [(); 88] = [(); core::mem::offset_of!(a6xx_rgmu_device, num_oob_perfcntr)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_shader_block {
    pub statetype: u32, // offset=0
    pub sz: u32, // offset=4
    pub offset: u64, // offset=8
}
unsafe impl Sync for a6xx_shader_block {}
const _: [(); 16] = [(); core::mem::size_of::<a6xx_shader_block>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_shader_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_shader_block, statetype)];
const _: [(); 4] = [(); core::mem::offset_of!(a6xx_shader_block, sz)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_shader_block, offset)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct a6xx_shader_block_info {
    pub block: *mut a6xx_shader_block, // offset=0
    pub bank: u32, // offset=8
    _pad_0: [u8; 4],
    pub offset: u64, // offset=16
}
unsafe impl Sync for a6xx_shader_block_info {}
const _: [(); 24] = [(); core::mem::size_of::<a6xx_shader_block_info>()];
const _: [(); 8] = [(); core::mem::align_of::<a6xx_shader_block_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(a6xx_shader_block_info, block)];
const _: [(); 8] = [(); core::mem::offset_of!(a6xx_shader_block_info, bank)];
const _: [(); 16] = [(); core::mem::offset_of!(a6xx_shader_block_info, offset)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct address_space {
    pub host: *mut inode, // offset=0
    _pad_0: [u8; 144],
}
unsafe impl Sync for address_space {}
const _: [(); 152] = [(); core::mem::size_of::<address_space>()];
const _: [(); 8] = [(); core::mem::align_of::<address_space>()];
const _: [(); 0] = [(); core::mem::offset_of!(address_space, host)];

// module-local | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_a5xx_core {
    pub base: adreno_gpu_core, // offset=0
    pub gpmu_tsens: u32, // offset=88
    pub max_power: u32, // offset=92
    pub pm4fw_name: *const u8, // offset=96
    pub pfpfw_name: *const u8, // offset=104
    pub gpmufw_name: *const u8, // offset=112
    pub regfw_name: *const u8, // offset=120
    pub zap_name: *const u8, // offset=128
    pub hwcg: *const kgsl_regmap_list, // offset=136
    pub hwcg_count: u32, // offset=144
    _pad_0: [u8; 4],
    pub vbif: *const kgsl_regmap_list, // offset=152
    pub vbif_count: u32, // offset=160
    pub highest_bank_bit: u32, // offset=164
}
unsafe impl Sync for adreno_a5xx_core {}
const _: [(); 168] = [(); core::mem::size_of::<adreno_a5xx_core>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_a5xx_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_a5xx_core, base)];
const _: [(); 88] = [(); core::mem::offset_of!(adreno_a5xx_core, gpmu_tsens)];
const _: [(); 92] = [(); core::mem::offset_of!(adreno_a5xx_core, max_power)];
const _: [(); 96] = [(); core::mem::offset_of!(adreno_a5xx_core, pm4fw_name)];
const _: [(); 104] = [(); core::mem::offset_of!(adreno_a5xx_core, pfpfw_name)];
const _: [(); 112] = [(); core::mem::offset_of!(adreno_a5xx_core, gpmufw_name)];
const _: [(); 120] = [(); core::mem::offset_of!(adreno_a5xx_core, regfw_name)];
const _: [(); 128] = [(); core::mem::offset_of!(adreno_a5xx_core, zap_name)];
const _: [(); 136] = [(); core::mem::offset_of!(adreno_a5xx_core, hwcg)];
const _: [(); 144] = [(); core::mem::offset_of!(adreno_a5xx_core, hwcg_count)];
const _: [(); 152] = [(); core::mem::offset_of!(adreno_a5xx_core, vbif)];
const _: [(); 160] = [(); core::mem::offset_of!(adreno_a5xx_core, vbif_count)];
const _: [(); 164] = [(); core::mem::offset_of!(adreno_a5xx_core, highest_bank_bit)];

// module-local | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_a6xx_core {
    pub base: adreno_gpu_core, // offset=0
    pub gmu_major: u32, // offset=88
    pub gmu_minor: u32, // offset=92
    pub prim_fifo_threshold: u32, // offset=96
    _pad_0: [u8; 4],
    pub sqefw_name: *const u8, // offset=104
    pub gmufw_name: *const u8, // offset=112
    pub zap_name: *const u8, // offset=120
    pub hwcg: *const kgsl_regmap_list, // offset=128
    pub hwcg_count: u32, // offset=136
    _pad_1: [u8; 4],
    pub vbif: *const kgsl_regmap_list, // offset=144
    pub vbif_count: u32, // offset=152
    pub veto_fal10: bool, // offset=156
    pub pdc_in_aop: bool, // offset=157
    _pad_2: [u8; 2],
    pub hang_detect_cycles: u32, // offset=160
    _pad_3: [u8; 4],
    pub protected_regs: *const adreno_protected_regs, // offset=168
    pub disable_tseskip: bool, // offset=176
    pub gx_cpr_toggle: bool, // offset=177
    _pad_4: [u8; 2],
    pub highest_bank_bit: u32, // offset=180
    pub ctxt_record_size: u64, // offset=184
    pub gmu_hub_clk_freq: u64, // offset=192
}
unsafe impl Sync for adreno_a6xx_core {}
const _: [(); 200] = [(); core::mem::size_of::<adreno_a6xx_core>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_a6xx_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_a6xx_core, base)];
const _: [(); 88] = [(); core::mem::offset_of!(adreno_a6xx_core, gmu_major)];
const _: [(); 92] = [(); core::mem::offset_of!(adreno_a6xx_core, gmu_minor)];
const _: [(); 96] = [(); core::mem::offset_of!(adreno_a6xx_core, prim_fifo_threshold)];
const _: [(); 104] = [(); core::mem::offset_of!(adreno_a6xx_core, sqefw_name)];
const _: [(); 112] = [(); core::mem::offset_of!(adreno_a6xx_core, gmufw_name)];
const _: [(); 120] = [(); core::mem::offset_of!(adreno_a6xx_core, zap_name)];
const _: [(); 128] = [(); core::mem::offset_of!(adreno_a6xx_core, hwcg)];
const _: [(); 136] = [(); core::mem::offset_of!(adreno_a6xx_core, hwcg_count)];
const _: [(); 144] = [(); core::mem::offset_of!(adreno_a6xx_core, vbif)];
const _: [(); 152] = [(); core::mem::offset_of!(adreno_a6xx_core, vbif_count)];
const _: [(); 156] = [(); core::mem::offset_of!(adreno_a6xx_core, veto_fal10)];
const _: [(); 157] = [(); core::mem::offset_of!(adreno_a6xx_core, pdc_in_aop)];
const _: [(); 160] = [(); core::mem::offset_of!(adreno_a6xx_core, hang_detect_cycles)];
const _: [(); 168] = [(); core::mem::offset_of!(adreno_a6xx_core, protected_regs)];
const _: [(); 176] = [(); core::mem::offset_of!(adreno_a6xx_core, disable_tseskip)];
const _: [(); 177] = [(); core::mem::offset_of!(adreno_a6xx_core, gx_cpr_toggle)];
const _: [(); 180] = [(); core::mem::offset_of!(adreno_a6xx_core, highest_bank_bit)];
const _: [(); 184] = [(); core::mem::offset_of!(adreno_a6xx_core, ctxt_record_size)];
const _: [(); 192] = [(); core::mem::offset_of!(adreno_a6xx_core, gmu_hub_clk_freq)];

// module-local | clang sizeof=52 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_busy_data {
    pub gpu_busy: u32, // offset=0
    pub bif_ram_cycles: u32, // offset=4
    pub bif_ram_cycles_read_ch1: u32, // offset=8
    pub bif_ram_cycles_write_ch0: u32, // offset=12
    pub bif_ram_cycles_write_ch1: u32, // offset=16
    pub bif_starved_ram: u32, // offset=20
    pub bif_starved_ram_ch1: u32, // offset=24
    pub num_ifpc: u32, // offset=28
    pub throttle_cycles: [u32; 4], // offset=32
    pub bcl_throttle: u32, // offset=48
}
unsafe impl Sync for adreno_busy_data {}
const _: [(); 52] = [(); core::mem::size_of::<adreno_busy_data>()];
const _: [(); 4] = [(); core::mem::align_of::<adreno_busy_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_busy_data, gpu_busy)];
const _: [(); 4] = [(); core::mem::offset_of!(adreno_busy_data, bif_ram_cycles)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_busy_data, bif_ram_cycles_read_ch1)];
const _: [(); 12] = [(); core::mem::offset_of!(adreno_busy_data, bif_ram_cycles_write_ch0)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_busy_data, bif_ram_cycles_write_ch1)];
const _: [(); 20] = [(); core::mem::offset_of!(adreno_busy_data, bif_starved_ram)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_busy_data, bif_starved_ram_ch1)];
const _: [(); 28] = [(); core::mem::offset_of!(adreno_busy_data, num_ifpc)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_busy_data, throttle_cycles)];
const _: [(); 48] = [(); core::mem::offset_of!(adreno_busy_data, bcl_throttle)];

// module-local | clang sizeof=2080 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_context {
    pub base: kgsl_context, // offset=0
    pub timestamp: u32, // offset=368
    pub internal_timestamp: u32, // offset=372
    pub r#type: u32, // offset=376
    pub lock: spinlock, // offset=380
    pub drawqueue: [*mut kgsl_drawobj; 128], // offset=384
    pub drawqueue_head: u32, // offset=1408
    pub drawqueue_tail: u32, // offset=1412
    pub wq: wait_queue_head, // offset=1416
    pub waiting: wait_queue_head, // offset=1440
    pub timeout: wait_queue_head, // offset=1464
    pub queued: i32, // offset=1488
    pub fault_policy: u32, // offset=1492
    pub debug_root: *mut dentry, // offset=1496
    pub queued_timestamp: u32, // offset=1504
    _pad_0: [u8; 4],
    pub rb: *mut adreno_ringbuffer, // offset=1512
    pub submitted_timestamp: u32, // offset=1520
    _pad_1: [u8; 4],
    pub submit_retire_ticks: [u64; 7], // offset=1528
    pub ticks_index: i32, // offset=1584
    _pad_2: [u8; 4],
    pub active_node: list_head, // offset=1592
    pub active_time: u64, // offset=1608
    pub gmu_context_queue: kgsl_memdesc, // offset=1616
    pub gmu_hw_fence_queue: kgsl_memdesc, // offset=1824
    pub hw_fence_list: list_head, // offset=2032
    pub hw_fence_inflight_list: list_head, // offset=2048
    pub hw_fence_count: u32, // offset=2064
    pub syncobj_timestamp: u32, // offset=2068
    pub gmu_hw_fence_ready_ts: u32, // offset=2072
    _pad_3: [u8; 4],
}
unsafe impl Sync for adreno_context {}
const _: [(); 2080] = [(); core::mem::size_of::<adreno_context>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_context, base)];
const _: [(); 368] = [(); core::mem::offset_of!(adreno_context, timestamp)];
const _: [(); 372] = [(); core::mem::offset_of!(adreno_context, internal_timestamp)];
const _: [(); 376] = [(); core::mem::offset_of!(adreno_context, r#type)];
const _: [(); 380] = [(); core::mem::offset_of!(adreno_context, lock)];
const _: [(); 384] = [(); core::mem::offset_of!(adreno_context, drawqueue)];
const _: [(); 1408] = [(); core::mem::offset_of!(adreno_context, drawqueue_head)];
const _: [(); 1412] = [(); core::mem::offset_of!(adreno_context, drawqueue_tail)];
const _: [(); 1416] = [(); core::mem::offset_of!(adreno_context, wq)];
const _: [(); 1440] = [(); core::mem::offset_of!(adreno_context, waiting)];
const _: [(); 1464] = [(); core::mem::offset_of!(adreno_context, timeout)];
const _: [(); 1488] = [(); core::mem::offset_of!(adreno_context, queued)];
const _: [(); 1492] = [(); core::mem::offset_of!(adreno_context, fault_policy)];
const _: [(); 1496] = [(); core::mem::offset_of!(adreno_context, debug_root)];
const _: [(); 1504] = [(); core::mem::offset_of!(adreno_context, queued_timestamp)];
const _: [(); 1512] = [(); core::mem::offset_of!(adreno_context, rb)];
const _: [(); 1520] = [(); core::mem::offset_of!(adreno_context, submitted_timestamp)];
const _: [(); 1528] = [(); core::mem::offset_of!(adreno_context, submit_retire_ticks)];
const _: [(); 1584] = [(); core::mem::offset_of!(adreno_context, ticks_index)];
const _: [(); 1592] = [(); core::mem::offset_of!(adreno_context, active_node)];
const _: [(); 1608] = [(); core::mem::offset_of!(adreno_context, active_time)];
const _: [(); 1616] = [(); core::mem::offset_of!(adreno_context, gmu_context_queue)];
const _: [(); 1824] = [(); core::mem::offset_of!(adreno_context, gmu_hw_fence_queue)];
const _: [(); 2032] = [(); core::mem::offset_of!(adreno_context, hw_fence_list)];
const _: [(); 2048] = [(); core::mem::offset_of!(adreno_context, hw_fence_inflight_list)];
const _: [(); 2064] = [(); core::mem::offset_of!(adreno_context, hw_fence_count)];
const _: [(); 2068] = [(); core::mem::offset_of!(adreno_context, syncobj_timestamp)];
const _: [(); 2072] = [(); core::mem::offset_of!(adreno_context, gmu_hw_fence_ready_ts)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_critical_fixup {
    pub lo_offset: u32, // offset=0
    pub hi_offset: u32, // offset=4
    pub buffer: i32, // offset=8
    _pad_0: [u8; 4],
    pub mem_offset: u64, // offset=16
}
unsafe impl Sync for adreno_critical_fixup {}
const _: [(); 24] = [(); core::mem::size_of::<adreno_critical_fixup>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_critical_fixup>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_critical_fixup, lo_offset)];
const _: [(); 4] = [(); core::mem::offset_of!(adreno_critical_fixup, hi_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_critical_fixup, buffer)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_critical_fixup, mem_offset)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_debugbus_block {
    pub block_id: u32, // offset=0
    pub dwords: u32, // offset=4
}
unsafe impl Sync for adreno_debugbus_block {}
const _: [(); 8] = [(); core::mem::size_of::<adreno_debugbus_block>()];
const _: [(); 4] = [(); core::mem::align_of::<adreno_debugbus_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_debugbus_block, block_id)];
const _: [(); 4] = [(); core::mem::offset_of!(adreno_debugbus_block, dwords)];

// module-local | clang sizeof=14560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_device {
    pub dev: kgsl_device, // offset=0
    pub r#priv: u64, // offset=6664
    pub chipid: u32, // offset=6672
    _pad_0: [u8; 4],
    pub uche_gmem_base: u64, // offset=6680
    pub gpucore: *const adreno_gpu_core, // offset=6688
    pub fw: [adreno_firmware; 2], // offset=6696
    pub gpmu_cmds_size: u64, // offset=6760
    pub gpmu_cmds: *mut u32, // offset=6768
    pub ringbuffers: [adreno_ringbuffer; 4], // offset=6776
    pub num_ringbuffers: i32, // offset=12056
    _pad_1: [u8; 4],
    pub cur_rb: *mut adreno_ringbuffer, // offset=12064
    pub next_rb: *mut adreno_ringbuffer, // offset=12072
    pub prev_rb: *mut adreno_ringbuffer, // offset=12080
    pub ft_policy: u64, // offset=12088
    pub long_ib_detect: bool, // offset=12096
    pub cooperative_reset: bool, // offset=12097
    _pad_2: [u8; 6],
    pub profile: adreno_profile, // offset=12104
    pub dispatcher: adreno_dispatcher, // offset=12184
    pub pwron_fixup: *mut kgsl_memdesc, // offset=12656
    pub pwron_fixup_dwords: u32, // offset=12664
    _pad_3: [u8; 4],
    pub input_work: work_struct, // offset=12672
    pub busy_data: adreno_busy_data, // offset=12704
    pub ram_cycles_lo: u32, // offset=12756
    pub ram_cycles_lo_ch1_read: u32, // offset=12760
    pub ram_cycles_lo_ch0_write: u32, // offset=12764
    pub ram_cycles_lo_ch1_write: u32, // offset=12768
    pub starved_ram_lo: u32, // offset=12772
    pub starved_ram_lo_ch1: u32, // offset=12776
    pub halt: atomic_t, // offset=12780
    pub pending_irq_refcnt: atomic_t, // offset=12784
    _pad_4: [u8; 4],
    pub ctx_d_debugfs: *mut dentry, // offset=12792
    pub lm_enabled: bool, // offset=12800
    pub acd_enabled: bool, // offset=12801
    pub hwcg_enabled: bool, // offset=12802
    pub throttling_enabled: bool, // offset=12803
    pub sptp_pc_enabled: bool, // offset=12804
    pub bcl_enabled: bool, // offset=12805
    pub clx_enabled: bool, // offset=12806
    pub lpac_enabled: bool, // offset=12807
    pub dms_enabled: bool, // offset=12808
    pub warmboot_enabled: bool, // offset=12809
    pub preempt_override: bool, // offset=12810
    _pad_5: [u8; 5],
    pub profile_buffer: *mut kgsl_memdesc, // offset=12816
    pub profile_index: u32, // offset=12824
    _pad_6: [u8; 4],
    pub pwrup_reglist: *mut kgsl_memdesc, // offset=12832
    pub lm_sequence: *mut u32, // offset=12840
    pub lm_size: u32, // offset=12848
    _pad_7: [u8; 4],
    pub preempt: adreno_preemption, // offset=12856
    pub gpmu_work: work_struct, // offset=12968
    pub lm_leakage: u32, // offset=13000
    pub lm_limit: u32, // offset=13004
    pub lm_threshold_count: u32, // offset=13008
    pub lm_threshold_cross: u32, // offset=13012
    pub ifpc_count: u32, // offset=13016
    pub highest_bank_bit: u32, // offset=13020
    pub quirks: u32, // offset=13024
    pub gpmu_throttle_counters: [u32; 4], // offset=13028
    _pad_8: [u8; 4],
    pub irq_storm_work: work_struct, // offset=13048
    pub active_list: list_head, // offset=13080
    pub active_list_lock: spinlock, // offset=13096
    _pad_9: [u8; 4],
    pub gpu_llc_slice: *mut core::ffi::c_void, // offset=13104
    pub gpu_llc_slice_enable: bool, // offset=13112
    _pad_10: [u8; 7],
    pub gpuhtw_llc_slice: *mut core::ffi::c_void, // offset=13120
    pub gpuhtw_llc_slice_enable: bool, // offset=13128
    _pad_11: [u8; 3],
    pub zap_loaded: u32, // offset=13132
    pub critpkts: *mut kgsl_memdesc, // offset=13136
    pub critpkts_secure: *mut kgsl_memdesc, // offset=13144
    pub irq_mask: u32, // offset=13152
    _pad_12: [u8; 4],
    pub dispatch_ops: *const adreno_dispatch_ops, // offset=13160
    pub hwsched: adreno_hwsched, // offset=13168
    pub perfcounter: bool, // offset=14056
    _pad_13: [u8; 7],
    pub gmu_hub_clk_freq: u64, // offset=14064
    pub patch_reglist: bool, // offset=14072
    _pad_14: [u8; 3],
    pub uche_client_pf: u32, // offset=14076
    pub bcl_data: u32, // offset=14080
    _pad_15: [u8; 4],
    pub bcl_debugfs_dir: *mut dentry, // offset=14088
    pub bcl_throttle_time_us: u32, // offset=14096
    _pad_16: [u8; 4],
    pub preemption_debugfs_dir: *mut dentry, // offset=14104
    pub hwsched_enabled: bool, // offset=14112
    pub fastblend_enabled: bool, // offset=14113
    pub raytracing_enabled: bool, // offset=14114
    _pad_17: [u8; 1],
    pub feature_fuse: u32, // offset=14116
    pub gmu_ab: bool, // offset=14120
    _pad_18: [u8; 3],
    pub ifpc_hyst: u32, // offset=14124
    pub ifpc_hyst_floor: u32, // offset=14128
    pub no_restore_count: u32, // offset=14132
    pub ahb_timeout_val: u32, // offset=14136
    pub fault_counts: [u32; 8], // offset=14140
    pub fault_procs: [adreno_fault_proc; 10], // offset=14172
    pub fault_stats_lock: rwlock, // offset=14372
    _pad_19: [u8; 4],
    pub fault_recovery_mutex: mutex, // offset=14384
    pub pm_nb: notifier_block, // offset=14408
    pub suspend_recovery_gate: completion, // offset=14432
    pub scheduler_worker: *mut kthread_worker, // offset=14464
    pub scheduler_work: kthread_work, // offset=14472
    pub scheduler_fault: atomic_t, // offset=14512
    _pad_20: [u8; 4],
    pub dcvs_tuning_mutex: mutex, // offset=14520
    pub dcvs_tuning_mingap_lvl: u32, // offset=14544
    pub dcvs_tuning_penalty_lvl: u32, // offset=14548
    pub dcvs_tuning_numbusy_lvl: u32, // offset=14552
    _pad_21: [u8; 4],
}
unsafe impl Sync for adreno_device {}
const _: [(); 14560] = [(); core::mem::size_of::<adreno_device>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_device, dev)];
const _: [(); 6664] = [(); core::mem::offset_of!(adreno_device, r#priv)];
const _: [(); 6672] = [(); core::mem::offset_of!(adreno_device, chipid)];
const _: [(); 6680] = [(); core::mem::offset_of!(adreno_device, uche_gmem_base)];
const _: [(); 6688] = [(); core::mem::offset_of!(adreno_device, gpucore)];
const _: [(); 6696] = [(); core::mem::offset_of!(adreno_device, fw)];
const _: [(); 6760] = [(); core::mem::offset_of!(adreno_device, gpmu_cmds_size)];
const _: [(); 6768] = [(); core::mem::offset_of!(adreno_device, gpmu_cmds)];
const _: [(); 6776] = [(); core::mem::offset_of!(adreno_device, ringbuffers)];
const _: [(); 12056] = [(); core::mem::offset_of!(adreno_device, num_ringbuffers)];
const _: [(); 12064] = [(); core::mem::offset_of!(adreno_device, cur_rb)];
const _: [(); 12072] = [(); core::mem::offset_of!(adreno_device, next_rb)];
const _: [(); 12080] = [(); core::mem::offset_of!(adreno_device, prev_rb)];
const _: [(); 12088] = [(); core::mem::offset_of!(adreno_device, ft_policy)];
const _: [(); 12096] = [(); core::mem::offset_of!(adreno_device, long_ib_detect)];
const _: [(); 12097] = [(); core::mem::offset_of!(adreno_device, cooperative_reset)];
const _: [(); 12104] = [(); core::mem::offset_of!(adreno_device, profile)];
const _: [(); 12184] = [(); core::mem::offset_of!(adreno_device, dispatcher)];
const _: [(); 12656] = [(); core::mem::offset_of!(adreno_device, pwron_fixup)];
const _: [(); 12664] = [(); core::mem::offset_of!(adreno_device, pwron_fixup_dwords)];
const _: [(); 12672] = [(); core::mem::offset_of!(adreno_device, input_work)];
const _: [(); 12704] = [(); core::mem::offset_of!(adreno_device, busy_data)];
const _: [(); 12756] = [(); core::mem::offset_of!(adreno_device, ram_cycles_lo)];
const _: [(); 12760] = [(); core::mem::offset_of!(adreno_device, ram_cycles_lo_ch1_read)];
const _: [(); 12764] = [(); core::mem::offset_of!(adreno_device, ram_cycles_lo_ch0_write)];
const _: [(); 12768] = [(); core::mem::offset_of!(adreno_device, ram_cycles_lo_ch1_write)];
const _: [(); 12772] = [(); core::mem::offset_of!(adreno_device, starved_ram_lo)];
const _: [(); 12776] = [(); core::mem::offset_of!(adreno_device, starved_ram_lo_ch1)];
const _: [(); 12780] = [(); core::mem::offset_of!(adreno_device, halt)];
const _: [(); 12784] = [(); core::mem::offset_of!(adreno_device, pending_irq_refcnt)];
const _: [(); 12792] = [(); core::mem::offset_of!(adreno_device, ctx_d_debugfs)];
const _: [(); 12800] = [(); core::mem::offset_of!(adreno_device, lm_enabled)];
const _: [(); 12801] = [(); core::mem::offset_of!(adreno_device, acd_enabled)];
const _: [(); 12802] = [(); core::mem::offset_of!(adreno_device, hwcg_enabled)];
const _: [(); 12803] = [(); core::mem::offset_of!(adreno_device, throttling_enabled)];
const _: [(); 12804] = [(); core::mem::offset_of!(adreno_device, sptp_pc_enabled)];
const _: [(); 12805] = [(); core::mem::offset_of!(adreno_device, bcl_enabled)];
const _: [(); 12806] = [(); core::mem::offset_of!(adreno_device, clx_enabled)];
const _: [(); 12807] = [(); core::mem::offset_of!(adreno_device, lpac_enabled)];
const _: [(); 12808] = [(); core::mem::offset_of!(adreno_device, dms_enabled)];
const _: [(); 12809] = [(); core::mem::offset_of!(adreno_device, warmboot_enabled)];
const _: [(); 12810] = [(); core::mem::offset_of!(adreno_device, preempt_override)];
const _: [(); 12816] = [(); core::mem::offset_of!(adreno_device, profile_buffer)];
const _: [(); 12824] = [(); core::mem::offset_of!(adreno_device, profile_index)];
const _: [(); 12832] = [(); core::mem::offset_of!(adreno_device, pwrup_reglist)];
const _: [(); 12840] = [(); core::mem::offset_of!(adreno_device, lm_sequence)];
const _: [(); 12848] = [(); core::mem::offset_of!(adreno_device, lm_size)];
const _: [(); 12856] = [(); core::mem::offset_of!(adreno_device, preempt)];
const _: [(); 12968] = [(); core::mem::offset_of!(adreno_device, gpmu_work)];
const _: [(); 13000] = [(); core::mem::offset_of!(adreno_device, lm_leakage)];
const _: [(); 13004] = [(); core::mem::offset_of!(adreno_device, lm_limit)];
const _: [(); 13008] = [(); core::mem::offset_of!(adreno_device, lm_threshold_count)];
const _: [(); 13012] = [(); core::mem::offset_of!(adreno_device, lm_threshold_cross)];
const _: [(); 13016] = [(); core::mem::offset_of!(adreno_device, ifpc_count)];
const _: [(); 13020] = [(); core::mem::offset_of!(adreno_device, highest_bank_bit)];
const _: [(); 13024] = [(); core::mem::offset_of!(adreno_device, quirks)];
const _: [(); 13028] = [(); core::mem::offset_of!(adreno_device, gpmu_throttle_counters)];
const _: [(); 13048] = [(); core::mem::offset_of!(adreno_device, irq_storm_work)];
const _: [(); 13080] = [(); core::mem::offset_of!(adreno_device, active_list)];
const _: [(); 13096] = [(); core::mem::offset_of!(adreno_device, active_list_lock)];
const _: [(); 13104] = [(); core::mem::offset_of!(adreno_device, gpu_llc_slice)];
const _: [(); 13112] = [(); core::mem::offset_of!(adreno_device, gpu_llc_slice_enable)];
const _: [(); 13120] = [(); core::mem::offset_of!(adreno_device, gpuhtw_llc_slice)];
const _: [(); 13128] = [(); core::mem::offset_of!(adreno_device, gpuhtw_llc_slice_enable)];
const _: [(); 13132] = [(); core::mem::offset_of!(adreno_device, zap_loaded)];
const _: [(); 13136] = [(); core::mem::offset_of!(adreno_device, critpkts)];
const _: [(); 13144] = [(); core::mem::offset_of!(adreno_device, critpkts_secure)];
const _: [(); 13152] = [(); core::mem::offset_of!(adreno_device, irq_mask)];
const _: [(); 13160] = [(); core::mem::offset_of!(adreno_device, dispatch_ops)];
const _: [(); 13168] = [(); core::mem::offset_of!(adreno_device, hwsched)];
const _: [(); 14056] = [(); core::mem::offset_of!(adreno_device, perfcounter)];
const _: [(); 14064] = [(); core::mem::offset_of!(adreno_device, gmu_hub_clk_freq)];
const _: [(); 14072] = [(); core::mem::offset_of!(adreno_device, patch_reglist)];
const _: [(); 14076] = [(); core::mem::offset_of!(adreno_device, uche_client_pf)];
const _: [(); 14080] = [(); core::mem::offset_of!(adreno_device, bcl_data)];
const _: [(); 14088] = [(); core::mem::offset_of!(adreno_device, bcl_debugfs_dir)];
const _: [(); 14096] = [(); core::mem::offset_of!(adreno_device, bcl_throttle_time_us)];
const _: [(); 14104] = [(); core::mem::offset_of!(adreno_device, preemption_debugfs_dir)];
const _: [(); 14112] = [(); core::mem::offset_of!(adreno_device, hwsched_enabled)];
const _: [(); 14113] = [(); core::mem::offset_of!(adreno_device, fastblend_enabled)];
const _: [(); 14114] = [(); core::mem::offset_of!(adreno_device, raytracing_enabled)];
const _: [(); 14116] = [(); core::mem::offset_of!(adreno_device, feature_fuse)];
const _: [(); 14120] = [(); core::mem::offset_of!(adreno_device, gmu_ab)];
const _: [(); 14124] = [(); core::mem::offset_of!(adreno_device, ifpc_hyst)];
const _: [(); 14128] = [(); core::mem::offset_of!(adreno_device, ifpc_hyst_floor)];
const _: [(); 14132] = [(); core::mem::offset_of!(adreno_device, no_restore_count)];
const _: [(); 14136] = [(); core::mem::offset_of!(adreno_device, ahb_timeout_val)];
const _: [(); 14140] = [(); core::mem::offset_of!(adreno_device, fault_counts)];
const _: [(); 14172] = [(); core::mem::offset_of!(adreno_device, fault_procs)];
const _: [(); 14372] = [(); core::mem::offset_of!(adreno_device, fault_stats_lock)];
const _: [(); 14384] = [(); core::mem::offset_of!(adreno_device, fault_recovery_mutex)];
const _: [(); 14408] = [(); core::mem::offset_of!(adreno_device, pm_nb)];
const _: [(); 14432] = [(); core::mem::offset_of!(adreno_device, suspend_recovery_gate)];
const _: [(); 14464] = [(); core::mem::offset_of!(adreno_device, scheduler_worker)];
const _: [(); 14472] = [(); core::mem::offset_of!(adreno_device, scheduler_work)];
const _: [(); 14512] = [(); core::mem::offset_of!(adreno_device, scheduler_fault)];
const _: [(); 14520] = [(); core::mem::offset_of!(adreno_device, dcvs_tuning_mutex)];
const _: [(); 14544] = [(); core::mem::offset_of!(adreno_device, dcvs_tuning_mingap_lvl)];
const _: [(); 14548] = [(); core::mem::offset_of!(adreno_device, dcvs_tuning_penalty_lvl)];
const _: [(); 14552] = [(); core::mem::offset_of!(adreno_device, dcvs_tuning_numbusy_lvl)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_device_private {
    pub dev_priv: kgsl_device_private, // offset=0
    pub perfcounter_list: list_head, // offset=16
}
unsafe impl Sync for adreno_device_private {}
const _: [(); 32] = [(); core::mem::size_of::<adreno_device_private>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_device_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_device_private, dev_priv)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_device_private, perfcounter_list)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_dispatch_job {
    pub node: llist_node, // offset=0
    pub drawctxt: *mut adreno_context, // offset=8
}
unsafe impl Sync for adreno_dispatch_job {}
const _: [(); 16] = [(); core::mem::size_of::<adreno_dispatch_job>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_dispatch_job>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_dispatch_job, node)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_dispatch_job, drawctxt)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_dispatch_ops {
    pub close: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=0
    pub queue_cmds: Option<unsafe extern "C" fn(*mut kgsl_device_private, *mut kgsl_context, *mut *mut kgsl_drawobj, u32, *mut u32) -> i32>, // offset=8
    pub queue_context: Option<unsafe extern "C" fn(*mut adreno_device, *mut adreno_context)>, // offset=16
    pub setup_context: Option<unsafe extern "C" fn(*mut adreno_device, *mut adreno_context)>, // offset=24
    pub create_hw_fence: Option<unsafe extern "C" fn(*mut adreno_device, *mut kgsl_sync_fence)>, // offset=32
}
unsafe impl Sync for adreno_dispatch_ops {}
const _: [(); 40] = [(); core::mem::size_of::<adreno_dispatch_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_dispatch_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_dispatch_ops, close)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_dispatch_ops, queue_cmds)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_dispatch_ops, queue_context)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_dispatch_ops, setup_context)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_dispatch_ops, create_hw_fence)];

// module-local | clang sizeof=472 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_dispatcher {
    pub mutex: mutex, // offset=0
    pub r#priv: u64, // offset=24
    pub timer: timer_list, // offset=32
    pub fault_timer: timer_list, // offset=72
    pub inflight: u32, // offset=112
    _pad_0: [u8; 4],
    pub jobs: [llist_head; 16], // offset=120
    pub requeue: [llist_head; 16], // offset=248
    pub kobj: kobject, // offset=376
    pub idle_gate: completion, // offset=440
}
unsafe impl Sync for adreno_dispatcher {}
const _: [(); 472] = [(); core::mem::size_of::<adreno_dispatcher>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_dispatcher>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_dispatcher, mutex)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_dispatcher, r#priv)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_dispatcher, timer)];
const _: [(); 72] = [(); core::mem::offset_of!(adreno_dispatcher, fault_timer)];
const _: [(); 112] = [(); core::mem::offset_of!(adreno_dispatcher, inflight)];
const _: [(); 120] = [(); core::mem::offset_of!(adreno_dispatcher, jobs)];
const _: [(); 248] = [(); core::mem::offset_of!(adreno_dispatcher, requeue)];
const _: [(); 376] = [(); core::mem::offset_of!(adreno_dispatcher, kobj)];
const _: [(); 440] = [(); core::mem::offset_of!(adreno_dispatcher, idle_gate)];

// module-local | clang sizeof=1048 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_dispatcher_drawqueue {
    pub cmd_q: [*mut kgsl_drawobj_cmd; 128], // offset=0
    pub inflight: u32, // offset=1024
    pub head: u32, // offset=1028
    pub tail: u32, // offset=1032
    pub active_context_count: i32, // offset=1036
    pub expires: u64, // offset=1040
}
unsafe impl Sync for adreno_dispatcher_drawqueue {}
const _: [(); 1048] = [(); core::mem::size_of::<adreno_dispatcher_drawqueue>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_dispatcher_drawqueue>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_dispatcher_drawqueue, cmd_q)];
const _: [(); 1024] = [(); core::mem::offset_of!(adreno_dispatcher_drawqueue, inflight)];
const _: [(); 1028] = [(); core::mem::offset_of!(adreno_dispatcher_drawqueue, head)];
const _: [(); 1032] = [(); core::mem::offset_of!(adreno_dispatcher_drawqueue, tail)];
const _: [(); 1036] = [(); core::mem::offset_of!(adreno_dispatcher_drawqueue, active_context_count)];
const _: [(); 1040] = [(); core::mem::offset_of!(adreno_dispatcher_drawqueue, expires)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_drawobj_profile_entry {
    pub started: u64, // offset=0
    pub retired: u64, // offset=8
    pub ctx_start: u64, // offset=16
    pub ctx_end: u64, // offset=24
}
unsafe impl Sync for adreno_drawobj_profile_entry {}
const _: [(); 32] = [(); core::mem::size_of::<adreno_drawobj_profile_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_drawobj_profile_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_drawobj_profile_entry, started)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_drawobj_profile_entry, retired)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_drawobj_profile_entry, ctx_start)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_drawobj_profile_entry, ctx_end)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_fault_proc {
    pub comm: [u8; 16], // offset=0
    pub fault_count: u32, // offset=16
}
unsafe impl Sync for adreno_fault_proc {}
const _: [(); 20] = [(); core::mem::size_of::<adreno_fault_proc>()];
const _: [(); 4] = [(); core::mem::align_of::<adreno_fault_proc>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_fault_proc, comm)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_fault_proc, fault_count)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_firmware {
    pub fwvirt: *mut u32, // offset=0
    pub size: u64, // offset=8
    pub version: u32, // offset=16
    _pad_0: [u8; 4],
    pub memdesc: *mut kgsl_memdesc, // offset=24
}
unsafe impl Sync for adreno_firmware {}
const _: [(); 32] = [(); core::mem::size_of::<adreno_firmware>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_firmware>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_firmware, fwvirt)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_firmware, size)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_firmware, version)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_firmware, memdesc)];

// module-local | clang sizeof=264 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_gen7_core {
    pub base: adreno_gpu_core, // offset=0
    pub gmu_fw_version: u32, // offset=88
    _pad_0: [u8; 4],
    pub sqefw_name: *const u8, // offset=96
    pub aqefw_name: *const u8, // offset=104
    pub gmufw_name: *const u8, // offset=112
    pub gmufw_bak_name: *const u8, // offset=120
    pub zap_name: *const u8, // offset=128
    pub hwcg: *const kgsl_regmap_list, // offset=136
    pub hwcg_count: u32, // offset=144
    _pad_1: [u8; 4],
    pub ao_hwcg: *const kgsl_regmap_list, // offset=152
    pub ao_hwcg_count: u32, // offset=160
    _pad_2: [u8; 4],
    pub gbif: *const kgsl_regmap_list, // offset=168
    pub gbif_count: u32, // offset=176
    pub hang_detect_cycles: u32, // offset=180
    pub protected_regs: *const gen7_protected_regs, // offset=184
    pub ctxt_record_size: u64, // offset=192
    pub highest_bank_bit: u32, // offset=200
    _pad_3: [u8; 4],
    pub gen7_snapshot_block_list: *const gen7_snapshot_block_list, // offset=208
    pub gmu_hub_clk_freq: u64, // offset=216
    pub bcl_data: u32, // offset=224
    pub preempt_level: u32, // offset=228
    pub qos_value: *const u32, // offset=232
    pub acv_perfmode_ddr_freq: u32, // offset=240
    pub acv_perfmode_vote: u32, // offset=244
    pub rt_bus_hint: u32, // offset=248
    pub fast_bus_hint: bool, // offset=252
    _pad_4: [u8; 3],
    pub noc_timeout_us: u32, // offset=256
    _pad_5: [u8; 4],
}
unsafe impl Sync for adreno_gen7_core {}
const _: [(); 264] = [(); core::mem::size_of::<adreno_gen7_core>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_gen7_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_gen7_core, base)];
const _: [(); 88] = [(); core::mem::offset_of!(adreno_gen7_core, gmu_fw_version)];
const _: [(); 96] = [(); core::mem::offset_of!(adreno_gen7_core, sqefw_name)];
const _: [(); 104] = [(); core::mem::offset_of!(adreno_gen7_core, aqefw_name)];
const _: [(); 112] = [(); core::mem::offset_of!(adreno_gen7_core, gmufw_name)];
const _: [(); 120] = [(); core::mem::offset_of!(adreno_gen7_core, gmufw_bak_name)];
const _: [(); 128] = [(); core::mem::offset_of!(adreno_gen7_core, zap_name)];
const _: [(); 136] = [(); core::mem::offset_of!(adreno_gen7_core, hwcg)];
const _: [(); 144] = [(); core::mem::offset_of!(adreno_gen7_core, hwcg_count)];
const _: [(); 152] = [(); core::mem::offset_of!(adreno_gen7_core, ao_hwcg)];
const _: [(); 160] = [(); core::mem::offset_of!(adreno_gen7_core, ao_hwcg_count)];
const _: [(); 168] = [(); core::mem::offset_of!(adreno_gen7_core, gbif)];
const _: [(); 176] = [(); core::mem::offset_of!(adreno_gen7_core, gbif_count)];
const _: [(); 180] = [(); core::mem::offset_of!(adreno_gen7_core, hang_detect_cycles)];
const _: [(); 184] = [(); core::mem::offset_of!(adreno_gen7_core, protected_regs)];
const _: [(); 192] = [(); core::mem::offset_of!(adreno_gen7_core, ctxt_record_size)];
const _: [(); 200] = [(); core::mem::offset_of!(adreno_gen7_core, highest_bank_bit)];
const _: [(); 208] = [(); core::mem::offset_of!(adreno_gen7_core, gen7_snapshot_block_list)];
const _: [(); 216] = [(); core::mem::offset_of!(adreno_gen7_core, gmu_hub_clk_freq)];
const _: [(); 224] = [(); core::mem::offset_of!(adreno_gen7_core, bcl_data)];
const _: [(); 228] = [(); core::mem::offset_of!(adreno_gen7_core, preempt_level)];
const _: [(); 232] = [(); core::mem::offset_of!(adreno_gen7_core, qos_value)];
const _: [(); 240] = [(); core::mem::offset_of!(adreno_gen7_core, acv_perfmode_ddr_freq)];
const _: [(); 244] = [(); core::mem::offset_of!(adreno_gen7_core, acv_perfmode_vote)];
const _: [(); 248] = [(); core::mem::offset_of!(adreno_gen7_core, rt_bus_hint)];
const _: [(); 252] = [(); core::mem::offset_of!(adreno_gen7_core, fast_bus_hint)];
const _: [(); 256] = [(); core::mem::offset_of!(adreno_gen7_core, noc_timeout_us)];

// module-local | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_gen8_core {
    pub base: adreno_gpu_core, // offset=0
    pub gmu_fw_version: u32, // offset=88
    _pad_0: [u8; 4],
    pub sqefw_name: *const u8, // offset=96
    pub aqefw_name: *const u8, // offset=104
    pub gmufw_name: *const u8, // offset=112
    pub zap_name: *const u8, // offset=120
    pub ao_hwcg: *const kgsl_regmap_list, // offset=128
    pub ao_hwcg_count: u32, // offset=136
    _pad_1: [u8; 4],
    pub gbif: *const kgsl_regmap_list, // offset=144
    pub gbif_count: u32, // offset=152
    pub hang_detect_cycles: u32, // offset=156
    pub protected_regs: *const gen8_protected_regs, // offset=160
    pub nonctxt_regs: *const gen8_nonctxt_regs, // offset=168
    pub ctxt_record_size: u64, // offset=176
    pub highest_bank_bit: u32, // offset=184
    _pad_2: [u8; 4],
    pub gen8_snapshot_block_list: *const gen8_snapshot_block_list, // offset=192
    pub gmu_hub_clk_freq: u64, // offset=200
    pub bcl_data: u32, // offset=208
    pub preempt_level: u32, // offset=212
    pub qos_value: *const u32, // offset=216
    pub acv_perfmode_ddr_freq: u32, // offset=224
    pub rt_bus_hint: u32, // offset=228
    pub fast_bus_hint: bool, // offset=232
    _pad_3: [u8; 3],
    pub noc_timeout_us: u32, // offset=236
    pub cl_no_ft_timeout_ms: u32, // offset=240
    _pad_4: [u8; 4],
    pub therm_profile: *const hfi_therm_profile_ctrl, // offset=248
}
unsafe impl Sync for adreno_gen8_core {}
const _: [(); 256] = [(); core::mem::size_of::<adreno_gen8_core>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_gen8_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_gen8_core, base)];
const _: [(); 88] = [(); core::mem::offset_of!(adreno_gen8_core, gmu_fw_version)];
const _: [(); 96] = [(); core::mem::offset_of!(adreno_gen8_core, sqefw_name)];
const _: [(); 104] = [(); core::mem::offset_of!(adreno_gen8_core, aqefw_name)];
const _: [(); 112] = [(); core::mem::offset_of!(adreno_gen8_core, gmufw_name)];
const _: [(); 120] = [(); core::mem::offset_of!(adreno_gen8_core, zap_name)];
const _: [(); 128] = [(); core::mem::offset_of!(adreno_gen8_core, ao_hwcg)];
const _: [(); 136] = [(); core::mem::offset_of!(adreno_gen8_core, ao_hwcg_count)];
const _: [(); 144] = [(); core::mem::offset_of!(adreno_gen8_core, gbif)];
const _: [(); 152] = [(); core::mem::offset_of!(adreno_gen8_core, gbif_count)];
const _: [(); 156] = [(); core::mem::offset_of!(adreno_gen8_core, hang_detect_cycles)];
const _: [(); 160] = [(); core::mem::offset_of!(adreno_gen8_core, protected_regs)];
const _: [(); 168] = [(); core::mem::offset_of!(adreno_gen8_core, nonctxt_regs)];
const _: [(); 176] = [(); core::mem::offset_of!(adreno_gen8_core, ctxt_record_size)];
const _: [(); 184] = [(); core::mem::offset_of!(adreno_gen8_core, highest_bank_bit)];
const _: [(); 192] = [(); core::mem::offset_of!(adreno_gen8_core, gen8_snapshot_block_list)];
const _: [(); 200] = [(); core::mem::offset_of!(adreno_gen8_core, gmu_hub_clk_freq)];
const _: [(); 208] = [(); core::mem::offset_of!(adreno_gen8_core, bcl_data)];
const _: [(); 212] = [(); core::mem::offset_of!(adreno_gen8_core, preempt_level)];
const _: [(); 216] = [(); core::mem::offset_of!(adreno_gen8_core, qos_value)];
const _: [(); 224] = [(); core::mem::offset_of!(adreno_gen8_core, acv_perfmode_ddr_freq)];
const _: [(); 228] = [(); core::mem::offset_of!(adreno_gen8_core, rt_bus_hint)];
const _: [(); 232] = [(); core::mem::offset_of!(adreno_gen8_core, fast_bus_hint)];
const _: [(); 236] = [(); core::mem::offset_of!(adreno_gen8_core, noc_timeout_us)];
const _: [(); 240] = [(); core::mem::offset_of!(adreno_gen8_core, cl_no_ft_timeout_ms)];
const _: [(); 248] = [(); core::mem::offset_of!(adreno_gen8_core, therm_profile)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_gpu_core {
    pub gpurev: u32, // offset=0
    pub core: u32, // offset=4
    pub major: u32, // offset=8
    pub minor: u32, // offset=12
    pub patchid: u32, // offset=16
    _pad_0: [u8; 4],
    pub compatible: *const u8, // offset=24
    pub features: u64, // offset=32
    pub gpudev: *const adreno_gpudev, // offset=40
    pub perfcounters: *const adreno_perfcounters, // offset=48
    pub uche_gmem_alignment: u32, // offset=56
    _pad_1: [u8; 4],
    pub gmem_size: u64, // offset=64
    pub bus_width: u32, // offset=72
    pub snapshot_size: u32, // offset=76
    pub num_ddr_channels: u32, // offset=80
    _pad_2: [u8; 4],
}
unsafe impl Sync for adreno_gpu_core {}
const _: [(); 88] = [(); core::mem::size_of::<adreno_gpu_core>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_gpu_core>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_gpu_core, gpurev)];
const _: [(); 4] = [(); core::mem::offset_of!(adreno_gpu_core, core)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_gpu_core, major)];
const _: [(); 12] = [(); core::mem::offset_of!(adreno_gpu_core, minor)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_gpu_core, patchid)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_gpu_core, compatible)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_gpu_core, features)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_gpu_core, gpudev)];
const _: [(); 48] = [(); core::mem::offset_of!(adreno_gpu_core, perfcounters)];
const _: [(); 56] = [(); core::mem::offset_of!(adreno_gpu_core, uche_gmem_alignment)];
const _: [(); 64] = [(); core::mem::offset_of!(adreno_gpu_core, gmem_size)];
const _: [(); 72] = [(); core::mem::offset_of!(adreno_gpu_core, bus_width)];
const _: [(); 76] = [(); core::mem::offset_of!(adreno_gpu_core, snapshot_size)];
const _: [(); 80] = [(); core::mem::offset_of!(adreno_gpu_core, num_ddr_channels)];

// module-local | clang sizeof=304 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_gpudev {
    pub reg_offsets: *mut u32, // offset=0
    pub probe: Option<unsafe extern "C" fn(*mut platform_device, u32, *const adreno_gpu_core) -> i32>, // offset=8
    pub snapshot: Option<unsafe extern "C" fn(*mut adreno_device, *mut kgsl_snapshot)>, // offset=16
    pub irq_handler: Option<unsafe extern "C" fn(*mut adreno_device) -> u32>, // offset=24
    pub init: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=32
    pub remove: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=40
    pub rb_start: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=48
    pub start: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=56
    pub regulator_enable: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=64
    pub regulator_disable: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=72
    pub pwrlevel_change_settings: Option<unsafe extern "C" fn(*mut adreno_device, u32, u32, bool)>, // offset=80
    pub preemption_schedule: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=88
    pub context_detach: Option<unsafe extern "C" fn(*mut adreno_context)>, // offset=96
    pub pre_reset: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=104
    pub gpu_keepalive: Option<unsafe extern "C" fn(*mut adreno_device, bool)>, // offset=112
    pub hw_isidle: Option<unsafe extern "C" fn(*mut adreno_device) -> bool>, // offset=120
    pub iommu_fault_block: Option<unsafe extern "C" fn(*mut kgsl_device, u32) -> *const u8>, // offset=128
    pub reset: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=136
    pub read_alwayson: Option<unsafe extern "C" fn(*mut adreno_device) -> u64>, // offset=144
    pub power_ops: *const adreno_power_ops, // offset=152
    pub clear_pending_transactions: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=160
    pub deassert_gbif_halt: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=168
    pub ringbuffer_submitcmd: Option<unsafe extern "C" fn(*mut adreno_device, *mut kgsl_drawobj_cmd, u32, *mut adreno_submit_time) -> i32>, // offset=176
    pub is_hw_collapsible: Option<unsafe extern "C" fn(*mut adreno_device) -> bool>, // offset=184
    pub power_stats: Option<unsafe extern "C" fn(*mut adreno_device, *mut kgsl_power_stats)>, // offset=192
    pub add_to_va_minidump: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=200
    pub gx_is_on: Option<unsafe extern "C" fn(*mut adreno_device) -> bool>, // offset=208
    pub send_recurring_cmdobj: Option<unsafe extern "C" fn(*mut adreno_device, *mut kgsl_drawobj_cmd) -> i32>, // offset=216
    pub perfcounter_remove: Option<unsafe extern "C" fn(*mut adreno_device, *mut adreno_perfcount_register, u32) -> i32>, // offset=224
    pub set_isdb_breakpoint_registers: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=232
    pub context_destroy: Option<unsafe extern "C" fn(*mut adreno_device, *mut adreno_context)>, // offset=240
    pub swfuse_irqctrl: Option<unsafe extern "C" fn(*mut adreno_device, bool)>, // offset=248
    pub lpac_store: Option<unsafe extern "C" fn(*mut adreno_device, bool) -> i32>, // offset=256
    pub get_uche_trap_base: Option<unsafe extern "C" fn() -> u64>, // offset=264
    pub fault_header: Option<unsafe extern "C" fn(*mut adreno_device, *mut kgsl_drawobj)>, // offset=272
    pub lpac_fault_header: Option<unsafe extern "C" fn(*mut adreno_device, *mut kgsl_drawobj)>, // offset=280
    pub acquire_cp_semaphore: Option<unsafe extern "C" fn(*mut adreno_device) -> bool>, // offset=288
    pub release_cp_semaphore: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=296
}
unsafe impl Sync for adreno_gpudev {}
const _: [(); 304] = [(); core::mem::size_of::<adreno_gpudev>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_gpudev>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_gpudev, reg_offsets)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_gpudev, probe)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_gpudev, snapshot)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_gpudev, irq_handler)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_gpudev, init)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_gpudev, remove)];
const _: [(); 48] = [(); core::mem::offset_of!(adreno_gpudev, rb_start)];
const _: [(); 56] = [(); core::mem::offset_of!(adreno_gpudev, start)];
const _: [(); 64] = [(); core::mem::offset_of!(adreno_gpudev, regulator_enable)];
const _: [(); 72] = [(); core::mem::offset_of!(adreno_gpudev, regulator_disable)];
const _: [(); 80] = [(); core::mem::offset_of!(adreno_gpudev, pwrlevel_change_settings)];
const _: [(); 88] = [(); core::mem::offset_of!(adreno_gpudev, preemption_schedule)];
const _: [(); 96] = [(); core::mem::offset_of!(adreno_gpudev, context_detach)];
const _: [(); 104] = [(); core::mem::offset_of!(adreno_gpudev, pre_reset)];
const _: [(); 112] = [(); core::mem::offset_of!(adreno_gpudev, gpu_keepalive)];
const _: [(); 120] = [(); core::mem::offset_of!(adreno_gpudev, hw_isidle)];
const _: [(); 128] = [(); core::mem::offset_of!(adreno_gpudev, iommu_fault_block)];
const _: [(); 136] = [(); core::mem::offset_of!(adreno_gpudev, reset)];
const _: [(); 144] = [(); core::mem::offset_of!(adreno_gpudev, read_alwayson)];
const _: [(); 152] = [(); core::mem::offset_of!(adreno_gpudev, power_ops)];
const _: [(); 160] = [(); core::mem::offset_of!(adreno_gpudev, clear_pending_transactions)];
const _: [(); 168] = [(); core::mem::offset_of!(adreno_gpudev, deassert_gbif_halt)];
const _: [(); 176] = [(); core::mem::offset_of!(adreno_gpudev, ringbuffer_submitcmd)];
const _: [(); 184] = [(); core::mem::offset_of!(adreno_gpudev, is_hw_collapsible)];
const _: [(); 192] = [(); core::mem::offset_of!(adreno_gpudev, power_stats)];
const _: [(); 200] = [(); core::mem::offset_of!(adreno_gpudev, add_to_va_minidump)];
const _: [(); 208] = [(); core::mem::offset_of!(adreno_gpudev, gx_is_on)];
const _: [(); 216] = [(); core::mem::offset_of!(adreno_gpudev, send_recurring_cmdobj)];
const _: [(); 224] = [(); core::mem::offset_of!(adreno_gpudev, perfcounter_remove)];
const _: [(); 232] = [(); core::mem::offset_of!(adreno_gpudev, set_isdb_breakpoint_registers)];
const _: [(); 240] = [(); core::mem::offset_of!(adreno_gpudev, context_destroy)];
const _: [(); 248] = [(); core::mem::offset_of!(adreno_gpudev, swfuse_irqctrl)];
const _: [(); 256] = [(); core::mem::offset_of!(adreno_gpudev, lpac_store)];
const _: [(); 264] = [(); core::mem::offset_of!(adreno_gpudev, get_uche_trap_base)];
const _: [(); 272] = [(); core::mem::offset_of!(adreno_gpudev, fault_header)];
const _: [(); 280] = [(); core::mem::offset_of!(adreno_gpudev, lpac_fault_header)];
const _: [(); 288] = [(); core::mem::offset_of!(adreno_gpudev, acquire_cp_semaphore)];
const _: [(); 296] = [(); core::mem::offset_of!(adreno_gpudev, release_cp_semaphore)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_hw_fence_entry {
    pub cmd: hfi_hw_fence_info, // offset=0
    pub kfence: *mut kgsl_sync_fence, // offset=48
    pub drawctxt: *mut adreno_context, // offset=56
    pub node: list_head, // offset=64
    pub reset_node: list_head, // offset=80
}
unsafe impl Sync for adreno_hw_fence_entry {}
const _: [(); 96] = [(); core::mem::size_of::<adreno_hw_fence_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_hw_fence_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_hw_fence_entry, cmd)];
const _: [(); 48] = [(); core::mem::offset_of!(adreno_hw_fence_entry, kfence)];
const _: [(); 56] = [(); core::mem::offset_of!(adreno_hw_fence_entry, drawctxt)];
const _: [(); 64] = [(); core::mem::offset_of!(adreno_hw_fence_entry, node)];
const _: [(); 80] = [(); core::mem::offset_of!(adreno_hw_fence_entry, reset_node)];

// module-local | clang sizeof=888 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_hwsched {
    pub mutex: mutex, // offset=0
    pub flags: u64, // offset=24
    pub inflight: u32, // offset=32
    _pad_0: [u8; 4],
    pub jobs: [llist_head; 16], // offset=40
    pub requeue: [llist_head; 16], // offset=168
    pub cmd_list: list_head, // offset=296
    pub hwsched_ops: *const adreno_hwsched_ops, // offset=312
    pub ctxt_bad: *mut core::ffi::c_void, // offset=320
    pub idle_gate: completion, // offset=328
    pub big_cmdobj: *mut kgsl_drawobj_cmd, // offset=360
    pub recurring_cmdobj: *mut kgsl_drawobj_cmd, // offset=368
    pub lsr_timer: timer_list, // offset=376
    pub lsr_check_ws: work_struct, // offset=416
    pub hw_fence_cache: *mut kmem_cache, // offset=448
    pub hw_fence_count: atomic_t, // offset=456
    pub submission_seqnum: atomic_t, // offset=460
    pub global_ctxtq: kgsl_memdesc, // offset=464
    pub global_ctxt_gmu_registered: bool, // offset=672
    _pad_1: [u8; 7],
    pub hw_fence_md: kgsl_memdesc, // offset=680
}
unsafe impl Sync for adreno_hwsched {}
const _: [(); 888] = [(); core::mem::size_of::<adreno_hwsched>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_hwsched>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_hwsched, mutex)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_hwsched, flags)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_hwsched, inflight)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_hwsched, jobs)];
const _: [(); 168] = [(); core::mem::offset_of!(adreno_hwsched, requeue)];
const _: [(); 296] = [(); core::mem::offset_of!(adreno_hwsched, cmd_list)];
const _: [(); 312] = [(); core::mem::offset_of!(adreno_hwsched, hwsched_ops)];
const _: [(); 320] = [(); core::mem::offset_of!(adreno_hwsched, ctxt_bad)];
const _: [(); 328] = [(); core::mem::offset_of!(adreno_hwsched, idle_gate)];
const _: [(); 360] = [(); core::mem::offset_of!(adreno_hwsched, big_cmdobj)];
const _: [(); 368] = [(); core::mem::offset_of!(adreno_hwsched, recurring_cmdobj)];
const _: [(); 376] = [(); core::mem::offset_of!(adreno_hwsched, lsr_timer)];
const _: [(); 416] = [(); core::mem::offset_of!(adreno_hwsched, lsr_check_ws)];
const _: [(); 448] = [(); core::mem::offset_of!(adreno_hwsched, hw_fence_cache)];
const _: [(); 456] = [(); core::mem::offset_of!(adreno_hwsched, hw_fence_count)];
const _: [(); 460] = [(); core::mem::offset_of!(adreno_hwsched, submission_seqnum)];
const _: [(); 464] = [(); core::mem::offset_of!(adreno_hwsched, global_ctxtq)];
const _: [(); 672] = [(); core::mem::offset_of!(adreno_hwsched, global_ctxt_gmu_registered)];
const _: [(); 680] = [(); core::mem::offset_of!(adreno_hwsched, hw_fence_md)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_hwsched_ops {
    pub submit_drawobj: Option<unsafe extern "C" fn(*mut adreno_device, *mut kgsl_drawobj) -> i32>, // offset=0
    pub preempt_count: Option<unsafe extern "C" fn(*mut adreno_device) -> u32>, // offset=8
    pub create_hw_fence: Option<unsafe extern "C" fn(*mut adreno_device, *mut kgsl_sync_fence)>, // offset=16
    pub get_rb_hostptr: Option<unsafe extern "C" fn(*mut adreno_device, u64, u32) -> *mut core::ffi::c_void>, // offset=24
}
unsafe impl Sync for adreno_hwsched_ops {}
const _: [(); 32] = [(); core::mem::size_of::<adreno_hwsched_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_hwsched_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_hwsched_ops, submit_drawobj)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_hwsched_ops, preempt_count)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_hwsched_ops, create_hw_fence)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_hwsched_ops, get_rb_hostptr)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_ib_object {
    pub gpuaddr: u64, // offset=0
    pub size: u64, // offset=8
    pub snapshot_obj_type: i32, // offset=16
    _pad_0: [u8; 4],
    pub entry: *mut kgsl_mem_entry, // offset=24
}
unsafe impl Sync for adreno_ib_object {}
const _: [(); 32] = [(); core::mem::size_of::<adreno_ib_object>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_ib_object>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_ib_object, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_ib_object, size)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_ib_object, snapshot_obj_type)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_ib_object, entry)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_ib_object_list {
    pub obj_list: *mut adreno_ib_object, // offset=0
    pub num_objs: i32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for adreno_ib_object_list {}
const _: [(); 16] = [(); core::mem::size_of::<adreno_ib_object_list>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_ib_object_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_ib_object_list, obj_list)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_ib_object_list, num_objs)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_irq_funcs {
    pub func: Option<unsafe extern "C" fn(*mut adreno_device, i32)>, // offset=0
}
unsafe impl Sync for adreno_irq_funcs {}
const _: [(); 8] = [(); core::mem::size_of::<adreno_irq_funcs>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_irq_funcs>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_irq_funcs, func)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_perfcount_group {
    pub regs: *mut adreno_perfcount_register, // offset=0
    pub reg_count: u32, // offset=8
    _pad_0: [u8; 4],
    pub name: *const u8, // offset=16
    pub flags: u64, // offset=24
    pub enable: Option<unsafe extern "C" fn(*mut adreno_device, *const adreno_perfcount_group, u32, u32) -> i32>, // offset=32
    pub read: Option<unsafe extern "C" fn(*mut adreno_device, *const adreno_perfcount_group, u32) -> u64>, // offset=40
    pub load: Option<unsafe extern "C" fn(*mut adreno_device, *mut adreno_perfcount_register)>, // offset=48
}
unsafe impl Sync for adreno_perfcount_group {}
const _: [(); 56] = [(); core::mem::size_of::<adreno_perfcount_group>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_perfcount_group>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_perfcount_group, regs)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_perfcount_group, reg_count)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_perfcount_group, name)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_perfcount_group, flags)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_perfcount_group, enable)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_perfcount_group, read)];
const _: [(); 48] = [(); core::mem::offset_of!(adreno_perfcount_group, load)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_perfcount_register {
    pub countable: u32, // offset=0
    pub kernelcount: u32, // offset=4
    pub usercount: u32, // offset=8
    pub offset: u32, // offset=12
    pub offset_hi: u32, // offset=16
    pub load_bit: i32, // offset=20
    pub select: u32, // offset=24
    _pad_0: [u8; 4],
    pub value: u64, // offset=32
    pub reg_dependency: [u32; 2], // offset=40
}
unsafe impl Sync for adreno_perfcount_register {}
const _: [(); 48] = [(); core::mem::size_of::<adreno_perfcount_register>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_perfcount_register>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_perfcount_register, countable)];
const _: [(); 4] = [(); core::mem::offset_of!(adreno_perfcount_register, kernelcount)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_perfcount_register, usercount)];
const _: [(); 12] = [(); core::mem::offset_of!(adreno_perfcount_register, offset)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_perfcount_register, offset_hi)];
const _: [(); 20] = [(); core::mem::offset_of!(adreno_perfcount_register, load_bit)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_perfcount_register, select)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_perfcount_register, value)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_perfcount_register, reg_dependency)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_perfcounter_list_node {
    pub groupid: u32, // offset=0
    pub countable: u32, // offset=4
    pub node: list_head, // offset=8
}
unsafe impl Sync for adreno_perfcounter_list_node {}
const _: [(); 24] = [(); core::mem::size_of::<adreno_perfcounter_list_node>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_perfcounter_list_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_perfcounter_list_node, groupid)];
const _: [(); 4] = [(); core::mem::offset_of!(adreno_perfcounter_list_node, countable)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_perfcounter_list_node, node)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_perfcounters {
    pub groups: *const adreno_perfcount_group, // offset=0
    pub group_count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for adreno_perfcounters {}
const _: [(); 16] = [(); core::mem::size_of::<adreno_perfcounters>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_perfcounters>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_perfcounters, groups)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_perfcounters, group_count)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_power_ops {
    pub first_open: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=0
    pub last_close: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=8
    pub active_count_get: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=16
    pub pm_suspend: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=24
    pub pm_resume: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=32
    pub touch_wakeup: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=40
    pub gpu_clock_set: Option<unsafe extern "C" fn(*mut adreno_device, u32) -> i32>, // offset=48
    pub gpu_bus_set: Option<unsafe extern "C" fn(*mut adreno_device, i32, u32) -> i32>, // offset=56
}
unsafe impl Sync for adreno_power_ops {}
const _: [(); 64] = [(); core::mem::size_of::<adreno_power_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_power_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_power_ops, first_open)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_power_ops, last_close)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_power_ops, active_count_get)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_power_ops, pm_suspend)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_power_ops, pm_resume)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_power_ops, touch_wakeup)];
const _: [(); 48] = [(); core::mem::offset_of!(adreno_power_ops, gpu_clock_set)];
const _: [(); 56] = [(); core::mem::offset_of!(adreno_power_ops, gpu_bus_set)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_preemption {
    pub state: atomic_t, // offset=0
    _pad_0: [u8; 4],
    pub scratch: *mut kgsl_memdesc, // offset=8
    pub timer: timer_list, // offset=16
    pub work: work_struct, // offset=56
    pub preempt_level: u32, // offset=88
    pub skipsaverestore: bool, // offset=92
    pub usesgmem: bool, // offset=93
    _pad_1: [u8; 2],
    pub count: u32, // offset=96
    pub postamble_len: u32, // offset=100
    pub postamble_bootup_len: u32, // offset=104
    _pad_2: [u8; 4],
}
unsafe impl Sync for adreno_preemption {}
const _: [(); 112] = [(); core::mem::size_of::<adreno_preemption>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_preemption>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_preemption, state)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_preemption, scratch)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_preemption, timer)];
const _: [(); 56] = [(); core::mem::offset_of!(adreno_preemption, work)];
const _: [(); 88] = [(); core::mem::offset_of!(adreno_preemption, preempt_level)];
const _: [(); 92] = [(); core::mem::offset_of!(adreno_preemption, skipsaverestore)];
const _: [(); 93] = [(); core::mem::offset_of!(adreno_preemption, usesgmem)];
const _: [(); 96] = [(); core::mem::offset_of!(adreno_preemption, count)];
const _: [(); 100] = [(); core::mem::offset_of!(adreno_preemption, postamble_len)];
const _: [(); 104] = [(); core::mem::offset_of!(adreno_preemption, postamble_bootup_len)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_profile {
    pub assignments_list: list_head, // offset=0
    pub assignment_count: u32, // offset=16
    _pad_0: [u8; 4],
    pub log_buffer: *mut u32, // offset=24
    pub log_head: *mut u32, // offset=32
    pub log_tail: *mut u32, // offset=40
    pub enabled: bool, // offset=48
    _pad_1: [u8; 7],
    pub shared_buffer: *mut kgsl_memdesc, // offset=56
    pub shared_head: u32, // offset=64
    pub shared_tail: u32, // offset=68
    pub shared_size: u32, // offset=72
    _pad_2: [u8; 4],
}
unsafe impl Sync for adreno_profile {}
const _: [(); 80] = [(); core::mem::size_of::<adreno_profile>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_profile>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_profile, assignments_list)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_profile, assignment_count)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_profile, log_buffer)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_profile, log_head)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_profile, log_tail)];
const _: [(); 48] = [(); core::mem::offset_of!(adreno_profile, enabled)];
const _: [(); 56] = [(); core::mem::offset_of!(adreno_profile, shared_buffer)];
const _: [(); 64] = [(); core::mem::offset_of!(adreno_profile, shared_head)];
const _: [(); 68] = [(); core::mem::offset_of!(adreno_profile, shared_tail)];
const _: [(); 72] = [(); core::mem::offset_of!(adreno_profile, shared_size)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_profile_assigns_list {
    pub list: list_head, // offset=0
    pub name: [u8; 25], // offset=16
    _pad_0: [u8; 3],
    pub groupid: u32, // offset=44
    pub countable: u32, // offset=48
    pub offset: u32, // offset=52
    pub offset_hi: u32, // offset=56
    _pad_1: [u8; 4],
}
unsafe impl Sync for adreno_profile_assigns_list {}
const _: [(); 64] = [(); core::mem::size_of::<adreno_profile_assigns_list>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_profile_assigns_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_profile_assigns_list, list)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_profile_assigns_list, name)];
const _: [(); 44] = [(); core::mem::offset_of!(adreno_profile_assigns_list, groupid)];
const _: [(); 48] = [(); core::mem::offset_of!(adreno_profile_assigns_list, countable)];
const _: [(); 52] = [(); core::mem::offset_of!(adreno_profile_assigns_list, offset)];
const _: [(); 56] = [(); core::mem::offset_of!(adreno_profile_assigns_list, offset_hi)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_protected_regs {
    pub reg: u32, // offset=0
    pub start: u32, // offset=4
    pub end: u32, // offset=8
    pub noaccess: u32, // offset=12
}
unsafe impl Sync for adreno_protected_regs {}
const _: [(); 16] = [(); core::mem::size_of::<adreno_protected_regs>()];
const _: [(); 4] = [(); core::mem::align_of::<adreno_protected_regs>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_protected_regs, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(adreno_protected_regs, start)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_protected_regs, end)];
const _: [(); 12] = [(); core::mem::offset_of!(adreno_protected_regs, noaccess)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_reglist_list {
    pub regs: *const u32, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for adreno_reglist_list {}
const _: [(); 16] = [(); core::mem::size_of::<adreno_reglist_list>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_reglist_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_reglist_list, regs)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_reglist_list, count)];

// module-local | clang sizeof=1320 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_ringbuffer {
    pub flags: u64, // offset=0
    pub buffer_desc: *mut kgsl_memdesc, // offset=8
    pub _wptr: u32, // offset=16
    pub wptr: u32, // offset=20
    pub last_wptr: u32, // offset=24
    pub id: i32, // offset=28
    pub fault_detect_ts: u32, // offset=32
    pub timestamp: u32, // offset=36
    pub events: kgsl_event_group, // offset=40
    pub drawctxt_active: *mut adreno_context, // offset=176
    pub preemption_desc: *mut kgsl_memdesc, // offset=184
    pub secure_preemption_desc: *mut kgsl_memdesc, // offset=192
    pub perfcounter_save_restore_desc: *mut kgsl_memdesc, // offset=200
    pub dispatch_q: adreno_dispatcher_drawqueue, // offset=208
    pub ts_expire_waitq: wait_queue_head, // offset=1256
    pub wptr_preempt_end: u32, // offset=1280
    pub gpr11: u32, // offset=1284
    pub preempted_midway: i32, // offset=1288
    pub preempt_lock: spinlock, // offset=1292
    pub skip_inline_wptr: bool, // offset=1296
    _pad_0: [u8; 7],
    pub profile_desc: *mut kgsl_memdesc, // offset=1304
    pub profile_index: u32, // offset=1312
    _pad_1: [u8; 4],
}
unsafe impl Sync for adreno_ringbuffer {}
const _: [(); 1320] = [(); core::mem::size_of::<adreno_ringbuffer>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_ringbuffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_ringbuffer, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_ringbuffer, buffer_desc)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_ringbuffer, _wptr)];
const _: [(); 20] = [(); core::mem::offset_of!(adreno_ringbuffer, wptr)];
const _: [(); 24] = [(); core::mem::offset_of!(adreno_ringbuffer, last_wptr)];
const _: [(); 28] = [(); core::mem::offset_of!(adreno_ringbuffer, id)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_ringbuffer, fault_detect_ts)];
const _: [(); 36] = [(); core::mem::offset_of!(adreno_ringbuffer, timestamp)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_ringbuffer, events)];
const _: [(); 176] = [(); core::mem::offset_of!(adreno_ringbuffer, drawctxt_active)];
const _: [(); 184] = [(); core::mem::offset_of!(adreno_ringbuffer, preemption_desc)];
const _: [(); 192] = [(); core::mem::offset_of!(adreno_ringbuffer, secure_preemption_desc)];
const _: [(); 200] = [(); core::mem::offset_of!(adreno_ringbuffer, perfcounter_save_restore_desc)];
const _: [(); 208] = [(); core::mem::offset_of!(adreno_ringbuffer, dispatch_q)];
const _: [(); 1256] = [(); core::mem::offset_of!(adreno_ringbuffer, ts_expire_waitq)];
const _: [(); 1280] = [(); core::mem::offset_of!(adreno_ringbuffer, wptr_preempt_end)];
const _: [(); 1284] = [(); core::mem::offset_of!(adreno_ringbuffer, gpr11)];
const _: [(); 1288] = [(); core::mem::offset_of!(adreno_ringbuffer, preempted_midway)];
const _: [(); 1292] = [(); core::mem::offset_of!(adreno_ringbuffer, preempt_lock)];
const _: [(); 1296] = [(); core::mem::offset_of!(adreno_ringbuffer, skip_inline_wptr)];
const _: [(); 1304] = [(); core::mem::offset_of!(adreno_ringbuffer, profile_desc)];
const _: [(); 1312] = [(); core::mem::offset_of!(adreno_ringbuffer, profile_index)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_smmu_priv {
    pub cookie: *const core::ffi::c_void, // offset=0
    pub get_ttbr1_cfg: Option<unsafe extern "C" fn(*const core::ffi::c_void) -> *const io_pgtable_cfg>, // offset=8
    pub set_ttbr0_cfg: Option<unsafe extern "C" fn(*const core::ffi::c_void, *const io_pgtable_cfg) -> i32>, // offset=16
    _pad_0: [u8; 24],
    pub pgtbl_info: qcom_io_pgtable_info, // offset=48
}
unsafe impl Sync for adreno_smmu_priv {}
const _: [(); 192] = [(); core::mem::size_of::<adreno_smmu_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_smmu_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_smmu_priv, cookie)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_smmu_priv, get_ttbr1_cfg)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_smmu_priv, set_ttbr0_cfg)];
const _: [(); 48] = [(); core::mem::offset_of!(adreno_smmu_priv, pgtbl_info)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_submit_time {
    pub ticks: u64, // offset=0
    pub ktime: u64, // offset=8
    pub utime: timespec64, // offset=16
    pub drawobj: *mut kgsl_drawobj, // offset=32
}
unsafe impl Sync for adreno_submit_time {}
const _: [(); 40] = [(); core::mem::size_of::<adreno_submit_time>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_submit_time>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_submit_time, ticks)];
const _: [(); 8] = [(); core::mem::offset_of!(adreno_submit_time, ktime)];
const _: [(); 16] = [(); core::mem::offset_of!(adreno_submit_time, utime)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_submit_time, drawobj)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_sysfs_attribute_bool {
    pub attr: device_attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut adreno_device) -> bool>, // offset=32
    pub store: Option<unsafe extern "C" fn(*mut adreno_device, bool) -> i32>, // offset=40
}
unsafe impl Sync for adreno_sysfs_attribute_bool {}
const _: [(); 48] = [(); core::mem::size_of::<adreno_sysfs_attribute_bool>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_sysfs_attribute_bool>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_sysfs_attribute_bool, attr)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_sysfs_attribute_bool, show)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_sysfs_attribute_bool, store)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct adreno_sysfs_attribute_u32 {
    pub attr: device_attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut adreno_device) -> u32>, // offset=32
    pub store: Option<unsafe extern "C" fn(*mut adreno_device, u32) -> i32>, // offset=40
}
unsafe impl Sync for adreno_sysfs_attribute_u32 {}
const _: [(); 48] = [(); core::mem::size_of::<adreno_sysfs_attribute_u32>()];
const _: [(); 8] = [(); core::mem::align_of::<adreno_sysfs_attribute_u32>()];
const _: [(); 0] = [(); core::mem::offset_of!(adreno_sysfs_attribute_u32, attr)];
const _: [(); 32] = [(); core::mem::offset_of!(adreno_sysfs_attribute_u32, show)];
const _: [(); 40] = [(); core::mem::offset_of!(adreno_sysfs_attribute_u32, store)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct alloc_tag {
    _pad_0: [u8; 40],
}
unsafe impl Sync for alloc_tag {}
const _: [(); 40] = [(); core::mem::size_of::<alloc_tag>()];
const _: [(); 8] = [(); core::mem::align_of::<alloc_tag>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic64_t {
    pub counter: i64, // offset=0
}
unsafe impl Sync for atomic64_t {}
const _: [(); 8] = [(); core::mem::size_of::<atomic64_t>()];
const _: [(); 8] = [(); core::mem::align_of::<atomic64_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic64_t, counter)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct atomic_notifier_head {
    _pad_0: [u8; 16],
}
unsafe impl Sync for atomic_notifier_head {}
const _: [(); 16] = [(); core::mem::size_of::<atomic_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<atomic_notifier_head>()];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct atomic_t {
    pub counter: i32, // offset=0
}
unsafe impl Sync for atomic_t {}
const _: [(); 4] = [(); core::mem::size_of::<atomic_t>()];
const _: [(); 4] = [(); core::mem::align_of::<atomic_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(atomic_t, counter)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute {
    pub name: *const u8, // offset=0
    pub mode: u16, // offset=8
    _pad_0: [u8; 6],
}
unsafe impl Sync for attribute {}
const _: [(); 16] = [(); core::mem::size_of::<attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(attribute, name)];
const _: [(); 8] = [(); core::mem::offset_of!(attribute, mode)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct attribute_group {
    _pad_0: [u8; 32],
    pub attrs: *mut *mut attribute, // offset=32
    _pad_1: [u8; 8],
}
unsafe impl Sync for attribute_group {}
const _: [(); 48] = [(); core::mem::size_of::<attribute_group>()];
const _: [(); 8] = [(); core::mem::align_of::<attribute_group>()];
const _: [(); 32] = [(); core::mem::offset_of!(attribute_group, attrs)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bcm {
    pub name: *const u8, // offset=0
    pub buswidth: u32, // offset=8
    pub channels: u32, // offset=12
    pub unit: u32, // offset=16
    pub width: u16, // offset=20
    pub vcd: u8, // offset=22
    pub fixed: bool, // offset=23
}
unsafe impl Sync for bcm {}
const _: [(); 24] = [(); core::mem::size_of::<bcm>()];
const _: [(); 8] = [(); core::mem::align_of::<bcm>()];
const _: [(); 0] = [(); core::mem::offset_of!(bcm, name)];
const _: [(); 8] = [(); core::mem::offset_of!(bcm, buswidth)];
const _: [(); 12] = [(); core::mem::offset_of!(bcm, channels)];
const _: [(); 16] = [(); core::mem::offset_of!(bcm, unit)];
const _: [(); 20] = [(); core::mem::offset_of!(bcm, width)];
const _: [(); 22] = [(); core::mem::offset_of!(bcm, vcd)];
const _: [(); 23] = [(); core::mem::offset_of!(bcm, fixed)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bcm_data {
    pub unit: u32, // offset=0
    pub width: u16, // offset=4
    pub vcd: u8, // offset=6
    pub reserved: u8, // offset=7
}
unsafe impl Sync for bcm_data {}
const _: [(); 8] = [(); core::mem::size_of::<bcm_data>()];
const _: [(); 4] = [(); core::mem::align_of::<bcm_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(bcm_data, unit)];
const _: [(); 4] = [(); core::mem::offset_of!(bcm_data, width)];
const _: [(); 6] = [(); core::mem::offset_of!(bcm_data, vcd)];
const _: [(); 7] = [(); core::mem::offset_of!(bcm_data, reserved)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct bin_attribute {
    pub attr: attribute, // offset=0
    pub size: u64, // offset=16
    _pad_0: [u8; 16],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut kobject, *const bin_attribute, *mut u8, i64, u64) -> i64>, // offset=40
    _pad_1: [u8; 24],
}
unsafe impl Sync for bin_attribute {}
const _: [(); 72] = [(); core::mem::size_of::<bin_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<bin_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(bin_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(bin_attribute, size)];
const _: [(); 40] = [(); core::mem::offset_of!(bin_attribute, read)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cdev {
    _pad_0: [u8; 64],
    pub owner: *mut module, // offset=64
    pub ops: *const file_operations, // offset=72
    _pad_1: [u8; 24],
}
unsafe impl Sync for cdev {}
const _: [(); 104] = [(); core::mem::size_of::<cdev>()];
const _: [(); 8] = [(); core::mem::align_of::<cdev>()];
const _: [(); 64] = [(); core::mem::offset_of!(cdev, owner)];
const _: [(); 72] = [(); core::mem::offset_of!(cdev, ops)];

// kernel-abi | clang sizeof=96 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct class {
    _pad_0: [u8; 96],
}
unsafe impl Sync for class {}
const _: [(); 96] = [(); core::mem::size_of::<class>()];
const _: [(); 8] = [(); core::mem::align_of::<class>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk { _opaque: [u8; 0] }
unsafe impl Sync for clk {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct clk_bulk_data {
    pub id: *const u8, // offset=0
    pub clk: *mut clk, // offset=8
}
unsafe impl Sync for clk_bulk_data {}
const _: [(); 16] = [(); core::mem::size_of::<clk_bulk_data>()];
const _: [(); 8] = [(); core::mem::align_of::<clk_bulk_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(clk_bulk_data, id)];
const _: [(); 8] = [(); core::mem::offset_of!(clk_bulk_data, clk)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct clx_domain_v2 {
    pub data0: u32, // offset=0
    pub clxt: u32, // offset=4
    pub clxh: u32, // offset=8
    pub urgmode: u32, // offset=12
    pub lkgen: u32, // offset=16
    pub currbudget: u32, // offset=20
}
unsafe impl Sync for clx_domain_v2 {}
const _: [(); 24] = [(); core::mem::size_of::<clx_domain_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<clx_domain_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(clx_domain_v2, data0)];
const _: [(); 4] = [(); core::mem::offset_of!(clx_domain_v2, clxt)];
const _: [(); 8] = [(); core::mem::offset_of!(clx_domain_v2, clxh)];
const _: [(); 12] = [(); core::mem::offset_of!(clx_domain_v2, urgmode)];
const _: [(); 16] = [(); core::mem::offset_of!(clx_domain_v2, lkgen)];
const _: [(); 20] = [(); core::mem::offset_of!(clx_domain_v2, currbudget)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cmd_list_obj {
    pub drawobj: *mut kgsl_drawobj, // offset=0
    pub node: list_head, // offset=8
}
unsafe impl Sync for cmd_list_obj {}
const _: [(); 24] = [(); core::mem::size_of::<cmd_list_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<cmd_list_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(cmd_list_obj, drawobj)];
const _: [(); 8] = [(); core::mem::offset_of!(cmd_list_obj, node)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_master_ops {
    pub bind: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=0
    pub unbind: Option<unsafe extern "C" fn(*mut device)>, // offset=8
}
unsafe impl Sync for component_master_ops {}
const _: [(); 16] = [(); core::mem::size_of::<component_master_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<component_master_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(component_master_ops, bind)];
const _: [(); 8] = [(); core::mem::offset_of!(component_master_ops, unbind)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_match { _opaque: [u8; 0] }
unsafe impl Sync for component_match {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct component_ops {
    pub bind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void) -> i32>, // offset=0
    pub unbind: Option<unsafe extern "C" fn(*mut device, *mut device, *mut core::ffi::c_void)>, // offset=8
}
unsafe impl Sync for component_ops {}
const _: [(); 16] = [(); core::mem::size_of::<component_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<component_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(component_ops, bind)];
const _: [(); 8] = [(); core::mem::offset_of!(component_ops, unbind)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cpu_gpu_lock {
    pub gpu_req: u32, // offset=0
    pub cpu_req: u32, // offset=4
    pub turn: u32, // offset=8
    pub list_length: u16, // offset=12
    pub list_offset: u16, // offset=14
}
unsafe impl Sync for cpu_gpu_lock {}
impl cpu_gpu_lock {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_dynamic_list_len(this: *mut Self) -> *mut u16 {
        (this as *mut u8).add(14) as *mut u16
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_dynamic_list_len(this: *const Self) -> u16 {
        core::ptr::read_unaligned((this as *const u8).add(14) as *const u16)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_dynamic_list_len(this: *mut Self, __val: u16) {
        core::ptr::write_unaligned((this as *mut u8).add(14) as *mut u16, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_ifpc_list_len(this: *mut Self) -> *mut u8 {
        (this as *mut u8).add(12) as *mut u8
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_ifpc_list_len(this: *const Self) -> u8 {
        core::ptr::read_unaligned((this as *const u8).add(12) as *const u8)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_ifpc_list_len(this: *mut Self, __val: u8) {
        core::ptr::write_unaligned((this as *mut u8).add(12) as *mut u8, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_preemption_list_len(this: *mut Self) -> *mut u8 {
        (this as *mut u8).add(13) as *mut u8
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_preemption_list_len(this: *const Self) -> u8 {
        core::ptr::read_unaligned((this as *const u8).add(13) as *const u8)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_preemption_list_len(this: *mut Self, __val: u8) {
        core::ptr::write_unaligned((this as *mut u8).add(13) as *mut u8, __val);
    }
}
const _: [(); 16] = [(); core::mem::size_of::<cpu_gpu_lock>()];
const _: [(); 4] = [(); core::mem::align_of::<cpu_gpu_lock>()];
const _: [(); 0] = [(); core::mem::offset_of!(cpu_gpu_lock, gpu_req)];
const _: [(); 4] = [(); core::mem::offset_of!(cpu_gpu_lock, cpu_req)];
const _: [(); 8] = [(); core::mem::offset_of!(cpu_gpu_lock, turn)];
const _: [(); 12] = [(); core::mem::offset_of!(cpu_gpu_lock, list_length)];
const _: [(); 14] = [(); core::mem::offset_of!(cpu_gpu_lock, list_offset)];

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct cred {
    _pad_0: [u8; 8],
    pub uid: kuid_t, // offset=8
    _pad_1: [u8; 172],
}
unsafe impl Sync for cred {}
const _: [(); 184] = [(); core::mem::size_of::<cred>()];
const _: [(); 8] = [(); core::mem::align_of::<cred>()];
const _: [(); 8] = [(); core::mem::offset_of!(cred, uid)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct cycle_data {
    pub ptr: *mut core::ffi::c_void, // offset=0
    pub val: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for cycle_data {}
const _: [(); 16] = [(); core::mem::size_of::<cycle_data>()];
const _: [(); 8] = [(); core::mem::align_of::<cycle_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(cycle_data, ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(cycle_data, val)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dcvs_freq {
    pub ib: u32, // offset=0
    _pad_0: [u8; 4],
    pub hw_type: u32, // offset=8
}
unsafe impl Sync for dcvs_freq {}
const _: [(); 12] = [(); core::mem::size_of::<dcvs_freq>()];
const _: [(); 4] = [(); core::mem::align_of::<dcvs_freq>()];
const _: [(); 0] = [(); core::mem::offset_of!(dcvs_freq, ib)];
const _: [(); 8] = [(); core::mem::offset_of!(dcvs_freq, hw_type)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct deferred_work {
    pub private: *mut kgsl_process_private, // offset=0
    pub work: work_struct, // offset=8
}
unsafe impl Sync for deferred_work {}
const _: [(); 40] = [(); core::mem::size_of::<deferred_work>()];
const _: [(); 8] = [(); core::mem::align_of::<deferred_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(deferred_work, private)];
const _: [(); 8] = [(); core::mem::offset_of!(deferred_work, work)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_ext_attribute {
    pub attr: device_attribute, // offset=0
    pub var: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for dev_ext_attribute {}
const _: [(); 40] = [(); core::mem::size_of::<dev_ext_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_ext_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(dev_ext_attribute, attr)];
const _: [(); 32] = [(); core::mem::offset_of!(dev_ext_attribute, var)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dev_pm_domain {
    _pad_0: [u8; 232],
}
unsafe impl Sync for dev_pm_domain {}
const _: [(); 232] = [(); core::mem::size_of::<dev_pm_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_domain>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_opp { _opaque: [u8; 0] }
unsafe impl Sync for dev_pm_opp {}

// kernel-abi | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dev_pm_ops {
    _pad_0: [u8; 16],
    pub suspend: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=16
    pub resume: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=24
    pub freeze: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=32
    pub thaw: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=40
    pub poweroff: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=48
    pub restore: Option<unsafe extern "C" fn(*mut device) -> i32>, // offset=56
    _pad_1: [u8; 120],
}
unsafe impl Sync for dev_pm_ops {}
const _: [(); 184] = [(); core::mem::size_of::<dev_pm_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_ops>()];
const _: [(); 16] = [(); core::mem::offset_of!(dev_pm_ops, suspend)];
const _: [(); 24] = [(); core::mem::offset_of!(dev_pm_ops, resume)];
const _: [(); 32] = [(); core::mem::offset_of!(dev_pm_ops, freeze)];
const _: [(); 40] = [(); core::mem::offset_of!(dev_pm_ops, thaw)];
const _: [(); 48] = [(); core::mem::offset_of!(dev_pm_ops, poweroff)];
const _: [(); 56] = [(); core::mem::offset_of!(dev_pm_ops, restore)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dev_pm_qos_request {
    _pad_0: [u8; 72],
}
unsafe impl Sync for dev_pm_qos_request {}
const _: [(); 72] = [(); core::mem::size_of::<dev_pm_qos_request>()];
const _: [(); 8] = [(); core::mem::align_of::<dev_pm_qos_request>()];

// kernel-abi | clang sizeof=1808 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct devfreq {
    _pad_0: [u8; 16],
    pub lock: mutex, // offset=16
    pub dev: device, // offset=40
    _pad_1: [u8; 944],
}
unsafe impl Sync for devfreq {}
const _: [(); 1808] = [(); core::mem::size_of::<devfreq>()];
const _: [(); 8] = [(); core::mem::align_of::<devfreq>()];
const _: [(); 16] = [(); core::mem::offset_of!(devfreq, lock)];
const _: [(); 40] = [(); core::mem::offset_of!(devfreq, dev)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct devfreq_dev_profile {
    pub initial_freq: u64, // offset=0
    pub polling_ms: u32, // offset=8
    _pad_0: [u8; 4],
    pub target: Option<unsafe extern "C" fn(*mut device, *mut u64, u32) -> i32>, // offset=16
    pub get_dev_status: Option<unsafe extern "C" fn(*mut device, *mut devfreq_dev_status) -> i32>, // offset=24
    pub get_cur_freq: Option<unsafe extern "C" fn(*mut device, *mut u64) -> i32>, // offset=32
    _pad_1: [u8; 8],
    pub freq_table: *mut u64, // offset=48
    pub max_state: u32, // offset=56
    _pad_2: [u8; 12],
}
unsafe impl Sync for devfreq_dev_profile {}
const _: [(); 72] = [(); core::mem::size_of::<devfreq_dev_profile>()];
const _: [(); 8] = [(); core::mem::align_of::<devfreq_dev_profile>()];
const _: [(); 0] = [(); core::mem::offset_of!(devfreq_dev_profile, initial_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(devfreq_dev_profile, polling_ms)];
const _: [(); 16] = [(); core::mem::offset_of!(devfreq_dev_profile, target)];
const _: [(); 24] = [(); core::mem::offset_of!(devfreq_dev_profile, get_dev_status)];
const _: [(); 32] = [(); core::mem::offset_of!(devfreq_dev_profile, get_cur_freq)];
const _: [(); 48] = [(); core::mem::offset_of!(devfreq_dev_profile, freq_table)];
const _: [(); 56] = [(); core::mem::offset_of!(devfreq_dev_profile, max_state)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct devfreq_dev_status {
    pub total_time: u64, // offset=0
    pub busy_time: u64, // offset=8
    pub current_frequency: u64, // offset=16
    pub private_data: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for devfreq_dev_status {}
const _: [(); 32] = [(); core::mem::size_of::<devfreq_dev_status>()];
const _: [(); 8] = [(); core::mem::align_of::<devfreq_dev_status>()];
const _: [(); 0] = [(); core::mem::offset_of!(devfreq_dev_status, total_time)];
const _: [(); 8] = [(); core::mem::offset_of!(devfreq_dev_status, busy_time)];
const _: [(); 16] = [(); core::mem::offset_of!(devfreq_dev_status, current_frequency)];
const _: [(); 24] = [(); core::mem::offset_of!(devfreq_dev_status, private_data)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct devfreq_msm_adreno_tz_data {
    _pad_0: [u8; 24],
    pub bin: __anon_rec_387ed8600246, // offset=24
    pub bus: __anon_rec_8e9b142a9546, // offset=48
    _pad_1: [u8; 5],
    pub disable_busy_time_burst: bool, // offset=149
    pub ctxt_aware_enable: bool, // offset=150
    _pad_2: [u8; 1],
    pub mod_percent: u32, // offset=152
    pub fast_bus_hint: bool, // offset=156
    _pad_3: [u8; 3],
}
unsafe impl Sync for devfreq_msm_adreno_tz_data {}
const _: [(); 160] = [(); core::mem::size_of::<devfreq_msm_adreno_tz_data>()];
const _: [(); 8] = [(); core::mem::align_of::<devfreq_msm_adreno_tz_data>()];
const _: [(); 24] = [(); core::mem::offset_of!(devfreq_msm_adreno_tz_data, bin)];
const _: [(); 48] = [(); core::mem::offset_of!(devfreq_msm_adreno_tz_data, bus)];
const _: [(); 149] = [(); core::mem::offset_of!(devfreq_msm_adreno_tz_data, disable_busy_time_burst)];
const _: [(); 150] = [(); core::mem::offset_of!(devfreq_msm_adreno_tz_data, ctxt_aware_enable)];
const _: [(); 152] = [(); core::mem::offset_of!(devfreq_msm_adreno_tz_data, mod_percent)];
const _: [(); 156] = [(); core::mem::offset_of!(devfreq_msm_adreno_tz_data, fast_bus_hint)];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    pub kobj: kobject, // offset=0
    pub parent: *mut device, // offset=64
    _pad_0: [u8; 488],
    pub pm_domain: *mut dev_pm_domain, // offset=560
    _pad_1: [u8; 40],
    pub dma_mask: *mut u64, // offset=608
    pub coherent_dma_mask: u64, // offset=616
    _pad_2: [u8; 16],
    pub dma_parms: *mut device_dma_parameters, // offset=640
    _pad_3: [u8; 64],
    pub of_node: *mut device_node, // offset=712
    _pad_4: [u8; 40],
    pub class: *const class, // offset=760
    _pad_5: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut device)>, // offset=776
    _pad_6: [u8; 40],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 0] = [(); core::mem::offset_of!(device, kobj)];
const _: [(); 64] = [(); core::mem::offset_of!(device, parent)];
const _: [(); 560] = [(); core::mem::offset_of!(device, pm_domain)];
const _: [(); 608] = [(); core::mem::offset_of!(device, dma_mask)];
const _: [(); 616] = [(); core::mem::offset_of!(device, coherent_dma_mask)];
const _: [(); 640] = [(); core::mem::offset_of!(device, dma_parms)];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];
const _: [(); 760] = [(); core::mem::offset_of!(device, class)];
const _: [(); 776] = [(); core::mem::offset_of!(device, release)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for device_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<device_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<device_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(device_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(device_attribute, store)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_dma_parameters {
    _pad_0: [u8; 16],
}
unsafe impl Sync for device_dma_parameters {}
const _: [(); 16] = [(); core::mem::size_of::<device_dma_parameters>()];
const _: [(); 8] = [(); core::mem::align_of::<device_dma_parameters>()];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 72],
    pub pm: *const dev_pm_ops, // offset=120
    _pad_2: [u8; 24],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];
const _: [(); 120] = [(); core::mem::offset_of!(device_driver, pm)];

// kernel-abi | clang sizeof=928 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_link {
    _pad_0: [u8; 928],
}
unsafe impl Sync for device_link {}
const _: [(); 928] = [(); core::mem::size_of::<device_link>()];
const _: [(); 8] = [(); core::mem::align_of::<device_link>()];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dispatcher_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut adreno_dispatcher, *mut dispatcher_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut adreno_dispatcher, *mut dispatcher_attribute, *const u8, u64) -> i64>, // offset=24
    pub max: u32, // offset=32
    _pad_0: [u8; 4],
    pub value: *mut u32, // offset=40
}
unsafe impl Sync for dispatcher_attribute {}
const _: [(); 48] = [(); core::mem::size_of::<dispatcher_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<dispatcher_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(dispatcher_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(dispatcher_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(dispatcher_attribute, store)];
const _: [(); 32] = [(); core::mem::offset_of!(dispatcher_attribute, max)];
const _: [(); 40] = [(); core::mem::offset_of!(dispatcher_attribute, value)];

// kernel-abi | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf {
    _pad_0: [u8; 8],
    pub file: *mut file, // offset=8
    _pad_1: [u8; 216],
}
unsafe impl Sync for dma_buf {}
const _: [(); 232] = [(); core::mem::size_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf>()];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf, file)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_buf_attachment {
    _pad_0: [u8; 8],
    pub dev: *mut device, // offset=8
    _pad_1: [u8; 48],
    pub dma_map_attrs: u64, // offset=64
}
unsafe impl Sync for dma_buf_attachment {}
const _: [(); 72] = [(); core::mem::size_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_buf_attachment>()];
const _: [(); 8] = [(); core::mem::offset_of!(dma_buf_attachment, dev)];
const _: [(); 64] = [(); core::mem::offset_of!(dma_buf_attachment, dma_map_attrs)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence {
    _pad_0: [u8; 8],
    pub ops: *const dma_fence_ops, // offset=8
    _pad_1: [u8; 16],
    pub context: u64, // offset=32
    pub seqno: u64, // offset=40
    pub flags: u64, // offset=48
    pub refcount: kref, // offset=56
    _pad_2: [u8; 4],
}
unsafe impl Sync for dma_fence {}
const _: [(); 64] = [(); core::mem::size_of::<dma_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence>()];
const _: [(); 8] = [(); core::mem::offset_of!(dma_fence, ops)];
const _: [(); 32] = [(); core::mem::offset_of!(dma_fence, context)];
const _: [(); 40] = [(); core::mem::offset_of!(dma_fence, seqno)];
const _: [(); 48] = [(); core::mem::offset_of!(dma_fence, flags)];
const _: [(); 56] = [(); core::mem::offset_of!(dma_fence, refcount)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_array {
    pub base: dma_fence, // offset=0
    pub num_fences: u32, // offset=64
    _pad_0: [u8; 4],
    pub fences: *mut *mut dma_fence, // offset=72
    _pad_1: [u8; 32],
}
unsafe impl Sync for dma_fence_array {}
const _: [(); 112] = [(); core::mem::size_of::<dma_fence_array>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_array>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_array, base)];
const _: [(); 64] = [(); core::mem::offset_of!(dma_fence_array, num_fences)];
const _: [(); 72] = [(); core::mem::offset_of!(dma_fence_array, fences)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_cb {
    pub node: list_head, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for dma_fence_cb {}
const _: [(); 24] = [(); core::mem::size_of::<dma_fence_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_cb, node)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dma_fence_ops {
    pub get_driver_name: Option<unsafe extern "C" fn(*mut dma_fence) -> *const u8>, // offset=0
    pub get_timeline_name: Option<unsafe extern "C" fn(*mut dma_fence) -> *const u8>, // offset=8
    pub enable_signaling: Option<unsafe extern "C" fn(*mut dma_fence) -> bool>, // offset=16
    pub signaled: Option<unsafe extern "C" fn(*mut dma_fence) -> bool>, // offset=24
    pub wait: Option<unsafe extern "C" fn(*mut dma_fence, bool, i64) -> i64>, // offset=32
    pub release: Option<unsafe extern "C" fn(*mut dma_fence)>, // offset=40
    _pad_0: [u8; 8],
}
unsafe impl Sync for dma_fence_ops {}
const _: [(); 56] = [(); core::mem::size_of::<dma_fence_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_fence_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(dma_fence_ops, get_driver_name)];
const _: [(); 8] = [(); core::mem::offset_of!(dma_fence_ops, get_timeline_name)];
const _: [(); 16] = [(); core::mem::offset_of!(dma_fence_ops, enable_signaling)];
const _: [(); 24] = [(); core::mem::offset_of!(dma_fence_ops, signaled)];
const _: [(); 32] = [(); core::mem::offset_of!(dma_fence_ops, wait)];
const _: [(); 40] = [(); core::mem::offset_of!(dma_fence_ops, release)];

// kernel-abi | clang sizeof=160 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dma_map_ops {
    _pad_0: [u8; 160],
}
unsafe impl Sync for dma_map_ops {}
const _: [(); 160] = [(); core::mem::size_of::<dma_map_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<dma_map_ops>()];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dmabuf_list_entry {
    pub firstpage: *mut page, // offset=0
    pub node: list_head, // offset=8
    pub dmabuf_list: list_head, // offset=24
}
unsafe impl Sync for dmabuf_list_entry {}
const _: [(); 40] = [(); core::mem::size_of::<dmabuf_list_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<dmabuf_list_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(dmabuf_list_entry, firstpage)];
const _: [(); 8] = [(); core::mem::offset_of!(dmabuf_list_entry, node)];
const _: [(); 24] = [(); core::mem::offset_of!(dmabuf_list_entry, dmabuf_list)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct dq_info {
    pub max_dq: u32, // offset=0
    pub base_dq_id: u32, // offset=4
    pub offset: u32, // offset=8
}
unsafe impl Sync for dq_info {}
const _: [(); 12] = [(); core::mem::size_of::<dq_info>()];
const _: [(); 4] = [(); core::mem::align_of::<dq_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(dq_info, max_dq)];
const _: [(); 4] = [(); core::mem::offset_of!(dq_info, base_dq_id)];
const _: [(); 8] = [(); core::mem::offset_of!(dq_info, offset)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct event_fence_info {
    pub fences: *mut fence_info, // offset=0
    pub num_fences: i32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for event_fence_info {}
const _: [(); 16] = [(); core::mem::size_of::<event_fence_info>()];
const _: [(); 8] = [(); core::mem::align_of::<event_fence_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(event_fence_info, fences)];
const _: [(); 8] = [(); core::mem::offset_of!(event_fence_info, num_fences)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct event_timeline_info {
    pub seqno: u64, // offset=0
    pub timeline: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for event_timeline_info {}
const _: [(); 16] = [(); core::mem::size_of::<event_timeline_info>()];
const _: [(); 8] = [(); core::mem::align_of::<event_timeline_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(event_timeline_info, seqno)];
const _: [(); 8] = [(); core::mem::offset_of!(event_timeline_info, timeline)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct fault_info {
    pub ctxt_id: u32, // offset=0
    pub policy: u32, // offset=4
    pub ts: u32, // offset=8
}
unsafe impl Sync for fault_info {}
const _: [(); 12] = [(); core::mem::size_of::<fault_info>()];
const _: [(); 1] = [(); core::mem::align_of::<fault_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(fault_info, ctxt_id)];
const _: [(); 4] = [(); core::mem::offset_of!(fault_info, policy)];
const _: [(); 8] = [(); core::mem::offset_of!(fault_info, ts)];

// module-local | clang sizeof=74 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fence_info {
    pub name: [u8; 74], // offset=0
}
unsafe impl Sync for fence_info {}
const _: [(); 74] = [(); core::mem::size_of::<fence_info>()];
const _: [(); 1] = [(); core::mem::align_of::<fence_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(fence_info, name)];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 16],
    pub f_mapping: *mut address_space, // offset=16
    pub private_data: *mut core::ffi::c_void, // offset=24
    _pad_1: [u8; 8],
    pub f_flags: u32, // offset=40
    _pad_2: [u8; 132],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];
const _: [(); 16] = [(); core::mem::offset_of!(file, f_mapping)];
const _: [(); 24] = [(); core::mem::offset_of!(file, private_data)];
const _: [(); 40] = [(); core::mem::offset_of!(file, f_flags)];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    pub owner: *mut module, // offset=0
    _pad_0: [u8; 8],
    pub llseek: Option<unsafe extern "C" fn(*mut file, i64, i32) -> i64>, // offset=16
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 40],
    pub unlocked_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=80
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>, // offset=88
    pub mmap: Option<unsafe extern "C" fn(*mut file, *mut vm_area_struct) -> i32>, // offset=96
    pub open: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=104
    _pad_2: [u8; 8],
    pub release: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>, // offset=120
    _pad_3: [u8; 24],
    pub get_unmapped_area: Option<unsafe extern "C" fn(*mut file, u64, u64, u64, u64) -> u64>, // offset=152
    _pad_4: [u8; 120],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(file_operations, owner)];
const _: [(); 16] = [(); core::mem::offset_of!(file_operations, llseek)];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];
const _: [(); 80] = [(); core::mem::offset_of!(file_operations, unlocked_ioctl)];
const _: [(); 88] = [(); core::mem::offset_of!(file_operations, compat_ioctl)];
const _: [(); 96] = [(); core::mem::offset_of!(file_operations, mmap)];
const _: [(); 104] = [(); core::mem::offset_of!(file_operations, open)];
const _: [(); 120] = [(); core::mem::offset_of!(file_operations, release)];
const _: [(); 152] = [(); core::mem::offset_of!(file_operations, get_unmapped_area)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct firmware {
    pub size: u64, // offset=0
    pub data: *const u8, // offset=8
    _pad_0: [u8; 8],
}
unsafe impl Sync for firmware {}
const _: [(); 24] = [(); core::mem::size_of::<firmware>()];
const _: [(); 8] = [(); core::mem::align_of::<firmware>()];
const _: [(); 0] = [(); core::mem::offset_of!(firmware, size)];
const _: [(); 8] = [(); core::mem::offset_of!(firmware, data)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct flag_entry {
    pub mask: u64, // offset=0
    pub str: *const u8, // offset=8
}
unsafe impl Sync for flag_entry {}
const _: [(); 16] = [(); core::mem::size_of::<flag_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<flag_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(flag_entry, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(flag_entry, str)];

// kernel-abi | clang sizeof=256 align=16 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct folio {
    pub page: page, // offset=0
    _pad_0: [u8; 192],
}
unsafe impl Sync for folio {}
impl folio {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_lru(this: *mut Self) -> *mut list_head {
        (this as *mut u8).add(8) as *mut list_head
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_lru(this: *const Self) -> list_head {
        core::ptr::read_unaligned((this as *const u8).add(8) as *const list_head)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_lru(this: *mut Self, __val: list_head) {
        core::ptr::write_unaligned((this as *mut u8).add(8) as *mut list_head, __val);
    }
}
const _: [(); 256] = [(); core::mem::size_of::<folio>()];
const _: [(); 16] = [(); core::mem::align_of::<folio>()];
const _: [(); 0] = [(); core::mem::offset_of!(folio, page)];

// kernel-abi | clang sizeof=256 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct folio_batch {
    _pad_0: [u8; 256],
}
unsafe impl Sync for folio_batch {}
const _: [(); 256] = [(); core::mem::size_of::<folio_batch>()];
const _: [(); 8] = [(); core::mem::align_of::<folio_batch>()];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_cluster_registers {
    pub cluster_id: i32, // offset=0
    pub pipe_id: i32, // offset=4
    pub context_id: i32, // offset=8
    _pad_0: [u8; 4],
    pub regs: *const u32, // offset=16
    pub sel: *const gen7_sel_reg, // offset=24
    pub offset: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for gen7_cluster_registers {}
const _: [(); 40] = [(); core::mem::size_of::<gen7_cluster_registers>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_cluster_registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_cluster_registers, cluster_id)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_cluster_registers, pipe_id)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_cluster_registers, context_id)];
const _: [(); 16] = [(); core::mem::offset_of!(gen7_cluster_registers, regs)];
const _: [(); 24] = [(); core::mem::offset_of!(gen7_cluster_registers, sel)];
const _: [(); 32] = [(); core::mem::offset_of!(gen7_cluster_registers, offset)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_cp_indexed_reg {
    pub addr: u32, // offset=0
    pub data: u32, // offset=4
    pub size: u32, // offset=8
}
unsafe impl Sync for gen7_cp_indexed_reg {}
const _: [(); 12] = [(); core::mem::size_of::<gen7_cp_indexed_reg>()];
const _: [(); 4] = [(); core::mem::align_of::<gen7_cp_indexed_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_cp_indexed_reg, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_cp_indexed_reg, data)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_cp_indexed_reg, size)];

// module-local | clang sizeof=424 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_dcvs_table {
    pub gpu_level_num: u32, // offset=0
    pub gmu_level_num: u32, // offset=4
    pub gx_votes: [opp_gx_desc; 32], // offset=8
    pub cx_votes: [opp_desc; 4], // offset=392
}
unsafe impl Sync for gen7_dcvs_table {}
const _: [(); 424] = [(); core::mem::size_of::<gen7_dcvs_table>()];
const _: [(); 4] = [(); core::mem::align_of::<gen7_dcvs_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_dcvs_table, gpu_level_num)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_dcvs_table, gmu_level_num)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_dcvs_table, gx_votes)];
const _: [(); 392] = [(); core::mem::offset_of!(gen7_dcvs_table, cx_votes)];

// module-local | clang sizeof=19728 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_device {
    pub gmu: gen7_gmu_device, // offset=0
    pub adreno_dev: adreno_device, // offset=5160
    pub aperture: u32, // offset=19720
    pub ext_pwrup_list_len: u16, // offset=19724
    _pad_0: [u8; 2],
}
unsafe impl Sync for gen7_device {}
const _: [(); 19728] = [(); core::mem::size_of::<gen7_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_device, gmu)];
const _: [(); 5160] = [(); core::mem::offset_of!(gen7_device, adreno_dev)];
const _: [(); 19720] = [(); core::mem::offset_of!(gen7_device, aperture)];
const _: [(); 19724] = [(); core::mem::offset_of!(gen7_device, ext_pwrup_list_len)];

// module-local | clang sizeof=5160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_gmu_device {
    pub ver: __anon_rec_430c4a2e4580, // offset=0
    pub irq: i32, // offset=20
    pub fw_image: *const firmware, // offset=24
    pub dump_mem: *mut kgsl_memdesc, // offset=32
    pub gmu_log: *mut kgsl_memdesc, // offset=40
    pub gmu_init_scratch: *mut kgsl_memdesc, // offset=48
    pub gpu_boot_scratch: *mut kgsl_memdesc, // offset=56
    pub vrb: *mut kgsl_memdesc, // offset=64
    pub trace: kgsl_gmu_trace, // offset=72
    pub hfi: gen7_hfi, // offset=88
    pub clks: *mut clk_bulk_data, // offset=1048
    pub num_clks: i32, // offset=1056
    pub idle_level: u32, // offset=1060
    pub freqs: [u32; 2], // offset=1064
    pub vlvls: [u32; 2], // offset=1072
    pub mailbox: kgsl_mailbox, // offset=1080
    pub gmu_globals: [kgsl_memdesc; 16], // offset=1144
    pub global_entries: u32, // offset=4472
    _pad_0: [u8; 4],
    pub vma: *mut gmu_vma_entry, // offset=4480
    pub num_vmas: u32, // offset=4488
    pub log_wptr_retention: u32, // offset=4492
    pub cm3_fault: atomic_t, // offset=4496
    _pad_1: [u8; 4],
    pub itcm_shadow: *mut core::ffi::c_void, // offset=4504
    pub flags: u64, // offset=4512
    pub rscc_virt: *mut core::ffi::c_void, // offset=4520
    pub log_stream_enable: bool, // offset=4528
    _pad_2: [u8; 3],
    pub log_group_mask: u32, // offset=4532
    pub log_kobj: kobject, // offset=4536
    pub perf_ddr_bw: u32, // offset=4600
    _pad_3: [u8; 4],
    pub rdpm_cx_virt: *mut core::ffi::c_void, // offset=4608
    pub rdpm_mx_virt: *mut core::ffi::c_void, // offset=4616
    pub pdc_cfg_base: *mut core::ffi::c_void, // offset=4624
    pub num_oob_perfcntr: u32, // offset=4632
    pub acd_debug_val: u32, // offset=4636
    pub stats_enable: bool, // offset=4640
    _pad_4: [u8; 3],
    pub stats_mask: u32, // offset=4644
    pub stats_interval: u32, // offset=4648
    _pad_5: [u8; 4],
    pub stats_kobj: kobject, // offset=4656
    pub cp_init_hdr: u32, // offset=4720
    pub switch_to_unsec_hdr: u32, // offset=4724
    pub dcvs_table: gen7_dcvs_table, // offset=4728
    pub cur_freq: u32, // offset=5152
    _pad_6: [u8; 4],
}
unsafe impl Sync for gen7_gmu_device {}
const _: [(); 5160] = [(); core::mem::size_of::<gen7_gmu_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_gmu_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_gmu_device, ver)];
const _: [(); 20] = [(); core::mem::offset_of!(gen7_gmu_device, irq)];
const _: [(); 24] = [(); core::mem::offset_of!(gen7_gmu_device, fw_image)];
const _: [(); 32] = [(); core::mem::offset_of!(gen7_gmu_device, dump_mem)];
const _: [(); 40] = [(); core::mem::offset_of!(gen7_gmu_device, gmu_log)];
const _: [(); 48] = [(); core::mem::offset_of!(gen7_gmu_device, gmu_init_scratch)];
const _: [(); 56] = [(); core::mem::offset_of!(gen7_gmu_device, gpu_boot_scratch)];
const _: [(); 64] = [(); core::mem::offset_of!(gen7_gmu_device, vrb)];
const _: [(); 72] = [(); core::mem::offset_of!(gen7_gmu_device, trace)];
const _: [(); 88] = [(); core::mem::offset_of!(gen7_gmu_device, hfi)];
const _: [(); 1048] = [(); core::mem::offset_of!(gen7_gmu_device, clks)];
const _: [(); 1056] = [(); core::mem::offset_of!(gen7_gmu_device, num_clks)];
const _: [(); 1060] = [(); core::mem::offset_of!(gen7_gmu_device, idle_level)];
const _: [(); 1064] = [(); core::mem::offset_of!(gen7_gmu_device, freqs)];
const _: [(); 1072] = [(); core::mem::offset_of!(gen7_gmu_device, vlvls)];
const _: [(); 1080] = [(); core::mem::offset_of!(gen7_gmu_device, mailbox)];
const _: [(); 1144] = [(); core::mem::offset_of!(gen7_gmu_device, gmu_globals)];
const _: [(); 4472] = [(); core::mem::offset_of!(gen7_gmu_device, global_entries)];
const _: [(); 4480] = [(); core::mem::offset_of!(gen7_gmu_device, vma)];
const _: [(); 4488] = [(); core::mem::offset_of!(gen7_gmu_device, num_vmas)];
const _: [(); 4492] = [(); core::mem::offset_of!(gen7_gmu_device, log_wptr_retention)];
const _: [(); 4496] = [(); core::mem::offset_of!(gen7_gmu_device, cm3_fault)];
const _: [(); 4504] = [(); core::mem::offset_of!(gen7_gmu_device, itcm_shadow)];
const _: [(); 4512] = [(); core::mem::offset_of!(gen7_gmu_device, flags)];
const _: [(); 4520] = [(); core::mem::offset_of!(gen7_gmu_device, rscc_virt)];
const _: [(); 4528] = [(); core::mem::offset_of!(gen7_gmu_device, log_stream_enable)];
const _: [(); 4532] = [(); core::mem::offset_of!(gen7_gmu_device, log_group_mask)];
const _: [(); 4536] = [(); core::mem::offset_of!(gen7_gmu_device, log_kobj)];
const _: [(); 4600] = [(); core::mem::offset_of!(gen7_gmu_device, perf_ddr_bw)];
const _: [(); 4608] = [(); core::mem::offset_of!(gen7_gmu_device, rdpm_cx_virt)];
const _: [(); 4616] = [(); core::mem::offset_of!(gen7_gmu_device, rdpm_mx_virt)];
const _: [(); 4624] = [(); core::mem::offset_of!(gen7_gmu_device, pdc_cfg_base)];
const _: [(); 4632] = [(); core::mem::offset_of!(gen7_gmu_device, num_oob_perfcntr)];
const _: [(); 4636] = [(); core::mem::offset_of!(gen7_gmu_device, acd_debug_val)];
const _: [(); 4640] = [(); core::mem::offset_of!(gen7_gmu_device, stats_enable)];
const _: [(); 4644] = [(); core::mem::offset_of!(gen7_gmu_device, stats_mask)];
const _: [(); 4648] = [(); core::mem::offset_of!(gen7_gmu_device, stats_interval)];
const _: [(); 4656] = [(); core::mem::offset_of!(gen7_gmu_device, stats_kobj)];
const _: [(); 4720] = [(); core::mem::offset_of!(gen7_gmu_device, cp_init_hdr)];
const _: [(); 4724] = [(); core::mem::offset_of!(gen7_gmu_device, switch_to_unsec_hdr)];
const _: [(); 4728] = [(); core::mem::offset_of!(gen7_gmu_device, dcvs_table)];
const _: [(); 5152] = [(); core::mem::offset_of!(gen7_gmu_device, cur_freq)];

// module-local | clang sizeof=328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_gpudev {
    pub base: adreno_gpudev, // offset=0
    pub hfi_probe: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=304
    pub hfi_remove: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=312
    pub handle_watchdog: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=320
}
unsafe impl Sync for gen7_gpudev {}
const _: [(); 328] = [(); core::mem::size_of::<gen7_gpudev>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_gpudev>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_gpudev, base)];
const _: [(); 304] = [(); core::mem::offset_of!(gen7_gpudev, hfi_probe)];
const _: [(); 312] = [(); core::mem::offset_of!(gen7_gpudev, hfi_remove)];
const _: [(); 320] = [(); core::mem::offset_of!(gen7_gpudev, handle_watchdog)];

// module-local | clang sizeof=960 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_hfi {
    pub irq: i32, // offset=0
    pub seqnum: atomic_t, // offset=4
    pub hfi_mem: *mut kgsl_memdesc, // offset=8
    pub bw_table: hfi_bwtable_cmd, // offset=16
    pub acd_table: hfi_acd_table_cmd, // offset=656
    pub cmdq_lock: spinlock, // offset=932
    pub wb_set_record_bitmask: [u64; 3], // offset=936
}
unsafe impl Sync for gen7_hfi {}
const _: [(); 960] = [(); core::mem::size_of::<gen7_hfi>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_hfi>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_hfi, irq)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_hfi, seqnum)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_hfi, hfi_mem)];
const _: [(); 16] = [(); core::mem::offset_of!(gen7_hfi, bw_table)];
const _: [(); 656] = [(); core::mem::offset_of!(gen7_hfi, acd_table)];
const _: [(); 932] = [(); core::mem::offset_of!(gen7_hfi, cmdq_lock)];
const _: [(); 936] = [(); core::mem::offset_of!(gen7_hfi, wb_set_record_bitmask)];

// module-local | clang sizeof=21568 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_hwsched_device {
    pub gen7_dev: gen7_device, // offset=0
    pub hwsched_hfi: gen7_hwsched_hfi, // offset=19728
}
unsafe impl Sync for gen7_hwsched_device {}
const _: [(); 21568] = [(); core::mem::size_of::<gen7_hwsched_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_hwsched_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_hwsched_device, gen7_dev)];
const _: [(); 19728] = [(); core::mem::offset_of!(gen7_hwsched_device, hwsched_hfi)];

// module-local | clang sizeof=1840 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_hwsched_hfi {
    pub mem_alloc_table: [hfi_mem_alloc_entry; 32], // offset=0
    pub mem_alloc_entries: u32, // offset=1536
    pub irq_mask: u32, // offset=1540
    pub msglock: rwlock, // offset=1544
    pub msglist: list_head, // offset=1552
    pub f2h_task: *mut task_struct, // offset=1568
    pub f2h_wq: wait_queue_head, // offset=1576
    pub big_ib: *mut kgsl_memdesc, // offset=1600
    pub big_ib_recurring: *mut kgsl_memdesc, // offset=1608
    pub perfctr_scratch: *mut kgsl_memdesc, // offset=1616
    pub msgq_mutex: mutex, // offset=1624
    pub hw_fence: __anon_rec_71e2944c9f56, // offset=1648
    pub hw_fence_timer: timer_list, // offset=1712
    pub hw_fence_ws: work_struct, // offset=1752
    pub detached_hw_fence_list: list_head, // offset=1784
    pub defer_hw_fence_work: kthread_work, // offset=1800
}
unsafe impl Sync for gen7_hwsched_hfi {}
const _: [(); 1840] = [(); core::mem::size_of::<gen7_hwsched_hfi>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_hwsched_hfi>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_hwsched_hfi, mem_alloc_table)];
const _: [(); 1536] = [(); core::mem::offset_of!(gen7_hwsched_hfi, mem_alloc_entries)];
const _: [(); 1540] = [(); core::mem::offset_of!(gen7_hwsched_hfi, irq_mask)];
const _: [(); 1544] = [(); core::mem::offset_of!(gen7_hwsched_hfi, msglock)];
const _: [(); 1552] = [(); core::mem::offset_of!(gen7_hwsched_hfi, msglist)];
const _: [(); 1568] = [(); core::mem::offset_of!(gen7_hwsched_hfi, f2h_task)];
const _: [(); 1576] = [(); core::mem::offset_of!(gen7_hwsched_hfi, f2h_wq)];
const _: [(); 1600] = [(); core::mem::offset_of!(gen7_hwsched_hfi, big_ib)];
const _: [(); 1608] = [(); core::mem::offset_of!(gen7_hwsched_hfi, big_ib_recurring)];
const _: [(); 1616] = [(); core::mem::offset_of!(gen7_hwsched_hfi, perfctr_scratch)];
const _: [(); 1624] = [(); core::mem::offset_of!(gen7_hwsched_hfi, msgq_mutex)];
const _: [(); 1648] = [(); core::mem::offset_of!(gen7_hwsched_hfi, hw_fence)];
const _: [(); 1712] = [(); core::mem::offset_of!(gen7_hwsched_hfi, hw_fence_timer)];
const _: [(); 1752] = [(); core::mem::offset_of!(gen7_hwsched_hfi, hw_fence_ws)];
const _: [(); 1784] = [(); core::mem::offset_of!(gen7_hwsched_hfi, detached_hw_fence_list)];
const _: [(); 1800] = [(); core::mem::offset_of!(gen7_hwsched_hfi, defer_hw_fence_work)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_protected_regs {
    pub reg: u32, // offset=0
    pub start: u32, // offset=4
    pub end: u32, // offset=8
    pub noaccess: u32, // offset=12
}
unsafe impl Sync for gen7_protected_regs {}
const _: [(); 16] = [(); core::mem::size_of::<gen7_protected_regs>()];
const _: [(); 4] = [(); core::mem::align_of::<gen7_protected_regs>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_protected_regs, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_protected_regs, start)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_protected_regs, end)];
const _: [(); 12] = [(); core::mem::offset_of!(gen7_protected_regs, noaccess)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_pwrup_extlist {
    pub offset: u32, // offset=0
    pub pipelines: u32, // offset=4
}
unsafe impl Sync for gen7_pwrup_extlist {}
const _: [(); 8] = [(); core::mem::size_of::<gen7_pwrup_extlist>()];
const _: [(); 4] = [(); core::mem::align_of::<gen7_pwrup_extlist>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_pwrup_extlist, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_pwrup_extlist, pipelines)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_reg_list {
    pub regs: *const u32, // offset=0
    pub sel: *const gen7_sel_reg, // offset=8
    pub offset: u64, // offset=16
}
unsafe impl Sync for gen7_reg_list {}
const _: [(); 24] = [(); core::mem::size_of::<gen7_reg_list>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_reg_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_reg_list, regs)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_reg_list, sel)];
const _: [(); 16] = [(); core::mem::offset_of!(gen7_reg_list, offset)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_sel_reg {
    pub host_reg: u32, // offset=0
    pub cd_reg: u32, // offset=4
    pub val: u32, // offset=8
}
unsafe impl Sync for gen7_sel_reg {}
const _: [(); 12] = [(); core::mem::size_of::<gen7_sel_reg>()];
const _: [(); 4] = [(); core::mem::align_of::<gen7_sel_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_sel_reg, host_reg)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_sel_reg, cd_reg)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_sel_reg, val)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_shader_block {
    pub statetype: u32, // offset=0
    pub size: u32, // offset=4
    pub num_sps: u32, // offset=8
    pub num_usptps: u32, // offset=12
    pub pipeid: u32, // offset=16
    pub location: u32, // offset=20
    pub offset: u64, // offset=24
}
unsafe impl Sync for gen7_shader_block {}
const _: [(); 32] = [(); core::mem::size_of::<gen7_shader_block>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_shader_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_shader_block, statetype)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_shader_block, size)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_shader_block, num_sps)];
const _: [(); 12] = [(); core::mem::offset_of!(gen7_shader_block, num_usptps)];
const _: [(); 16] = [(); core::mem::offset_of!(gen7_shader_block, pipeid)];
const _: [(); 20] = [(); core::mem::offset_of!(gen7_shader_block, location)];
const _: [(); 24] = [(); core::mem::offset_of!(gen7_shader_block, offset)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_shader_block_info {
    pub block: *mut gen7_shader_block, // offset=0
    pub sp_id: u32, // offset=8
    pub usptp: u32, // offset=12
    pub bank: u32, // offset=16
    _pad_0: [u8; 4],
    pub offset: u64, // offset=24
}
unsafe impl Sync for gen7_shader_block_info {}
const _: [(); 32] = [(); core::mem::size_of::<gen7_shader_block_info>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_shader_block_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_shader_block_info, block)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_shader_block_info, sp_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gen7_shader_block_info, usptp)];
const _: [(); 16] = [(); core::mem::offset_of!(gen7_shader_block_info, bank)];
const _: [(); 24] = [(); core::mem::offset_of!(gen7_shader_block_info, offset)];

// module-local | clang sizeof=184 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_snapshot_block_list {
    pub pre_crashdumper_regs: *const u32, // offset=0
    pub debugbus_blocks: *const u32, // offset=8
    pub debugbus_blocks_len: u64, // offset=16
    pub gbif_debugbus_blocks: *const u32, // offset=24
    pub gbif_debugbus_blocks_len: u64, // offset=32
    pub cx_debugbus_blocks: *const u32, // offset=40
    pub cx_debugbus_blocks_len: u64, // offset=48
    pub external_core_regs: *mut *const u32, // offset=56
    pub num_external_core_regs: u64, // offset=64
    pub gmu_regs: *const u32, // offset=72
    pub gmu_gx_regs: *const u32, // offset=80
    pub rscc_regs: *const u32, // offset=88
    pub reg_list: *mut gen7_reg_list, // offset=96
    pub cx_misc_regs: *const u32, // offset=104
    pub shader_blocks: *mut gen7_shader_block, // offset=112
    pub num_shader_blocks: u64, // offset=120
    pub clusters: *mut gen7_cluster_registers, // offset=128
    pub num_clusters: u64, // offset=136
    pub sptp_clusters: *mut gen7_sptp_cluster_registers, // offset=144
    pub num_sptp_clusters: u64, // offset=152
    pub post_crashdumper_regs: *const u32, // offset=160
    pub index_registers: *mut gen7_cp_indexed_reg, // offset=168
    pub index_registers_len: u64, // offset=176
}
unsafe impl Sync for gen7_snapshot_block_list {}
const _: [(); 184] = [(); core::mem::size_of::<gen7_snapshot_block_list>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_snapshot_block_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_snapshot_block_list, pre_crashdumper_regs)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_snapshot_block_list, debugbus_blocks)];
const _: [(); 16] = [(); core::mem::offset_of!(gen7_snapshot_block_list, debugbus_blocks_len)];
const _: [(); 24] = [(); core::mem::offset_of!(gen7_snapshot_block_list, gbif_debugbus_blocks)];
const _: [(); 32] = [(); core::mem::offset_of!(gen7_snapshot_block_list, gbif_debugbus_blocks_len)];
const _: [(); 40] = [(); core::mem::offset_of!(gen7_snapshot_block_list, cx_debugbus_blocks)];
const _: [(); 48] = [(); core::mem::offset_of!(gen7_snapshot_block_list, cx_debugbus_blocks_len)];
const _: [(); 56] = [(); core::mem::offset_of!(gen7_snapshot_block_list, external_core_regs)];
const _: [(); 64] = [(); core::mem::offset_of!(gen7_snapshot_block_list, num_external_core_regs)];
const _: [(); 72] = [(); core::mem::offset_of!(gen7_snapshot_block_list, gmu_regs)];
const _: [(); 80] = [(); core::mem::offset_of!(gen7_snapshot_block_list, gmu_gx_regs)];
const _: [(); 88] = [(); core::mem::offset_of!(gen7_snapshot_block_list, rscc_regs)];
const _: [(); 96] = [(); core::mem::offset_of!(gen7_snapshot_block_list, reg_list)];
const _: [(); 104] = [(); core::mem::offset_of!(gen7_snapshot_block_list, cx_misc_regs)];
const _: [(); 112] = [(); core::mem::offset_of!(gen7_snapshot_block_list, shader_blocks)];
const _: [(); 120] = [(); core::mem::offset_of!(gen7_snapshot_block_list, num_shader_blocks)];
const _: [(); 128] = [(); core::mem::offset_of!(gen7_snapshot_block_list, clusters)];
const _: [(); 136] = [(); core::mem::offset_of!(gen7_snapshot_block_list, num_clusters)];
const _: [(); 144] = [(); core::mem::offset_of!(gen7_snapshot_block_list, sptp_clusters)];
const _: [(); 152] = [(); core::mem::offset_of!(gen7_snapshot_block_list, num_sptp_clusters)];
const _: [(); 160] = [(); core::mem::offset_of!(gen7_snapshot_block_list, post_crashdumper_regs)];
const _: [(); 168] = [(); core::mem::offset_of!(gen7_snapshot_block_list, index_registers)];
const _: [(); 176] = [(); core::mem::offset_of!(gen7_snapshot_block_list, index_registers_len)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_sptp_cluster_registers {
    pub cluster_id: i32, // offset=0
    pub statetype: i32, // offset=4
    pub pipe_id: i32, // offset=8
    pub context_id: i32, // offset=12
    pub location_id: i32, // offset=16
    _pad_0: [u8; 4],
    pub regs: *const u32, // offset=24
    pub regbase: u32, // offset=32
    pub offset: u32, // offset=36
}
unsafe impl Sync for gen7_sptp_cluster_registers {}
const _: [(); 40] = [(); core::mem::size_of::<gen7_sptp_cluster_registers>()];
const _: [(); 8] = [(); core::mem::align_of::<gen7_sptp_cluster_registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_sptp_cluster_registers, cluster_id)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_sptp_cluster_registers, statetype)];
const _: [(); 8] = [(); core::mem::offset_of!(gen7_sptp_cluster_registers, pipe_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gen7_sptp_cluster_registers, context_id)];
const _: [(); 16] = [(); core::mem::offset_of!(gen7_sptp_cluster_registers, location_id)];
const _: [(); 24] = [(); core::mem::offset_of!(gen7_sptp_cluster_registers, regs)];
const _: [(); 32] = [(); core::mem::offset_of!(gen7_sptp_cluster_registers, regbase)];
const _: [(); 36] = [(); core::mem::offset_of!(gen7_sptp_cluster_registers, offset)];

// module-local | clang sizeof=22 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen7_trace_buffer_info {
    pub dbgc_ctrl: u16, // offset=0
    pub segment: u16, // offset=2
    pub granularity: u16, // offset=4
    pub ping_blk: [u16; 4], // offset=6
    pub ping_idx: [u16; 4], // offset=14
}
unsafe impl Sync for gen7_trace_buffer_info {}
const _: [(); 22] = [(); core::mem::size_of::<gen7_trace_buffer_info>()];
const _: [(); 2] = [(); core::mem::align_of::<gen7_trace_buffer_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen7_trace_buffer_info, dbgc_ctrl)];
const _: [(); 2] = [(); core::mem::offset_of!(gen7_trace_buffer_info, segment)];
const _: [(); 4] = [(); core::mem::offset_of!(gen7_trace_buffer_info, granularity)];
const _: [(); 6] = [(); core::mem::offset_of!(gen7_trace_buffer_info, ping_blk)];
const _: [(); 14] = [(); core::mem::offset_of!(gen7_trace_buffer_info, ping_idx)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_cluster_registers {
    pub cluster_id: u32, // offset=0
    pub slice_region: u32, // offset=4
    pub pipe_id: u32, // offset=8
    pub context_id: u32, // offset=12
    pub regs: *const u32, // offset=16
    pub sel: *const sel_reg, // offset=24
    pub offset: u32, // offset=32
    _pad_0: [u8; 4],
}
unsafe impl Sync for gen8_cluster_registers {}
const _: [(); 40] = [(); core::mem::size_of::<gen8_cluster_registers>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_cluster_registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_cluster_registers, cluster_id)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_cluster_registers, slice_region)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_cluster_registers, pipe_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_cluster_registers, context_id)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_cluster_registers, regs)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_cluster_registers, sel)];
const _: [(); 32] = [(); core::mem::offset_of!(gen8_cluster_registers, offset)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_cluster_registers_info {
    pub cluster: *mut gen8_cluster_registers, // offset=0
    pub cluster_id: u32, // offset=8
    pub slice_id: u32, // offset=12
    pub pipe_id: u32, // offset=16
    pub context_id: u32, // offset=20
    pub offset: u64, // offset=24
}
unsafe impl Sync for gen8_cluster_registers_info {}
const _: [(); 32] = [(); core::mem::size_of::<gen8_cluster_registers_info>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_cluster_registers_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_cluster_registers_info, cluster)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_cluster_registers_info, cluster_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_cluster_registers_info, slice_id)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_cluster_registers_info, pipe_id)];
const _: [(); 20] = [(); core::mem::offset_of!(gen8_cluster_registers_info, context_id)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_cluster_registers_info, offset)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_cp_indexed_reg {
    pub addr: u32, // offset=0
    pub data: u32, // offset=4
    pub slice_region: u32, // offset=8
    pub pipe_id: u32, // offset=12
    pub size: u32, // offset=16
}
unsafe impl Sync for gen8_cp_indexed_reg {}
const _: [(); 20] = [(); core::mem::size_of::<gen8_cp_indexed_reg>()];
const _: [(); 4] = [(); core::mem::align_of::<gen8_cp_indexed_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_cp_indexed_reg, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_cp_indexed_reg, data)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_cp_indexed_reg, slice_region)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_cp_indexed_reg, pipe_id)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_cp_indexed_reg, size)];

// module-local | clang sizeof=424 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_dcvs_table {
    pub gpu_level_num: u32, // offset=0
    pub gmu_level_num: u32, // offset=4
    pub gx_votes: [opp_gx_desc; 32], // offset=8
    pub cx_votes: [opp_desc; 4], // offset=392
}
unsafe impl Sync for gen8_dcvs_table {}
const _: [(); 424] = [(); core::mem::size_of::<gen8_dcvs_table>()];
const _: [(); 4] = [(); core::mem::align_of::<gen8_dcvs_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_dcvs_table, gpu_level_num)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_dcvs_table, gmu_level_num)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_dcvs_table, gx_votes)];
const _: [(); 392] = [(); core::mem::offset_of!(gen8_dcvs_table, cx_votes)];

// module-local | clang sizeof=19704 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_device {
    pub gmu: gen8_gmu_device, // offset=0
    pub adreno_dev: adreno_device, // offset=5096
    pub aperture: u32, // offset=19656
    pub ext_pwrup_list_len: u16, // offset=19660
    _pad_0: [u8; 2],
    pub nc_overrides: *mut gen8_nonctxt_overrides, // offset=19664
    pub nc_mutex: mutex, // offset=19672
    pub nc_overrides_enabled: bool, // offset=19696
    _pad_1: [u8; 7],
}
unsafe impl Sync for gen8_device {}
const _: [(); 19704] = [(); core::mem::size_of::<gen8_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_device, gmu)];
const _: [(); 5096] = [(); core::mem::offset_of!(gen8_device, adreno_dev)];
const _: [(); 19656] = [(); core::mem::offset_of!(gen8_device, aperture)];
const _: [(); 19660] = [(); core::mem::offset_of!(gen8_device, ext_pwrup_list_len)];
const _: [(); 19664] = [(); core::mem::offset_of!(gen8_device, nc_overrides)];
const _: [(); 19672] = [(); core::mem::offset_of!(gen8_device, nc_mutex)];
const _: [(); 19696] = [(); core::mem::offset_of!(gen8_device, nc_overrides_enabled)];

// module-local | clang sizeof=5096 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_gmu_device {
    pub ver: __anon_rec_f71b46e9ad7e, // offset=0
    pub irq: i32, // offset=20
    pub fw_image: *const firmware, // offset=24
    pub dump_mem: *mut kgsl_memdesc, // offset=32
    pub gmu_log: *mut kgsl_memdesc, // offset=40
    pub vrb: *mut kgsl_memdesc, // offset=48
    pub trace: kgsl_gmu_trace, // offset=56
    pub gmu_init_scratch: *mut kgsl_memdesc, // offset=72
    pub gpu_boot_scratch: *mut kgsl_memdesc, // offset=80
    pub hfi: gen8_hfi, // offset=88
    pub clks: *mut clk_bulk_data, // offset=1048
    pub num_clks: i32, // offset=1056
    pub idle_level: u32, // offset=1060
    pub freqs: [u32; 2], // offset=1064
    pub vlvls: [u32; 2], // offset=1072
    pub qmp: *mut qmp, // offset=1080
    pub gmu_globals: [kgsl_memdesc; 16], // offset=1088
    pub global_entries: u32, // offset=4416
    _pad_0: [u8; 4],
    pub vma: *mut gmu_vma_entry, // offset=4424
    pub num_vmas: u32, // offset=4432
    pub log_wptr_retention: u32, // offset=4436
    pub cm3_fault: atomic_t, // offset=4440
    _pad_1: [u8; 4],
    pub itcm_shadow: *mut core::ffi::c_void, // offset=4448
    pub flags: u64, // offset=4456
    pub rscc_virt: *mut core::ffi::c_void, // offset=4464
    pub log_stream_enable: bool, // offset=4472
    _pad_2: [u8; 3],
    pub log_group_mask: u32, // offset=4476
    pub log_kobj: kobject, // offset=4480
    pub perf_ddr_bw: u32, // offset=4544
    _pad_3: [u8; 4],
    pub rdpm_cx_virt: *mut core::ffi::c_void, // offset=4552
    pub rdpm_mx_virt: *mut core::ffi::c_void, // offset=4560
    pub num_oob_perfcntr: u32, // offset=4568
    pub acd_debug_val: u32, // offset=4572
    pub stats_enable: bool, // offset=4576
    _pad_4: [u8; 3],
    pub stats_mask: u32, // offset=4580
    pub stats_interval: u32, // offset=4584
    _pad_5: [u8; 4],
    pub stats_kobj: kobject, // offset=4592
    pub cp_init_hdr: u32, // offset=4656
    pub switch_to_unsec_hdr: u32, // offset=4660
    pub dcvs_table: gen8_dcvs_table, // offset=4664
    pub cur_freq: u32, // offset=5088
    _pad_6: [u8; 4],
}
unsafe impl Sync for gen8_gmu_device {}
const _: [(); 5096] = [(); core::mem::size_of::<gen8_gmu_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_gmu_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_gmu_device, ver)];
const _: [(); 20] = [(); core::mem::offset_of!(gen8_gmu_device, irq)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_gmu_device, fw_image)];
const _: [(); 32] = [(); core::mem::offset_of!(gen8_gmu_device, dump_mem)];
const _: [(); 40] = [(); core::mem::offset_of!(gen8_gmu_device, gmu_log)];
const _: [(); 48] = [(); core::mem::offset_of!(gen8_gmu_device, vrb)];
const _: [(); 56] = [(); core::mem::offset_of!(gen8_gmu_device, trace)];
const _: [(); 72] = [(); core::mem::offset_of!(gen8_gmu_device, gmu_init_scratch)];
const _: [(); 80] = [(); core::mem::offset_of!(gen8_gmu_device, gpu_boot_scratch)];
const _: [(); 88] = [(); core::mem::offset_of!(gen8_gmu_device, hfi)];
const _: [(); 1048] = [(); core::mem::offset_of!(gen8_gmu_device, clks)];
const _: [(); 1056] = [(); core::mem::offset_of!(gen8_gmu_device, num_clks)];
const _: [(); 1060] = [(); core::mem::offset_of!(gen8_gmu_device, idle_level)];
const _: [(); 1064] = [(); core::mem::offset_of!(gen8_gmu_device, freqs)];
const _: [(); 1072] = [(); core::mem::offset_of!(gen8_gmu_device, vlvls)];
const _: [(); 1080] = [(); core::mem::offset_of!(gen8_gmu_device, qmp)];
const _: [(); 1088] = [(); core::mem::offset_of!(gen8_gmu_device, gmu_globals)];
const _: [(); 4416] = [(); core::mem::offset_of!(gen8_gmu_device, global_entries)];
const _: [(); 4424] = [(); core::mem::offset_of!(gen8_gmu_device, vma)];
const _: [(); 4432] = [(); core::mem::offset_of!(gen8_gmu_device, num_vmas)];
const _: [(); 4436] = [(); core::mem::offset_of!(gen8_gmu_device, log_wptr_retention)];
const _: [(); 4440] = [(); core::mem::offset_of!(gen8_gmu_device, cm3_fault)];
const _: [(); 4448] = [(); core::mem::offset_of!(gen8_gmu_device, itcm_shadow)];
const _: [(); 4456] = [(); core::mem::offset_of!(gen8_gmu_device, flags)];
const _: [(); 4464] = [(); core::mem::offset_of!(gen8_gmu_device, rscc_virt)];
const _: [(); 4472] = [(); core::mem::offset_of!(gen8_gmu_device, log_stream_enable)];
const _: [(); 4476] = [(); core::mem::offset_of!(gen8_gmu_device, log_group_mask)];
const _: [(); 4480] = [(); core::mem::offset_of!(gen8_gmu_device, log_kobj)];
const _: [(); 4544] = [(); core::mem::offset_of!(gen8_gmu_device, perf_ddr_bw)];
const _: [(); 4552] = [(); core::mem::offset_of!(gen8_gmu_device, rdpm_cx_virt)];
const _: [(); 4560] = [(); core::mem::offset_of!(gen8_gmu_device, rdpm_mx_virt)];
const _: [(); 4568] = [(); core::mem::offset_of!(gen8_gmu_device, num_oob_perfcntr)];
const _: [(); 4572] = [(); core::mem::offset_of!(gen8_gmu_device, acd_debug_val)];
const _: [(); 4576] = [(); core::mem::offset_of!(gen8_gmu_device, stats_enable)];
const _: [(); 4580] = [(); core::mem::offset_of!(gen8_gmu_device, stats_mask)];
const _: [(); 4584] = [(); core::mem::offset_of!(gen8_gmu_device, stats_interval)];
const _: [(); 4592] = [(); core::mem::offset_of!(gen8_gmu_device, stats_kobj)];
const _: [(); 4656] = [(); core::mem::offset_of!(gen8_gmu_device, cp_init_hdr)];
const _: [(); 4660] = [(); core::mem::offset_of!(gen8_gmu_device, switch_to_unsec_hdr)];
const _: [(); 4664] = [(); core::mem::offset_of!(gen8_gmu_device, dcvs_table)];
const _: [(); 5088] = [(); core::mem::offset_of!(gen8_gmu_device, cur_freq)];

// module-local | clang sizeof=328 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_gpudev {
    pub base: adreno_gpudev, // offset=0
    pub hfi_probe: Option<unsafe extern "C" fn(*mut adreno_device) -> i32>, // offset=304
    pub hfi_remove: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=312
    pub handle_watchdog: Option<unsafe extern "C" fn(*mut adreno_device)>, // offset=320
}
unsafe impl Sync for gen8_gpudev {}
const _: [(); 328] = [(); core::mem::size_of::<gen8_gpudev>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_gpudev>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_gpudev, base)];
const _: [(); 304] = [(); core::mem::offset_of!(gen8_gpudev, hfi_probe)];
const _: [(); 312] = [(); core::mem::offset_of!(gen8_gpudev, hfi_remove)];
const _: [(); 320] = [(); core::mem::offset_of!(gen8_gpudev, handle_watchdog)];

// module-local | clang sizeof=960 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_hfi {
    pub irq: i32, // offset=0
    pub seqnum: atomic_t, // offset=4
    pub hfi_mem: *mut kgsl_memdesc, // offset=8
    pub bw_table: hfi_bwtable_cmd, // offset=16
    pub acd_table: hfi_acd_table_cmd, // offset=656
    pub cmdq_lock: spinlock, // offset=932
    pub wb_set_record_bitmask: [u64; 3], // offset=936
}
unsafe impl Sync for gen8_hfi {}
const _: [(); 960] = [(); core::mem::size_of::<gen8_hfi>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_hfi>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_hfi, irq)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_hfi, seqnum)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_hfi, hfi_mem)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_hfi, bw_table)];
const _: [(); 656] = [(); core::mem::offset_of!(gen8_hfi, acd_table)];
const _: [(); 932] = [(); core::mem::offset_of!(gen8_hfi, cmdq_lock)];
const _: [(); 936] = [(); core::mem::offset_of!(gen8_hfi, wb_set_record_bitmask)];

// module-local | clang sizeof=21544 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_hwsched_device {
    pub gen8_dev: gen8_device, // offset=0
    pub hwsched_hfi: gen8_hwsched_hfi, // offset=19704
}
unsafe impl Sync for gen8_hwsched_device {}
const _: [(); 21544] = [(); core::mem::size_of::<gen8_hwsched_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_hwsched_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_hwsched_device, gen8_dev)];
const _: [(); 19704] = [(); core::mem::offset_of!(gen8_hwsched_device, hwsched_hfi)];

// module-local | clang sizeof=1840 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_hwsched_hfi {
    pub mem_alloc_table: [hfi_mem_alloc_entry; 32], // offset=0
    pub mem_alloc_entries: u32, // offset=1536
    pub irq_mask: u32, // offset=1540
    pub msglock: rwlock, // offset=1544
    pub msglist: list_head, // offset=1552
    pub f2h_task: *mut task_struct, // offset=1568
    pub f2h_wq: wait_queue_head, // offset=1576
    pub big_ib: *mut kgsl_memdesc, // offset=1600
    pub big_ib_recurring: *mut kgsl_memdesc, // offset=1608
    pub msgq_mutex: mutex, // offset=1616
    pub hw_fence: __anon_rec_4a555a08889e, // offset=1640
    pub hw_fence_timer: timer_list, // offset=1712
    pub hw_fence_ws: work_struct, // offset=1752
    pub detached_hw_fence_list: list_head, // offset=1784
    pub defer_hw_fence_work: kthread_work, // offset=1800
}
unsafe impl Sync for gen8_hwsched_hfi {}
const _: [(); 1840] = [(); core::mem::size_of::<gen8_hwsched_hfi>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_hwsched_hfi>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_hwsched_hfi, mem_alloc_table)];
const _: [(); 1536] = [(); core::mem::offset_of!(gen8_hwsched_hfi, mem_alloc_entries)];
const _: [(); 1540] = [(); core::mem::offset_of!(gen8_hwsched_hfi, irq_mask)];
const _: [(); 1544] = [(); core::mem::offset_of!(gen8_hwsched_hfi, msglock)];
const _: [(); 1552] = [(); core::mem::offset_of!(gen8_hwsched_hfi, msglist)];
const _: [(); 1568] = [(); core::mem::offset_of!(gen8_hwsched_hfi, f2h_task)];
const _: [(); 1576] = [(); core::mem::offset_of!(gen8_hwsched_hfi, f2h_wq)];
const _: [(); 1600] = [(); core::mem::offset_of!(gen8_hwsched_hfi, big_ib)];
const _: [(); 1608] = [(); core::mem::offset_of!(gen8_hwsched_hfi, big_ib_recurring)];
const _: [(); 1616] = [(); core::mem::offset_of!(gen8_hwsched_hfi, msgq_mutex)];
const _: [(); 1640] = [(); core::mem::offset_of!(gen8_hwsched_hfi, hw_fence)];
const _: [(); 1712] = [(); core::mem::offset_of!(gen8_hwsched_hfi, hw_fence_timer)];
const _: [(); 1752] = [(); core::mem::offset_of!(gen8_hwsched_hfi, hw_fence_ws)];
const _: [(); 1784] = [(); core::mem::offset_of!(gen8_hwsched_hfi, detached_hw_fence_list)];
const _: [(); 1800] = [(); core::mem::offset_of!(gen8_hwsched_hfi, defer_hw_fence_work)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_nonctxt_overrides {
    pub offset: u32, // offset=0
    pub pipelines: u32, // offset=4
    pub val: u32, // offset=8
    pub set: bool, // offset=12
    _pad_0: [u8; 3],
    pub list_type: u32, // offset=16
}
unsafe impl Sync for gen8_nonctxt_overrides {}
const _: [(); 20] = [(); core::mem::size_of::<gen8_nonctxt_overrides>()];
const _: [(); 4] = [(); core::mem::align_of::<gen8_nonctxt_overrides>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_nonctxt_overrides, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_nonctxt_overrides, pipelines)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_nonctxt_overrides, val)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_nonctxt_overrides, set)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_nonctxt_overrides, list_type)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_nonctxt_regs {
    pub offset: u32, // offset=0
    pub val: u32, // offset=4
    pub pipelines: u32, // offset=8
}
unsafe impl Sync for gen8_nonctxt_regs {}
const _: [(); 12] = [(); core::mem::size_of::<gen8_nonctxt_regs>()];
const _: [(); 4] = [(); core::mem::align_of::<gen8_nonctxt_regs>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_nonctxt_regs, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_nonctxt_regs, val)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_nonctxt_regs, pipelines)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_protected_regs {
    pub reg: u32, // offset=0
    pub start: u32, // offset=4
    pub end: u32, // offset=8
    pub noaccess: u32, // offset=12
}
unsafe impl Sync for gen8_protected_regs {}
const _: [(); 16] = [(); core::mem::size_of::<gen8_protected_regs>()];
const _: [(); 4] = [(); core::mem::align_of::<gen8_protected_regs>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_protected_regs, reg)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_protected_regs, start)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_protected_regs, end)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_protected_regs, noaccess)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_pwrup_extlist {
    pub offset: u32, // offset=0
    pub pipelines: u32, // offset=4
}
unsafe impl Sync for gen8_pwrup_extlist {}
const _: [(); 8] = [(); core::mem::size_of::<gen8_pwrup_extlist>()];
const _: [(); 4] = [(); core::mem::align_of::<gen8_pwrup_extlist>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_pwrup_extlist, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_pwrup_extlist, pipelines)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_reg_list {
    pub slice_region: u32, // offset=0
    _pad_0: [u8; 4],
    pub regs: *const u32, // offset=8
    pub sel: *const sel_reg, // offset=16
    pub offset: u64, // offset=24
}
unsafe impl Sync for gen8_reg_list {}
const _: [(); 32] = [(); core::mem::size_of::<gen8_reg_list>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_reg_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_reg_list, slice_region)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_reg_list, regs)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_reg_list, sel)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_reg_list, offset)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_reg_list_info {
    pub regs: *mut gen8_reg_list, // offset=0
    pub cluster_id: u32, // offset=8
    pub slice_id: u32, // offset=12
    pub pipe_id: u32, // offset=16
    pub sp_id: u32, // offset=20
    pub usptp_id: u32, // offset=24
    pub context_id: u32, // offset=28
    pub offset: u64, // offset=32
}
unsafe impl Sync for gen8_reg_list_info {}
const _: [(); 40] = [(); core::mem::size_of::<gen8_reg_list_info>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_reg_list_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_reg_list_info, regs)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_reg_list_info, cluster_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_reg_list_info, slice_id)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_reg_list_info, pipe_id)];
const _: [(); 20] = [(); core::mem::offset_of!(gen8_reg_list_info, sp_id)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_reg_list_info, usptp_id)];
const _: [(); 28] = [(); core::mem::offset_of!(gen8_reg_list_info, context_id)];
const _: [(); 32] = [(); core::mem::offset_of!(gen8_reg_list_info, offset)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_shader_block {
    pub statetype: u32, // offset=0
    pub size: u32, // offset=4
    pub num_sps: u32, // offset=8
    pub num_usptps: u32, // offset=12
    pub pipeid: u32, // offset=16
    pub location: u32, // offset=20
    pub slice_region: u32, // offset=24
    pub num_ctx: u32, // offset=28
    pub offset: u64, // offset=32
}
unsafe impl Sync for gen8_shader_block {}
const _: [(); 40] = [(); core::mem::size_of::<gen8_shader_block>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_shader_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_shader_block, statetype)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_shader_block, size)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_shader_block, num_sps)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_shader_block, num_usptps)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_shader_block, pipeid)];
const _: [(); 20] = [(); core::mem::offset_of!(gen8_shader_block, location)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_shader_block, slice_region)];
const _: [(); 28] = [(); core::mem::offset_of!(gen8_shader_block, num_ctx)];
const _: [(); 32] = [(); core::mem::offset_of!(gen8_shader_block, offset)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_shader_block_info {
    pub block: *mut gen8_shader_block, // offset=0
    pub sp_id: u32, // offset=8
    pub usptp: u32, // offset=12
    pub slice_id: u32, // offset=16
    pub location_id: u32, // offset=20
    pub context_id: u32, // offset=24
    pub bank: u32, // offset=28
    pub offset: u64, // offset=32
}
unsafe impl Sync for gen8_shader_block_info {}
const _: [(); 40] = [(); core::mem::size_of::<gen8_shader_block_info>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_shader_block_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_shader_block_info, block)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_shader_block_info, sp_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_shader_block_info, usptp)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_shader_block_info, slice_id)];
const _: [(); 20] = [(); core::mem::offset_of!(gen8_shader_block_info, location_id)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_shader_block_info, context_id)];
const _: [(); 28] = [(); core::mem::offset_of!(gen8_shader_block_info, bank)];
const _: [(); 32] = [(); core::mem::offset_of!(gen8_shader_block_info, offset)];

// module-local | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_snapshot_block_list {
    pub pre_crashdumper_regs: *mut gen8_reg_list, // offset=0
    pub num_pre_crashdumper_regs: u64, // offset=8
    pub debugbus_blocks: *const u32, // offset=16
    pub debugbus_blocks_len: u64, // offset=24
    pub gbif_debugbus_blocks: *const u32, // offset=32
    pub gbif_debugbus_blocks_len: u64, // offset=40
    pub cx_debugbus_blocks: *const u32, // offset=48
    pub cx_debugbus_blocks_len: u64, // offset=56
    pub external_core_regs: *mut *const u32, // offset=64
    pub num_external_core_regs: u64, // offset=72
    pub gmu_cx_unsliced_regs: *const u32, // offset=80
    pub gmu_gx_regs: *mut gen8_reg_list, // offset=88
    pub num_gmu_gx_regs: u64, // offset=96
    pub rscc_regs: *const u32, // offset=104
    pub reg_list: *mut gen8_reg_list, // offset=112
    pub cx_misc_regs: *const u32, // offset=120
    pub shader_blocks: *mut gen8_shader_block, // offset=128
    pub num_shader_blocks: u64, // offset=136
    pub cp_clusters: *mut gen8_cluster_registers, // offset=144
    pub num_cp_clusters: u64, // offset=152
    pub clusters: *mut gen8_cluster_registers, // offset=160
    pub num_clusters: u64, // offset=168
    pub sptp_clusters: *mut gen8_sptp_cluster_registers, // offset=176
    pub num_sptp_clusters: u64, // offset=184
    pub post_crashdumper_regs: *const u32, // offset=192
    pub index_registers: *mut gen8_cp_indexed_reg, // offset=200
    pub index_registers_len: u64, // offset=208
    pub mempool_index_registers: *mut gen8_cp_indexed_reg, // offset=216
    pub mempool_index_registers_len: u64, // offset=224
}
unsafe impl Sync for gen8_snapshot_block_list {}
const _: [(); 232] = [(); core::mem::size_of::<gen8_snapshot_block_list>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_snapshot_block_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_snapshot_block_list, pre_crashdumper_regs)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_snapshot_block_list, num_pre_crashdumper_regs)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_snapshot_block_list, debugbus_blocks)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_snapshot_block_list, debugbus_blocks_len)];
const _: [(); 32] = [(); core::mem::offset_of!(gen8_snapshot_block_list, gbif_debugbus_blocks)];
const _: [(); 40] = [(); core::mem::offset_of!(gen8_snapshot_block_list, gbif_debugbus_blocks_len)];
const _: [(); 48] = [(); core::mem::offset_of!(gen8_snapshot_block_list, cx_debugbus_blocks)];
const _: [(); 56] = [(); core::mem::offset_of!(gen8_snapshot_block_list, cx_debugbus_blocks_len)];
const _: [(); 64] = [(); core::mem::offset_of!(gen8_snapshot_block_list, external_core_regs)];
const _: [(); 72] = [(); core::mem::offset_of!(gen8_snapshot_block_list, num_external_core_regs)];
const _: [(); 80] = [(); core::mem::offset_of!(gen8_snapshot_block_list, gmu_cx_unsliced_regs)];
const _: [(); 88] = [(); core::mem::offset_of!(gen8_snapshot_block_list, gmu_gx_regs)];
const _: [(); 96] = [(); core::mem::offset_of!(gen8_snapshot_block_list, num_gmu_gx_regs)];
const _: [(); 104] = [(); core::mem::offset_of!(gen8_snapshot_block_list, rscc_regs)];
const _: [(); 112] = [(); core::mem::offset_of!(gen8_snapshot_block_list, reg_list)];
const _: [(); 120] = [(); core::mem::offset_of!(gen8_snapshot_block_list, cx_misc_regs)];
const _: [(); 128] = [(); core::mem::offset_of!(gen8_snapshot_block_list, shader_blocks)];
const _: [(); 136] = [(); core::mem::offset_of!(gen8_snapshot_block_list, num_shader_blocks)];
const _: [(); 144] = [(); core::mem::offset_of!(gen8_snapshot_block_list, cp_clusters)];
const _: [(); 152] = [(); core::mem::offset_of!(gen8_snapshot_block_list, num_cp_clusters)];
const _: [(); 160] = [(); core::mem::offset_of!(gen8_snapshot_block_list, clusters)];
const _: [(); 168] = [(); core::mem::offset_of!(gen8_snapshot_block_list, num_clusters)];
const _: [(); 176] = [(); core::mem::offset_of!(gen8_snapshot_block_list, sptp_clusters)];
const _: [(); 184] = [(); core::mem::offset_of!(gen8_snapshot_block_list, num_sptp_clusters)];
const _: [(); 192] = [(); core::mem::offset_of!(gen8_snapshot_block_list, post_crashdumper_regs)];
const _: [(); 200] = [(); core::mem::offset_of!(gen8_snapshot_block_list, index_registers)];
const _: [(); 208] = [(); core::mem::offset_of!(gen8_snapshot_block_list, index_registers_len)];
const _: [(); 216] = [(); core::mem::offset_of!(gen8_snapshot_block_list, mempool_index_registers)];
const _: [(); 224] = [(); core::mem::offset_of!(gen8_snapshot_block_list, mempool_index_registers_len)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_sptp_cluster_registers {
    pub cluster_id: u32, // offset=0
    pub slice_region: u32, // offset=4
    pub num_sps: u32, // offset=8
    pub num_usptps: u32, // offset=12
    pub statetype: u32, // offset=16
    pub pipe_id: u32, // offset=20
    pub context_id: u32, // offset=24
    pub location_id: u32, // offset=28
    pub regs: *const u32, // offset=32
    pub regbase: u32, // offset=40
    pub offset: u32, // offset=44
}
unsafe impl Sync for gen8_sptp_cluster_registers {}
const _: [(); 48] = [(); core::mem::size_of::<gen8_sptp_cluster_registers>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_sptp_cluster_registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, cluster_id)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, slice_region)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, num_sps)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, num_usptps)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, statetype)];
const _: [(); 20] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, pipe_id)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, context_id)];
const _: [(); 28] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, location_id)];
const _: [(); 32] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, regs)];
const _: [(); 40] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, regbase)];
const _: [(); 44] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers, offset)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_sptp_cluster_registers_info {
    pub cluster: *mut gen8_sptp_cluster_registers, // offset=0
    pub cluster_id: u32, // offset=8
    pub slice_id: u32, // offset=12
    pub pipe_id: u32, // offset=16
    pub sp_id: u32, // offset=20
    pub usptp_id: u32, // offset=24
    pub location_id: u32, // offset=28
    pub context_id: u32, // offset=32
    pub statetype_id: u32, // offset=36
    pub offset: u64, // offset=40
}
unsafe impl Sync for gen8_sptp_cluster_registers_info {}
const _: [(); 48] = [(); core::mem::size_of::<gen8_sptp_cluster_registers_info>()];
const _: [(); 8] = [(); core::mem::align_of::<gen8_sptp_cluster_registers_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, cluster)];
const _: [(); 8] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, cluster_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, slice_id)];
const _: [(); 16] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, pipe_id)];
const _: [(); 20] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, sp_id)];
const _: [(); 24] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, usptp_id)];
const _: [(); 28] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, location_id)];
const _: [(); 32] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, context_id)];
const _: [(); 36] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, statetype_id)];
const _: [(); 40] = [(); core::mem::offset_of!(gen8_sptp_cluster_registers_info, offset)];

// module-local | clang sizeof=22 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gen8_trace_buffer_info {
    pub dbgc_ctrl: u16, // offset=0
    pub segment: u16, // offset=2
    pub granularity: u16, // offset=4
    pub ping_blk: [u16; 4], // offset=6
    pub ping_idx: [u16; 4], // offset=14
}
unsafe impl Sync for gen8_trace_buffer_info {}
const _: [(); 22] = [(); core::mem::size_of::<gen8_trace_buffer_info>()];
const _: [(); 2] = [(); core::mem::align_of::<gen8_trace_buffer_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(gen8_trace_buffer_info, dbgc_ctrl)];
const _: [(); 2] = [(); core::mem::offset_of!(gen8_trace_buffer_info, segment)];
const _: [(); 4] = [(); core::mem::offset_of!(gen8_trace_buffer_info, granularity)];
const _: [(); 6] = [(); core::mem::offset_of!(gen8_trace_buffer_info, ping_blk)];
const _: [(); 14] = [(); core::mem::offset_of!(gen8_trace_buffer_info, ping_idx)];

// kernel-abi | clang sizeof=1408 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct generic_pm_domain {
    _pad_0: [u8; 1196],
    pub status: u32, // offset=1196
    _pad_1: [u8; 12],
    pub prepared_count: u32, // offset=1212
    _pad_2: [u8; 192],
}
unsafe impl Sync for generic_pm_domain {}
const _: [(); 1408] = [(); core::mem::size_of::<generic_pm_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<generic_pm_domain>()];
const _: [(); 1196] = [(); core::mem::offset_of!(generic_pm_domain, status)];
const _: [(); 1212] = [(); core::mem::offset_of!(generic_pm_domain, prepared_count)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gmu_block_header {
    pub addr: u32, // offset=0
    pub size: u32, // offset=4
    pub r#type: u32, // offset=8
    pub value: u32, // offset=12
}
unsafe impl Sync for gmu_block_header {}
const _: [(); 16] = [(); core::mem::size_of::<gmu_block_header>()];
const _: [(); 4] = [(); core::mem::align_of::<gmu_block_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(gmu_block_header, addr)];
const _: [(); 4] = [(); core::mem::offset_of!(gmu_block_header, size)];
const _: [(); 8] = [(); core::mem::offset_of!(gmu_block_header, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(gmu_block_header, value)];

// module-local | clang sizeof=48 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gmu_context_queue_header {
    pub version: u32, // offset=0
    pub start_addr: u32, // offset=4
    pub queue_size: u32, // offset=8
    pub out_fence_ts: u32, // offset=12
    pub sync_obj_ts: u32, // offset=16
    pub read_index: u32, // offset=20
    pub write_index: u32, // offset=24
    pub hw_fence_buffer_va: u32, // offset=28
    pub hw_fence_buffer_size: u32, // offset=32
    pub unused1: u32, // offset=36
    pub unused2: u32, // offset=40
    pub unused3: u32, // offset=44
}
unsafe impl Sync for gmu_context_queue_header {}
const _: [(); 48] = [(); core::mem::size_of::<gmu_context_queue_header>()];
const _: [(); 1] = [(); core::mem::align_of::<gmu_context_queue_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(gmu_context_queue_header, version)];
const _: [(); 4] = [(); core::mem::offset_of!(gmu_context_queue_header, start_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(gmu_context_queue_header, queue_size)];
const _: [(); 12] = [(); core::mem::offset_of!(gmu_context_queue_header, out_fence_ts)];
const _: [(); 16] = [(); core::mem::offset_of!(gmu_context_queue_header, sync_obj_ts)];
const _: [(); 20] = [(); core::mem::offset_of!(gmu_context_queue_header, read_index)];
const _: [(); 24] = [(); core::mem::offset_of!(gmu_context_queue_header, write_index)];
const _: [(); 28] = [(); core::mem::offset_of!(gmu_context_queue_header, hw_fence_buffer_va)];
const _: [(); 32] = [(); core::mem::offset_of!(gmu_context_queue_header, hw_fence_buffer_size)];
const _: [(); 36] = [(); core::mem::offset_of!(gmu_context_queue_header, unused1)];
const _: [(); 40] = [(); core::mem::offset_of!(gmu_context_queue_header, unused2)];
const _: [(); 44] = [(); core::mem::offset_of!(gmu_context_queue_header, unused3)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gmu_core_device {
    pub ptr: *mut core::ffi::c_void, // offset=0
    pub dev_ops: *const gmu_dev_ops, // offset=8
    pub flags: u64, // offset=16
    pub gf_panic: u32, // offset=24
    _pad_0: [u8; 4],
    pub pdev: *mut platform_device, // offset=32
    pub domain: *mut iommu_domain, // offset=40
}
unsafe impl Sync for gmu_core_device {}
const _: [(); 48] = [(); core::mem::size_of::<gmu_core_device>()];
const _: [(); 8] = [(); core::mem::align_of::<gmu_core_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(gmu_core_device, ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(gmu_core_device, dev_ops)];
const _: [(); 16] = [(); core::mem::offset_of!(gmu_core_device, flags)];
const _: [(); 24] = [(); core::mem::offset_of!(gmu_core_device, gf_panic)];
const _: [(); 32] = [(); core::mem::offset_of!(gmu_core_device, pdev)];
const _: [(); 40] = [(); core::mem::offset_of!(gmu_core_device, domain)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gmu_dev_ops {
    pub oob_set: Option<unsafe extern "C" fn(*mut kgsl_device, u32) -> i32>, // offset=0
    pub oob_clear: Option<unsafe extern "C" fn(*mut kgsl_device, u32)>, // offset=8
    pub ifpc_store: Option<unsafe extern "C" fn(*mut kgsl_device, u32) -> i32>, // offset=16
    pub ifpc_isenabled: Option<unsafe extern "C" fn(*mut kgsl_device) -> u32>, // offset=24
    pub cooperative_reset: Option<unsafe extern "C" fn(*mut kgsl_device)>, // offset=32
    pub wait_for_active_transition: Option<unsafe extern "C" fn(*mut kgsl_device) -> i32>, // offset=40
    pub scales_bandwidth: Option<unsafe extern "C" fn(*mut kgsl_device) -> bool>, // offset=48
    pub acd_set: Option<unsafe extern "C" fn(*mut kgsl_device, bool) -> i32>, // offset=56
    pub bcl_sid_set: Option<unsafe extern "C" fn(*mut kgsl_device, u32, u64) -> i32>, // offset=64
    pub bcl_sid_get: Option<unsafe extern "C" fn(*mut kgsl_device, u32) -> u64>, // offset=72
    pub force_first_boot: Option<unsafe extern "C" fn(*mut kgsl_device)>, // offset=80
    pub send_nmi: Option<unsafe extern "C" fn(*mut kgsl_device, bool, u32)>, // offset=88
}
unsafe impl Sync for gmu_dev_ops {}
const _: [(); 96] = [(); core::mem::size_of::<gmu_dev_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<gmu_dev_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(gmu_dev_ops, oob_set)];
const _: [(); 8] = [(); core::mem::offset_of!(gmu_dev_ops, oob_clear)];
const _: [(); 16] = [(); core::mem::offset_of!(gmu_dev_ops, ifpc_store)];
const _: [(); 24] = [(); core::mem::offset_of!(gmu_dev_ops, ifpc_isenabled)];
const _: [(); 32] = [(); core::mem::offset_of!(gmu_dev_ops, cooperative_reset)];
const _: [(); 40] = [(); core::mem::offset_of!(gmu_dev_ops, wait_for_active_transition)];
const _: [(); 48] = [(); core::mem::offset_of!(gmu_dev_ops, scales_bandwidth)];
const _: [(); 56] = [(); core::mem::offset_of!(gmu_dev_ops, acd_set)];
const _: [(); 64] = [(); core::mem::offset_of!(gmu_dev_ops, bcl_sid_set)];
const _: [(); 72] = [(); core::mem::offset_of!(gmu_dev_ops, bcl_sid_get)];
const _: [(); 80] = [(); core::mem::offset_of!(gmu_dev_ops, force_first_boot)];
const _: [(); 88] = [(); core::mem::offset_of!(gmu_dev_ops, send_nmi)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gmu_mem_type_desc {
    pub memdesc: *mut kgsl_memdesc, // offset=0
    pub r#type: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for gmu_mem_type_desc {}
const _: [(); 16] = [(); core::mem::size_of::<gmu_mem_type_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<gmu_mem_type_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(gmu_mem_type_desc, memdesc)];
const _: [(); 8] = [(); core::mem::offset_of!(gmu_mem_type_desc, r#type)];

// module-local | clang sizeof=48 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gmu_trace_header {
    pub magic: u32, // offset=0
    pub metadata: u32, // offset=4
    pub threshold: u32, // offset=8
    pub size: u32, // offset=12
    pub read_index: u32, // offset=16
    pub write_index: u32, // offset=20
    pub payload_offset: u32, // offset=24
    pub payload_size: u32, // offset=28
    pub cookie: u64, // offset=32
    pub timeout: u32, // offset=40
    pub log_type: u32, // offset=44
}
unsafe impl Sync for gmu_trace_header {}
const _: [(); 48] = [(); core::mem::size_of::<gmu_trace_header>()];
const _: [(); 1] = [(); core::mem::align_of::<gmu_trace_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(gmu_trace_header, magic)];
const _: [(); 4] = [(); core::mem::offset_of!(gmu_trace_header, metadata)];
const _: [(); 8] = [(); core::mem::offset_of!(gmu_trace_header, threshold)];
const _: [(); 12] = [(); core::mem::offset_of!(gmu_trace_header, size)];
const _: [(); 16] = [(); core::mem::offset_of!(gmu_trace_header, read_index)];
const _: [(); 20] = [(); core::mem::offset_of!(gmu_trace_header, write_index)];
const _: [(); 24] = [(); core::mem::offset_of!(gmu_trace_header, payload_offset)];
const _: [(); 28] = [(); core::mem::offset_of!(gmu_trace_header, payload_size)];
const _: [(); 32] = [(); core::mem::offset_of!(gmu_trace_header, cookie)];
const _: [(); 40] = [(); core::mem::offset_of!(gmu_trace_header, timeout)];
const _: [(); 44] = [(); core::mem::offset_of!(gmu_trace_header, log_type)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gmu_trace_packet {
    pub hdr: u32, // offset=0
    pub trace_id: u32, // offset=4
    pub ticks: u64, // offset=8
    pub payload: [u32; 0], // offset=16
}
unsafe impl Sync for gmu_trace_packet {}
const _: [(); 16] = [(); core::mem::size_of::<gmu_trace_packet>()];
const _: [(); 1] = [(); core::mem::align_of::<gmu_trace_packet>()];
const _: [(); 0] = [(); core::mem::offset_of!(gmu_trace_packet, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(gmu_trace_packet, trace_id)];
const _: [(); 8] = [(); core::mem::offset_of!(gmu_trace_packet, ticks)];
const _: [(); 16] = [(); core::mem::offset_of!(gmu_trace_packet, payload)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gmu_vma_entry {
    pub start: u32, // offset=0
    pub size: u32, // offset=4
    pub next_va: u32, // offset=8
    pub lock: spinlock, // offset=12
    pub vma_root: rb_root, // offset=16
}
unsafe impl Sync for gmu_vma_entry {}
const _: [(); 24] = [(); core::mem::size_of::<gmu_vma_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<gmu_vma_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(gmu_vma_entry, start)];
const _: [(); 4] = [(); core::mem::offset_of!(gmu_vma_entry, size)];
const _: [(); 8] = [(); core::mem::offset_of!(gmu_vma_entry, next_va)];
const _: [(); 12] = [(); core::mem::offset_of!(gmu_vma_entry, lock)];
const _: [(); 16] = [(); core::mem::offset_of!(gmu_vma_entry, vma_root)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gmu_vma_node {
    pub node: rb_node, // offset=0
    pub va: u32, // offset=24
    pub size: u32, // offset=28
}
unsafe impl Sync for gmu_vma_node {}
const _: [(); 32] = [(); core::mem::size_of::<gmu_vma_node>()];
const _: [(); 8] = [(); core::mem::align_of::<gmu_vma_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(gmu_vma_node, node)];
const _: [(); 24] = [(); core::mem::offset_of!(gmu_vma_node, va)];
const _: [(); 28] = [(); core::mem::offset_of!(gmu_vma_node, size)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gpu_work_period {
    pub refcount: kref, // offset=0
    _pad_0: [u8; 4],
    pub list: list_head, // offset=8
    pub uid: u32, // offset=24
    _pad_1: [u8; 4],
    pub active: u64, // offset=32
    pub cmds: u32, // offset=40
    pub frames: atomic_t, // offset=44
    pub flags: u64, // offset=48
    pub active_cmds: atomic_t, // offset=56
    _pad_2: [u8; 4],
    pub defer_ws: work_struct, // offset=64
}
unsafe impl Sync for gpu_work_period {}
const _: [(); 96] = [(); core::mem::size_of::<gpu_work_period>()];
const _: [(); 8] = [(); core::mem::align_of::<gpu_work_period>()];
const _: [(); 0] = [(); core::mem::offset_of!(gpu_work_period, refcount)];
const _: [(); 8] = [(); core::mem::offset_of!(gpu_work_period, list)];
const _: [(); 24] = [(); core::mem::offset_of!(gpu_work_period, uid)];
const _: [(); 32] = [(); core::mem::offset_of!(gpu_work_period, active)];
const _: [(); 40] = [(); core::mem::offset_of!(gpu_work_period, cmds)];
const _: [(); 44] = [(); core::mem::offset_of!(gpu_work_period, frames)];
const _: [(); 48] = [(); core::mem::offset_of!(gpu_work_period, flags)];
const _: [(); 56] = [(); core::mem::offset_of!(gpu_work_period, active_cmds)];
const _: [(); 64] = [(); core::mem::offset_of!(gpu_work_period, defer_ws)];

// module-local | clang sizeof=276 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_acd_table_cmd {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub enable_by_level: u32, // offset=8
    pub stride: u32, // offset=12
    pub num_levels: u32, // offset=16
    pub data: [u32; 64], // offset=20
}
unsafe impl Sync for hfi_acd_table_cmd {}
const _: [(); 276] = [(); core::mem::size_of::<hfi_acd_table_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_acd_table_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_acd_table_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_acd_table_cmd, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_acd_table_cmd, enable_by_level)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_acd_table_cmd, stride)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_acd_table_cmd, num_levels)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_acd_table_cmd, data)];

// module-local | clang sizeof=640 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_bwtable_cmd {
    pub hdr: u32, // offset=0
    pub bw_level_num: u32, // offset=4
    pub cnoc_cmds_num: u32, // offset=8
    pub ddr_cmds_num: u32, // offset=12
    pub cnoc_wait_bitmask: u32, // offset=16
    pub ddr_wait_bitmask: u32, // offset=20
    pub cnoc_cmd_addrs: [u32; 6], // offset=24
    pub cnoc_cmd_data: [[u32; 6]; 2], // offset=48
    pub ddr_cmd_addrs: [u32; 8], // offset=96
    pub ddr_cmd_data: [[u32; 8]; 16], // offset=128
}
unsafe impl Sync for hfi_bwtable_cmd {}
const _: [(); 640] = [(); core::mem::size_of::<hfi_bwtable_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_bwtable_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_bwtable_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_bwtable_cmd, bw_level_num)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_bwtable_cmd, cnoc_cmds_num)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_bwtable_cmd, ddr_cmds_num)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_bwtable_cmd, cnoc_wait_bitmask)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_bwtable_cmd, ddr_wait_bitmask)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_bwtable_cmd, cnoc_cmd_addrs)];
const _: [(); 48] = [(); core::mem::offset_of!(hfi_bwtable_cmd, cnoc_cmd_data)];
const _: [(); 96] = [(); core::mem::offset_of!(hfi_bwtable_cmd, ddr_cmd_addrs)];
const _: [(); 128] = [(); core::mem::offset_of!(hfi_bwtable_cmd, ddr_cmd_data)];

// module-local | clang sizeof=56 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_clx_table_v2_cmd {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub domain: [clx_domain_v2; 2], // offset=8
}
unsafe impl Sync for hfi_clx_table_v2_cmd {}
const _: [(); 56] = [(); core::mem::size_of::<hfi_clx_table_v2_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_clx_table_v2_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_clx_table_v2_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_clx_table_v2_cmd, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_clx_table_v2_cmd, domain)];

// module-local | clang sizeof=36 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_context_bad_cmd {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub gc: fault_info, // offset=8
    pub lpac: fault_info, // offset=20
    pub error: u32, // offset=32
    pub payload: [u32; 0], // offset=36
}
unsafe impl Sync for hfi_context_bad_cmd {}
const _: [(); 36] = [(); core::mem::size_of::<hfi_context_bad_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_context_bad_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_context_bad_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_context_bad_cmd, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_context_bad_cmd, gc)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_context_bad_cmd, lpac)];
const _: [(); 32] = [(); core::mem::offset_of!(hfi_context_bad_cmd, error)];
const _: [(); 36] = [(); core::mem::offset_of!(hfi_context_bad_cmd, payload)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_context_bad_cmd_legacy {
    pub hdr: u32, // offset=0
    pub ctxt_id: u32, // offset=4
    pub policy: u32, // offset=8
    pub ts: u32, // offset=12
    pub error: u32, // offset=16
    pub payload: [u32; 0], // offset=20
}
unsafe impl Sync for hfi_context_bad_cmd_legacy {}
const _: [(); 20] = [(); core::mem::size_of::<hfi_context_bad_cmd_legacy>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_context_bad_cmd_legacy>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_context_bad_cmd_legacy, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_context_bad_cmd_legacy, ctxt_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_context_bad_cmd_legacy, policy)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_context_bad_cmd_legacy, ts)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_context_bad_cmd_legacy, error)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_context_bad_cmd_legacy, payload)];

// module-local | clang sizeof=40 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_context_pointers_cmd {
    pub hdr: u32, // offset=0
    pub ctxt_id: u32, // offset=4
    pub sop_addr: u64, // offset=8
    pub eop_addr: u64, // offset=16
    pub user_ctxt_record_addr: u64, // offset=24
    pub version: u32, // offset=32
    pub gmu_context_queue_addr: u32, // offset=36
}
unsafe impl Sync for hfi_context_pointers_cmd {}
const _: [(); 40] = [(); core::mem::size_of::<hfi_context_pointers_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_context_pointers_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_context_pointers_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_context_pointers_cmd, ctxt_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_context_pointers_cmd, sop_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_context_pointers_cmd, eop_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_context_pointers_cmd, user_ctxt_record_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(hfi_context_pointers_cmd, version)];
const _: [(); 36] = [(); core::mem::offset_of!(hfi_context_pointers_cmd, gmu_context_queue_addr)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_core_fw_start_cmd {
    pub hdr: u32, // offset=0
    pub handle: u32, // offset=4
}
unsafe impl Sync for hfi_core_fw_start_cmd {}
const _: [(); 8] = [(); core::mem::size_of::<hfi_core_fw_start_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_core_fw_start_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_core_fw_start_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_core_fw_start_cmd, handle)];

// module-local | clang sizeof=236 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_dcvstable_cmd {
    pub hdr: u32, // offset=0
    pub gpu_level_num: u32, // offset=4
    pub gmu_level_num: u32, // offset=8
    pub gx_votes: [opp_gx_desc; 16], // offset=12
    pub cx_votes: [opp_desc; 4], // offset=204
}
unsafe impl Sync for hfi_dcvstable_cmd {}
const _: [(); 236] = [(); core::mem::size_of::<hfi_dcvstable_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_dcvstable_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_dcvstable_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_dcvstable_cmd, gpu_level_num)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_dcvstable_cmd, gmu_level_num)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_dcvstable_cmd, gx_votes)];
const _: [(); 204] = [(); core::mem::offset_of!(hfi_dcvstable_cmd, cx_votes)];

// module-local | clang sizeof=172 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_dcvstable_v1_cmd {
    pub hdr: u32, // offset=0
    pub gpu_level_num: u32, // offset=4
    pub gmu_level_num: u32, // offset=8
    pub gx_votes: [opp_desc; 16], // offset=12
    pub cx_votes: [opp_desc; 4], // offset=140
}
unsafe impl Sync for hfi_dcvstable_v1_cmd {}
const _: [(); 172] = [(); core::mem::size_of::<hfi_dcvstable_v1_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_dcvstable_v1_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_dcvstable_v1_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_dcvstable_v1_cmd, gpu_level_num)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_dcvstable_v1_cmd, gmu_level_num)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_dcvstable_v1_cmd, gx_votes)];
const _: [(); 140] = [(); core::mem::offset_of!(hfi_dcvstable_v1_cmd, cx_votes)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_debug_cmd {
    pub hdr: u32, // offset=0
    pub r#type: u32, // offset=4
    pub timestamp: u32, // offset=8
    pub data: u32, // offset=12
}
unsafe impl Sync for hfi_debug_cmd {}
const _: [(); 16] = [(); core::mem::size_of::<hfi_debug_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_debug_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_debug_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_debug_cmd, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_debug_cmd, timestamp)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_debug_cmd, data)];

// module-local | clang sizeof=72 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_err_cmd {
    pub hdr: u32, // offset=0
    pub error_code: u32, // offset=4
    pub data: [u32; 16], // offset=8
}
unsafe impl Sync for hfi_err_cmd {}
const _: [(); 72] = [(); core::mem::size_of::<hfi_err_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_err_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_err_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_err_cmd, error_code)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_err_cmd, data)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_feature_ctrl_cmd {
    pub hdr: u32, // offset=0
    pub feature: u32, // offset=4
    pub enable: u32, // offset=8
    pub data: u32, // offset=12
}
unsafe impl Sync for hfi_feature_ctrl_cmd {}
const _: [(); 16] = [(); core::mem::size_of::<hfi_feature_ctrl_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_feature_ctrl_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_feature_ctrl_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_feature_ctrl_cmd, feature)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_feature_ctrl_cmd, enable)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_feature_ctrl_cmd, data)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_fw_version_cmd {
    pub hdr: u32, // offset=0
    pub supported_ver: u32, // offset=4
}
unsafe impl Sync for hfi_fw_version_cmd {}
const _: [(); 8] = [(); core::mem::size_of::<hfi_fw_version_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_fw_version_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_fw_version_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_fw_version_cmd, supported_ver)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_get_value_cmd {
    pub hdr: u32, // offset=0
    pub r#type: u32, // offset=4
    pub subtype: u32, // offset=8
}
unsafe impl Sync for hfi_get_value_cmd {}
const _: [(); 12] = [(); core::mem::size_of::<hfi_get_value_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_get_value_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_get_value_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_get_value_cmd, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_get_value_cmd, subtype)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_gmu_cntr_register_cmd {
    pub hdr: u32, // offset=0
    pub group_id: u32, // offset=4
    pub countable: u32, // offset=8
}
unsafe impl Sync for hfi_gmu_cntr_register_cmd {}
const _: [(); 12] = [(); core::mem::size_of::<hfi_gmu_cntr_register_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_gmu_cntr_register_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_gmu_cntr_register_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_gmu_cntr_register_cmd, group_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_gmu_cntr_register_cmd, countable)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_gmu_cntr_register_reply_cmd {
    pub hdr: u32, // offset=0
    pub req_hdr: u32, // offset=4
    pub group_id: u32, // offset=8
    pub countable: u32, // offset=12
    pub cntr_lo: u32, // offset=16
    pub cntr_hi: u32, // offset=20
}
unsafe impl Sync for hfi_gmu_cntr_register_reply_cmd {}
const _: [(); 24] = [(); core::mem::size_of::<hfi_gmu_cntr_register_reply_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_gmu_cntr_register_reply_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_gmu_cntr_register_reply_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_gmu_cntr_register_reply_cmd, req_hdr)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_gmu_cntr_register_reply_cmd, group_id)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_gmu_cntr_register_reply_cmd, countable)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_gmu_cntr_register_reply_cmd, cntr_lo)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_gmu_cntr_register_reply_cmd, cntr_hi)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_gmu_cntr_release_cmd {
    pub hdr: u32, // offset=0
    pub group_id: u32, // offset=4
    pub countable: u32, // offset=8
}
unsafe impl Sync for hfi_gmu_cntr_release_cmd {}
const _: [(); 12] = [(); core::mem::size_of::<hfi_gmu_cntr_release_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_gmu_cntr_release_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_gmu_cntr_release_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_gmu_cntr_release_cmd, group_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_gmu_cntr_release_cmd, countable)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_gmu_init_cmd {
    pub hdr: u32, // offset=0
    pub seg_id: u32, // offset=4
    pub dbg_buffer_addr: u32, // offset=8
    pub dbg_buffer_size: u32, // offset=12
    pub boot_state: u32, // offset=16
}
unsafe impl Sync for hfi_gmu_init_cmd {}
const _: [(); 20] = [(); core::mem::size_of::<hfi_gmu_init_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_gmu_init_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_gmu_init_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_gmu_init_cmd, seg_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_gmu_init_cmd, dbg_buffer_addr)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_gmu_init_cmd, dbg_buffer_size)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_gmu_init_cmd, boot_state)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_gx_bw_perf_vote_cmd {
    pub hdr: u32, // offset=0
    pub ack_type: u32, // offset=4
    pub freq: u32, // offset=8
    pub bw: u32, // offset=12
}
unsafe impl Sync for hfi_gx_bw_perf_vote_cmd {}
const _: [(); 16] = [(); core::mem::size_of::<hfi_gx_bw_perf_vote_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_gx_bw_perf_vote_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_gx_bw_perf_vote_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_gx_bw_perf_vote_cmd, ack_type)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_gx_bw_perf_vote_cmd, freq)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_gx_bw_perf_vote_cmd, bw)];

// module-local | clang sizeof=48 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_hw_fence_info {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub gmu_ctxt_id: u32, // offset=8
    pub error: u32, // offset=12
    pub ctxt_id: u64, // offset=16
    pub ts: u64, // offset=24
    pub flags: u64, // offset=32
    pub hash_index: u64, // offset=40
}
unsafe impl Sync for hfi_hw_fence_info {}
const _: [(); 48] = [(); core::mem::size_of::<hfi_hw_fence_info>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_hw_fence_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_hw_fence_info, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_hw_fence_info, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_hw_fence_info, gmu_ctxt_id)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_hw_fence_info, error)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_hw_fence_info, ctxt_id)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_hw_fence_info, ts)];
const _: [(); 32] = [(); core::mem::offset_of!(hfi_hw_fence_info, flags)];
const _: [(); 40] = [(); core::mem::offset_of!(hfi_hw_fence_info, hash_index)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_issue_ib {
    pub addr: u64, // offset=0
    pub size: u32, // offset=8
}
unsafe impl Sync for hfi_issue_ib {}
const _: [(); 12] = [(); core::mem::size_of::<hfi_issue_ib>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_issue_ib>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_issue_ib, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_issue_ib, size)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_log_block {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub start_index: u32, // offset=8
    pub stop_index: u32, // offset=12
}
unsafe impl Sync for hfi_log_block {}
const _: [(); 16] = [(); core::mem::size_of::<hfi_log_block>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_log_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_log_block, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_log_block, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_log_block, start_index)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_log_block, stop_index)];

// module-local | clang sizeof=36 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_mem_alloc_desc {
    pub gpu_addr: u64, // offset=0
    pub flags: u32, // offset=8
    pub mem_kind: u32, // offset=12
    pub host_mem_handle: u32, // offset=16
    pub gmu_mem_handle: u32, // offset=20
    pub gmu_addr: u32, // offset=24
    pub size: u32, // offset=28
    pub align: u32, // offset=32
}
unsafe impl Sync for hfi_mem_alloc_desc {}
const _: [(); 36] = [(); core::mem::size_of::<hfi_mem_alloc_desc>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_mem_alloc_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_mem_alloc_desc, gpu_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_mem_alloc_desc, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_mem_alloc_desc, mem_kind)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_mem_alloc_desc, host_mem_handle)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_mem_alloc_desc, gmu_mem_handle)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_mem_alloc_desc, gmu_addr)];
const _: [(); 28] = [(); core::mem::offset_of!(hfi_mem_alloc_desc, size)];
const _: [(); 32] = [(); core::mem::offset_of!(hfi_mem_alloc_desc, align)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hfi_mem_alloc_entry {
    pub desc: hfi_mem_alloc_desc, // offset=0
    _pad_0: [u8; 4],
    pub md: *mut kgsl_memdesc, // offset=40
}
unsafe impl Sync for hfi_mem_alloc_entry {}
const _: [(); 48] = [(); core::mem::size_of::<hfi_mem_alloc_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<hfi_mem_alloc_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_mem_alloc_entry, desc)];
const _: [(); 40] = [(); core::mem::offset_of!(hfi_mem_alloc_entry, md)];

// module-local | clang sizeof=44 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_mem_alloc_reply_cmd {
    pub hdr: u32, // offset=0
    pub req_hdr: u32, // offset=4
    pub desc: hfi_mem_alloc_desc, // offset=8
}
unsafe impl Sync for hfi_mem_alloc_reply_cmd {}
const _: [(); 44] = [(); core::mem::size_of::<hfi_mem_alloc_reply_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_mem_alloc_reply_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_mem_alloc_reply_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_mem_alloc_reply_cmd, req_hdr)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_mem_alloc_reply_cmd, desc)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_prep_slumber_cmd {
    pub hdr: u32, // offset=0
    pub bw: u32, // offset=4
    pub freq: u32, // offset=8
}
unsafe impl Sync for hfi_prep_slumber_cmd {}
const _: [(); 12] = [(); core::mem::size_of::<hfi_prep_slumber_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_prep_slumber_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_prep_slumber_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_prep_slumber_cmd, bw)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_prep_slumber_cmd, freq)];

// module-local | clang sizeof=48 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_queue_header {
    pub status: u32, // offset=0
    pub start_addr: u32, // offset=4
    pub r#type: u32, // offset=8
    pub queue_size: u32, // offset=12
    pub msg_size: u32, // offset=16
    pub unused0: u32, // offset=20
    pub unused1: u32, // offset=24
    pub unused2: u32, // offset=28
    pub unused3: u32, // offset=32
    pub unused4: u32, // offset=36
    pub read_index: u32, // offset=40
    pub write_index: u32, // offset=44
}
unsafe impl Sync for hfi_queue_header {}
const _: [(); 48] = [(); core::mem::size_of::<hfi_queue_header>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_queue_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_queue_header, status)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_queue_header, start_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_queue_header, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_queue_header, queue_size)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_queue_header, msg_size)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_queue_header, unused0)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_queue_header, unused1)];
const _: [(); 28] = [(); core::mem::offset_of!(hfi_queue_header, unused2)];
const _: [(); 32] = [(); core::mem::offset_of!(hfi_queue_header, unused3)];
const _: [(); 36] = [(); core::mem::offset_of!(hfi_queue_header, unused4)];
const _: [(); 40] = [(); core::mem::offset_of!(hfi_queue_header, read_index)];
const _: [(); 44] = [(); core::mem::offset_of!(hfi_queue_header, write_index)];

// module-local | clang sizeof=840 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_queue_table {
    pub qtbl_hdr: hfi_queue_table_header, // offset=0
    pub qhdr: [hfi_queue_header; 17], // offset=24
}
unsafe impl Sync for hfi_queue_table {}
const _: [(); 840] = [(); core::mem::size_of::<hfi_queue_table>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_queue_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_queue_table, qtbl_hdr)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_queue_table, qhdr)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_queue_table_header {
    pub version: u32, // offset=0
    pub size: u32, // offset=4
    pub qhdr0_offset: u32, // offset=8
    pub qhdr_size: u32, // offset=12
    pub num_q: u32, // offset=16
    pub num_active_q: u32, // offset=20
}
unsafe impl Sync for hfi_queue_table_header {}
const _: [(); 24] = [(); core::mem::size_of::<hfi_queue_table_header>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_queue_table_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_queue_table_header, version)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_queue_table_header, size)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_queue_table_header, qhdr0_offset)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_queue_table_header, qhdr_size)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_queue_table_header, num_q)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_queue_table_header, num_active_q)];

// module-local | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_register_ctxt_cmd {
    pub hdr: u32, // offset=0
    pub ctxt_id: u32, // offset=4
    pub flags: u32, // offset=8
    pub pt_addr: u64, // offset=12
    pub ctxt_idr: u32, // offset=20
    pub ctxt_bank: u32, // offset=24
}
unsafe impl Sync for hfi_register_ctxt_cmd {}
const _: [(); 28] = [(); core::mem::size_of::<hfi_register_ctxt_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_register_ctxt_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_register_ctxt_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_register_ctxt_cmd, ctxt_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_register_ctxt_cmd, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_register_ctxt_cmd, pt_addr)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_register_ctxt_cmd, ctxt_idr)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_register_ctxt_cmd, ctxt_bank)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_set_value_cmd {
    pub hdr: u32, // offset=0
    pub r#type: u32, // offset=4
    pub subtype: u32, // offset=8
    pub data: u32, // offset=12
}
unsafe impl Sync for hfi_set_value_cmd {}
const _: [(); 16] = [(); core::mem::size_of::<hfi_set_value_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_set_value_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_set_value_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_set_value_cmd, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_set_value_cmd, subtype)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_set_value_cmd, data)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_start_cmd {
    pub hdr: u32, // offset=0
}
unsafe impl Sync for hfi_start_cmd {}
const _: [(); 4] = [(); core::mem::size_of::<hfi_start_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_start_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_start_cmd, hdr)];

// module-local | clang sizeof=32 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_submit_cmd {
    pub hdr: u32, // offset=0
    pub ctxt_id: u32, // offset=4
    pub flags: u32, // offset=8
    pub ts: u32, // offset=12
    pub profile_gpuaddr_lo: u32, // offset=16
    pub profile_gpuaddr_hi: u32, // offset=20
    pub numibs: u32, // offset=24
    pub big_ib_gmu_va: u32, // offset=28
}
unsafe impl Sync for hfi_submit_cmd {}
const _: [(); 32] = [(); core::mem::size_of::<hfi_submit_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_submit_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_submit_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_submit_cmd, ctxt_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_submit_cmd, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_submit_cmd, ts)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_submit_cmd, profile_gpuaddr_lo)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_submit_cmd, profile_gpuaddr_hi)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_submit_cmd, numibs)];
const _: [(); 28] = [(); core::mem::offset_of!(hfi_submit_cmd, big_ib_gmu_va)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_submit_syncobj {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub flags: u32, // offset=8
    pub timestamp: u32, // offset=12
    pub num_syncobj: u32, // offset=16
}
unsafe impl Sync for hfi_submit_syncobj {}
const _: [(); 20] = [(); core::mem::size_of::<hfi_submit_syncobj>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_submit_syncobj>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_submit_syncobj, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_submit_syncobj, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_submit_syncobj, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_submit_syncobj, timestamp)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_submit_syncobj, num_syncobj)];

// module-local | clang sizeof=32 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_syncobj {
    pub header: u32, // offset=0
    pub hash_index: u32, // offset=4
    pub ctxt_id: u64, // offset=8
    pub seq_no: u64, // offset=16
    pub flags: u64, // offset=24
}
unsafe impl Sync for hfi_syncobj {}
const _: [(); 32] = [(); core::mem::size_of::<hfi_syncobj>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_syncobj>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_syncobj, header)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_syncobj, hash_index)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_syncobj, ctxt_id)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_syncobj, seq_no)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_syncobj, flags)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_syncobj_legacy {
    pub ctxt_id: u64, // offset=0
    pub seq_no: u64, // offset=8
    pub flags: u64, // offset=16
}
unsafe impl Sync for hfi_syncobj_legacy {}
const _: [(); 24] = [(); core::mem::size_of::<hfi_syncobj_legacy>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_syncobj_legacy>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_syncobj_legacy, ctxt_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_syncobj_legacy, seq_no)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_syncobj_legacy, flags)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_syncobj_query {
    pub query_bitmask: u32, // offset=0
}
unsafe impl Sync for hfi_syncobj_query {}
const _: [(); 4] = [(); core::mem::size_of::<hfi_syncobj_query>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_syncobj_query>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_syncobj_query, query_bitmask)];

// module-local | clang sizeof=32 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_syncobj_query_cmd {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub gmu_ctxt_id: u32, // offset=8
    pub sync_obj_ts: u32, // offset=12
    pub queries: [hfi_syncobj_query; 4], // offset=16
}
unsafe impl Sync for hfi_syncobj_query_cmd {}
const _: [(); 32] = [(); core::mem::size_of::<hfi_syncobj_query_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_syncobj_query_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_syncobj_query_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_syncobj_query_cmd, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_syncobj_query_cmd, gmu_ctxt_id)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_syncobj_query_cmd, sync_obj_ts)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_syncobj_query_cmd, queries)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_table_cmd {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub r#type: u32, // offset=8
    pub entry: [hfi_table_entry; 0], // offset=12
}
unsafe impl Sync for hfi_table_cmd {}
const _: [(); 12] = [(); core::mem::size_of::<hfi_table_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_table_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_table_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_table_cmd, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_table_cmd, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_table_cmd, entry)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_table_entry {
    pub count: u32, // offset=0
    pub stride: u32, // offset=4
    pub data: [u32; 0], // offset=8
}
unsafe impl Sync for hfi_table_entry {}
const _: [(); 8] = [(); core::mem::size_of::<hfi_table_entry>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_table_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_table_entry, count)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_table_entry, stride)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_table_entry, data)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_test_cmd {
    pub hdr: u32, // offset=0
    pub data: u32, // offset=4
}
unsafe impl Sync for hfi_test_cmd {}
const _: [(); 8] = [(); core::mem::size_of::<hfi_test_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_test_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_test_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_test_cmd, data)];

// module-local | clang sizeof=60 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_therm_profile_ctrl {
    pub feature_en: u16, // offset=0
    pub feature_rev: u16, // offset=2
    pub tsens_en: u32, // offset=4
    pub tj_limit: u32, // offset=8
    pub tskin_addr: u32, // offset=12
    pub tskin_limit: u32, // offset=16
    pub tsens_cfg_cnt: u32, // offset=20
    pub tsens_cfg: hfi_tsens_cfg, // offset=24
    pub throttle_cfg: hfi_tsens_throttle_param, // offset=40
}
unsafe impl Sync for hfi_therm_profile_ctrl {}
const _: [(); 60] = [(); core::mem::size_of::<hfi_therm_profile_ctrl>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_therm_profile_ctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_therm_profile_ctrl, feature_en)];
const _: [(); 2] = [(); core::mem::offset_of!(hfi_therm_profile_ctrl, feature_rev)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_therm_profile_ctrl, tsens_en)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_therm_profile_ctrl, tj_limit)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_therm_profile_ctrl, tskin_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_therm_profile_ctrl, tskin_limit)];
const _: [(); 20] = [(); core::mem::offset_of!(hfi_therm_profile_ctrl, tsens_cfg_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_therm_profile_ctrl, tsens_cfg)];
const _: [(); 40] = [(); core::mem::offset_of!(hfi_therm_profile_ctrl, throttle_cfg)];

// module-local | clang sizeof=68 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_thermaltable_cmd {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub ctrl: hfi_therm_profile_ctrl, // offset=8
}
unsafe impl Sync for hfi_thermaltable_cmd {}
const _: [(); 68] = [(); core::mem::size_of::<hfi_thermaltable_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_thermaltable_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_thermaltable_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_thermaltable_cmd, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_thermaltable_cmd, ctrl)];

// module-local | clang sizeof=60 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_ts_retire_cmd {
    pub hdr: u32, // offset=0
    pub ctxt_id: u32, // offset=4
    pub ts: u32, // offset=8
    pub r#type: u32, // offset=12
    pub submitted_to_rb: u64, // offset=16
    pub sop: u64, // offset=24
    pub eop: u64, // offset=32
    pub retired_on_gmu: u64, // offset=40
    pub active: u64, // offset=48
    pub version: u32, // offset=56
}
unsafe impl Sync for hfi_ts_retire_cmd {}
const _: [(); 60] = [(); core::mem::size_of::<hfi_ts_retire_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_ts_retire_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, ctxt_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, ts)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, r#type)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, submitted_to_rb)];
const _: [(); 24] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, sop)];
const _: [(); 32] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, eop)];
const _: [(); 40] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, retired_on_gmu)];
const _: [(); 48] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, active)];
const _: [(); 56] = [(); core::mem::offset_of!(hfi_ts_retire_cmd, version)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_tsens_cfg {
    pub limit_u: u32, // offset=0
    pub limit_l: u32, // offset=4
    pub margin_u: u32, // offset=8
    pub margin_l: u32, // offset=12
}
unsafe impl Sync for hfi_tsens_cfg {}
const _: [(); 16] = [(); core::mem::size_of::<hfi_tsens_cfg>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_tsens_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_tsens_cfg, limit_u)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_tsens_cfg, limit_l)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_tsens_cfg, margin_u)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_tsens_cfg, margin_l)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_tsens_throttle_param {
    pub throttle_hyst: u32, // offset=0
    pub num_throttle_cnt: u32, // offset=4
    pub throttle_lvls: [u32; 3], // offset=8
}
unsafe impl Sync for hfi_tsens_throttle_param {}
const _: [(); 20] = [(); core::mem::size_of::<hfi_tsens_throttle_param>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_tsens_throttle_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_tsens_throttle_param, throttle_hyst)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_tsens_throttle_param, num_throttle_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_tsens_throttle_param, throttle_lvls)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_unregister_ctxt_cmd {
    pub hdr: u32, // offset=0
    pub ctxt_id: u32, // offset=4
    pub ts: u32, // offset=8
}
unsafe impl Sync for hfi_unregister_ctxt_cmd {}
const _: [(); 12] = [(); core::mem::size_of::<hfi_unregister_ctxt_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_unregister_ctxt_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_unregister_ctxt_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_unregister_ctxt_cmd, ctxt_id)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_unregister_ctxt_cmd, ts)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct hfi_warmboot_scratch_cmd {
    pub hdr: u32, // offset=0
    pub version: u32, // offset=4
    pub flags: u32, // offset=8
    pub scratch_addr: u32, // offset=12
    pub scratch_size: u32, // offset=16
}
unsafe impl Sync for hfi_warmboot_scratch_cmd {}
const _: [(); 20] = [(); core::mem::size_of::<hfi_warmboot_scratch_cmd>()];
const _: [(); 1] = [(); core::mem::align_of::<hfi_warmboot_scratch_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(hfi_warmboot_scratch_cmd, hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(hfi_warmboot_scratch_cmd, version)];
const _: [(); 8] = [(); core::mem::offset_of!(hfi_warmboot_scratch_cmd, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(hfi_warmboot_scratch_cmd, scratch_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(hfi_warmboot_scratch_cmd, scratch_size)];

// module-local | clang sizeof=728 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ib_parser_variables {
    pub cp_addr_regs: [u32; 53], // offset=0
    _pad_0: [u8; 4],
    pub set_draw_groups: [set_draw_state; 32], // offset=216
}
unsafe impl Sync for ib_parser_variables {}
const _: [(); 728] = [(); core::mem::size_of::<ib_parser_variables>()];
const _: [(); 8] = [(); core::mem::align_of::<ib_parser_variables>()];
const _: [(); 0] = [(); core::mem::offset_of!(ib_parser_variables, cp_addr_regs)];
const _: [(); 216] = [(); core::mem::offset_of!(ib_parser_variables, set_draw_groups)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct icc_path { _opaque: [u8; 0] }
unsafe impl Sync for icc_path {}

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct idr {
    _pad_0: [u8; 24],
}
unsafe impl Sync for idr {}
const _: [(); 24] = [(); core::mem::size_of::<idr>()];
const _: [(); 8] = [(); core::mem::align_of::<idr>()];

// kernel-abi | clang sizeof=560 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct inode {
    _pad_0: [u8; 64],
    pub i_ino: u64, // offset=64
    _pad_1: [u8; 480],
    pub i_private: *mut core::ffi::c_void, // offset=552
}
unsafe impl Sync for inode {}
const _: [(); 560] = [(); core::mem::size_of::<inode>()];
const _: [(); 8] = [(); core::mem::align_of::<inode>()];
const _: [(); 64] = [(); core::mem::offset_of!(inode, i_ino)];
const _: [(); 552] = [(); core::mem::offset_of!(inode, i_private)];

// kernel-abi | clang sizeof=1448 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct input_dev {
    _pad_0: [u8; 1448],
}
unsafe impl Sync for input_dev {}
const _: [(); 1448] = [(); core::mem::size_of::<input_dev>()];
const _: [(); 8] = [(); core::mem::align_of::<input_dev>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_device_id {
    pub flags: u64, // offset=0
    _pad_0: [u8; 8],
    pub evbit: [u64; 1], // offset=16
    _pad_1: [u8; 104],
    pub absbit: [u64; 1], // offset=128
    _pad_2: [u8; 64],
}
unsafe impl Sync for input_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<input_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<input_device_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_device_id, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(input_device_id, evbit)];
const _: [(); 128] = [(); core::mem::offset_of!(input_device_id, absbit)];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_handle {
    _pad_0: [u8; 16],
    pub name: *const u8, // offset=16
    pub dev: *mut input_dev, // offset=24
    pub handler: *mut input_handler, // offset=32
    _pad_1: [u8; 40],
}
unsafe impl Sync for input_handle {}
const _: [(); 80] = [(); core::mem::size_of::<input_handle>()];
const _: [(); 8] = [(); core::mem::align_of::<input_handle>()];
const _: [(); 16] = [(); core::mem::offset_of!(input_handle, name)];
const _: [(); 24] = [(); core::mem::offset_of!(input_handle, dev)];
const _: [(); 32] = [(); core::mem::offset_of!(input_handle, handler)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct input_handler {
    pub private: *mut core::ffi::c_void, // offset=0
    pub event: Option<unsafe extern "C" fn(*mut input_handle, u32, u32, i32)>, // offset=8
    _pad_0: [u8; 24],
    pub connect: Option<unsafe extern "C" fn(*mut input_handler, *mut input_dev, *const input_device_id) -> i32>, // offset=40
    pub disconnect: Option<unsafe extern "C" fn(*mut input_handle)>, // offset=48
    _pad_1: [u8; 16],
    pub name: *const u8, // offset=72
    pub id_table: *const input_device_id, // offset=80
    _pad_2: [u8; 32],
}
unsafe impl Sync for input_handler {}
const _: [(); 120] = [(); core::mem::size_of::<input_handler>()];
const _: [(); 8] = [(); core::mem::align_of::<input_handler>()];
const _: [(); 0] = [(); core::mem::offset_of!(input_handler, private)];
const _: [(); 8] = [(); core::mem::offset_of!(input_handler, event)];
const _: [(); 40] = [(); core::mem::offset_of!(input_handler, connect)];
const _: [(); 48] = [(); core::mem::offset_of!(input_handler, disconnect)];
const _: [(); 72] = [(); core::mem::offset_of!(input_handler, name)];
const _: [(); 80] = [(); core::mem::offset_of!(input_handler, id_table)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct interval_tree_node {
    _pad_0: [u8; 24],
    pub start: u64, // offset=24
    pub last: u64, // offset=32
    _pad_1: [u8; 8],
}
unsafe impl Sync for interval_tree_node {}
const _: [(); 48] = [(); core::mem::size_of::<interval_tree_node>()];
const _: [(); 8] = [(); core::mem::align_of::<interval_tree_node>()];
const _: [(); 24] = [(); core::mem::offset_of!(interval_tree_node, start)];
const _: [(); 32] = [(); core::mem::offset_of!(interval_tree_node, last)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_pgtable_cfg {
    pub quirks: u64, // offset=0
    pub pgsize_bitmap: u64, // offset=8
    _pad_0: [u8; 16],
    pub tlb: *const iommu_flush_ops, // offset=32
    _pad_1: [u8; 24],
    pub arm_lpae_s1_cfg: __anon_rec_039215458037, // offset=64
    _pad_2: [u8; 16],
}
unsafe impl Sync for io_pgtable_cfg {}
const _: [(); 104] = [(); core::mem::size_of::<io_pgtable_cfg>()];
const _: [(); 8] = [(); core::mem::align_of::<io_pgtable_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(io_pgtable_cfg, quirks)];
const _: [(); 8] = [(); core::mem::offset_of!(io_pgtable_cfg, pgsize_bitmap)];
const _: [(); 32] = [(); core::mem::offset_of!(io_pgtable_cfg, tlb)];
const _: [(); 64] = [(); core::mem::offset_of!(io_pgtable_cfg, arm_lpae_s1_cfg)];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct io_pgtable_ops {
    pub map_pages: Option<unsafe extern "C" fn(*mut io_pgtable_ops, u64, u64, u64, u64, i32, u32, *mut u64) -> i32>, // offset=0
    pub unmap_pages: Option<unsafe extern "C" fn(*mut io_pgtable_ops, u64, u64, u64, *mut iommu_iotlb_gather) -> u64>, // offset=8
    _pad_0: [u8; 24],
}
unsafe impl Sync for io_pgtable_ops {}
const _: [(); 40] = [(); core::mem::size_of::<io_pgtable_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<io_pgtable_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(io_pgtable_ops, map_pages)];
const _: [(); 8] = [(); core::mem::offset_of!(io_pgtable_ops, unmap_pages)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iommu_domain {
    _pad_0: [u8; 112],
}
unsafe impl Sync for iommu_domain {}
const _: [(); 112] = [(); core::mem::size_of::<iommu_domain>()];
const _: [(); 8] = [(); core::mem::align_of::<iommu_domain>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct iommu_flush_ops {
    pub tlb_flush_all: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, // offset=0
    pub tlb_flush_walk: Option<unsafe extern "C" fn(u64, u64, u64, *mut core::ffi::c_void)>, // offset=8
    pub tlb_add_page: Option<unsafe extern "C" fn(*mut iommu_iotlb_gather, u64, u64, *mut core::ffi::c_void)>, // offset=16
}
unsafe impl Sync for iommu_flush_ops {}
const _: [(); 24] = [(); core::mem::size_of::<iommu_flush_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<iommu_flush_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(iommu_flush_ops, tlb_flush_all)];
const _: [(); 8] = [(); core::mem::offset_of!(iommu_flush_ops, tlb_flush_walk)];
const _: [(); 16] = [(); core::mem::offset_of!(iommu_flush_ops, tlb_add_page)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct iommu_iotlb_gather {
    _pad_0: [u8; 48],
}
unsafe impl Sync for iommu_iotlb_gather {}
const _: [(); 48] = [(); core::mem::size_of::<iommu_iotlb_gather>()];
const _: [(); 8] = [(); core::mem::align_of::<iommu_iotlb_gather>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kernel_param {
    pub name: *const u8, // offset=0
    pub r#mod: *mut module, // offset=8
    pub ops: *const kernel_param_ops, // offset=16
    pub perm: u16, // offset=24
    pub level: i8, // offset=26
    pub flags: u8, // offset=27
    _pad_0: [u8; 4],
    pub arg: *mut core::ffi::c_void, // offset=32
}
unsafe impl Sync for kernel_param {}
const _: [(); 40] = [(); core::mem::size_of::<kernel_param>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(kernel_param, name)];
const _: [(); 8] = [(); core::mem::offset_of!(kernel_param, r#mod)];
const _: [(); 16] = [(); core::mem::offset_of!(kernel_param, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(kernel_param, perm)];
const _: [(); 26] = [(); core::mem::offset_of!(kernel_param, level)];
const _: [(); 27] = [(); core::mem::offset_of!(kernel_param, flags)];
const _: [(); 32] = [(); core::mem::offset_of!(kernel_param, arg)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kernel_param_ops {
    _pad_0: [u8; 32],
}
unsafe impl Sync for kernel_param_ops {}
const _: [(); 32] = [(); core::mem::size_of::<kernel_param_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kernel_param_ops>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_capabilities {
    pub data: u64, // offset=0
    pub size: u64, // offset=8
    pub querytype: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_capabilities {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_capabilities>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_capabilities>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_capabilities, data)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_capabilities, size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_capabilities, querytype)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_capabilities_properties {
    pub list: u64, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_capabilities_properties {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_capabilities_properties>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_capabilities_properties>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_capabilities_properties, list)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_capabilities_properties, count)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_clk_stats {
    pub busy: u32, // offset=0
    pub total: u32, // offset=4
    pub busy_old: u32, // offset=8
    pub total_old: u32, // offset=12
}
unsafe impl Sync for kgsl_clk_stats {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_clk_stats>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_clk_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_clk_stats, busy)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_clk_stats, total)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_clk_stats, busy_old)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_clk_stats, total_old)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_cmd_syncpoint {
    pub r#type: i32, // offset=0
    _pad_0: [u8; 4],
    pub r#priv: *mut core::ffi::c_void, // offset=8
    pub size: u64, // offset=16
}
unsafe impl Sync for kgsl_cmd_syncpoint {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_cmd_syncpoint>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_cmd_syncpoint>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_cmd_syncpoint, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_cmd_syncpoint, r#priv)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_cmd_syncpoint, size)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_cmd_syncpoint_fence {
    pub fd: i32, // offset=0
}
unsafe impl Sync for kgsl_cmd_syncpoint_fence {}
const _: [(); 4] = [(); core::mem::size_of::<kgsl_cmd_syncpoint_fence>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_cmd_syncpoint_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_cmd_syncpoint_fence, fd)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_cmd_syncpoint_timeline {
    pub timelines: u64, // offset=0
    pub count: u32, // offset=8
    pub timelines_size: u32, // offset=12
}
unsafe impl Sync for kgsl_cmd_syncpoint_timeline {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_cmd_syncpoint_timeline>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_cmd_syncpoint_timeline>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_cmd_syncpoint_timeline, timelines)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_cmd_syncpoint_timeline, count)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_cmd_syncpoint_timeline, timelines_size)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_cmd_syncpoint_timestamp {
    pub context_id: u32, // offset=0
    pub timestamp: u32, // offset=4
}
unsafe impl Sync for kgsl_cmd_syncpoint_timestamp {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_cmd_syncpoint_timestamp>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_cmd_syncpoint_timestamp>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_cmd_syncpoint_timestamp, context_id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_cmd_syncpoint_timestamp, timestamp)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_cmdbatch_profiling_buffer {
    pub wall_clock_s: u64, // offset=0
    pub wall_clock_ns: u64, // offset=8
    pub gpu_ticks_queued: u64, // offset=16
    pub gpu_ticks_submitted: u64, // offset=24
    pub gpu_ticks_retired: u64, // offset=32
}
unsafe impl Sync for kgsl_cmdbatch_profiling_buffer {}
const _: [(); 40] = [(); core::mem::size_of::<kgsl_cmdbatch_profiling_buffer>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_cmdbatch_profiling_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_cmdbatch_profiling_buffer, wall_clock_s)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_cmdbatch_profiling_buffer, wall_clock_ns)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_cmdbatch_profiling_buffer, gpu_ticks_queued)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_cmdbatch_profiling_buffer, gpu_ticks_submitted)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_cmdbatch_profiling_buffer, gpu_ticks_retired)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_cmdstream_freememontimestamp_ctxtid {
    pub context_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub gpuaddr: u64, // offset=8
    pub r#type: u32, // offset=16
    pub timestamp: u32, // offset=20
}
unsafe impl Sync for kgsl_cmdstream_freememontimestamp_ctxtid {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_cmdstream_freememontimestamp_ctxtid>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_cmdstream_freememontimestamp_ctxtid>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_cmdstream_freememontimestamp_ctxtid, context_id)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_cmdstream_freememontimestamp_ctxtid, gpuaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_cmdstream_freememontimestamp_ctxtid, r#type)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_cmdstream_freememontimestamp_ctxtid, timestamp)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_cmdstream_readtimestamp_ctxtid {
    pub context_id: u32, // offset=0
    pub r#type: u32, // offset=4
    pub timestamp: u32, // offset=8
}
unsafe impl Sync for kgsl_cmdstream_readtimestamp_ctxtid {}
const _: [(); 12] = [(); core::mem::size_of::<kgsl_cmdstream_readtimestamp_ctxtid>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_cmdstream_readtimestamp_ctxtid>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_cmdstream_readtimestamp_ctxtid, context_id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_cmdstream_readtimestamp_ctxtid, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_cmdstream_readtimestamp_ctxtid, timestamp)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_command_object {
    pub offset: u64, // offset=0
    pub gpuaddr: u64, // offset=8
    pub size: u64, // offset=16
    pub flags: u32, // offset=24
    pub id: u32, // offset=28
}
unsafe impl Sync for kgsl_command_object {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_command_object>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_command_object>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_command_object, offset)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_command_object, gpuaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_command_object, size)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_command_object, flags)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_command_object, id)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_command_syncpoint {
    pub r#priv: u64, // offset=0
    pub size: u64, // offset=8
    pub r#type: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_command_syncpoint {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_command_syncpoint>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_command_syncpoint>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_command_syncpoint, r#priv)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_command_syncpoint, size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_command_syncpoint, r#type)];

// module-local | clang sizeof=368 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_context {
    pub refcount: kref, // offset=0
    pub id: u32, // offset=4
    pub priority: u32, // offset=8
    pub tid: i32, // offset=12
    pub dev_priv: *mut kgsl_device_private, // offset=16
    pub proc_priv: *mut kgsl_process_private, // offset=24
    pub r#priv: u64, // offset=32
    pub device: *mut kgsl_device, // offset=40
    pub reset_status: u32, // offset=48
    _pad_0: [u8; 4],
    pub ktimeline: *mut kgsl_sync_timeline, // offset=56
    pub events: kgsl_event_group, // offset=64
    pub flags: u32, // offset=200
    _pad_1: [u8; 4],
    pub pwr_constraint: kgsl_pwr_constraint, // offset=208
    pub l3_pwr_constraint: kgsl_pwr_constraint, // offset=232
    pub fault_count: u32, // offset=256
    _pad_2: [u8; 4],
    pub fault_time: i64, // offset=264
    pub user_ctxt_record: *mut kgsl_mem_entry, // offset=272
    pub total_fault_count: u32, // offset=280
    pub last_faulted_cmd_ts: u32, // offset=284
    pub gmu_registered: bool, // offset=288
    _pad_3: [u8; 3],
    pub gmu_dispatch_queue: u32, // offset=292
    pub faults: list_head, // offset=296
    pub fault_lock: mutex, // offset=312
    pub deferred_destroy_ws: work_struct, // offset=336
}
unsafe impl Sync for kgsl_context {}
const _: [(); 368] = [(); core::mem::size_of::<kgsl_context>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_context, refcount)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_context, id)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_context, priority)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_context, tid)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_context, dev_priv)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_context, proc_priv)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_context, r#priv)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_context, device)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_context, reset_status)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_context, ktimeline)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_context, events)];
const _: [(); 200] = [(); core::mem::offset_of!(kgsl_context, flags)];
const _: [(); 208] = [(); core::mem::offset_of!(kgsl_context, pwr_constraint)];
const _: [(); 232] = [(); core::mem::offset_of!(kgsl_context, l3_pwr_constraint)];
const _: [(); 256] = [(); core::mem::offset_of!(kgsl_context, fault_count)];
const _: [(); 264] = [(); core::mem::offset_of!(kgsl_context, fault_time)];
const _: [(); 272] = [(); core::mem::offset_of!(kgsl_context, user_ctxt_record)];
const _: [(); 280] = [(); core::mem::offset_of!(kgsl_context, total_fault_count)];
const _: [(); 284] = [(); core::mem::offset_of!(kgsl_context, last_faulted_cmd_ts)];
const _: [(); 288] = [(); core::mem::offset_of!(kgsl_context, gmu_registered)];
const _: [(); 292] = [(); core::mem::offset_of!(kgsl_context, gmu_dispatch_queue)];
const _: [(); 296] = [(); core::mem::offset_of!(kgsl_context, faults)];
const _: [(); 312] = [(); core::mem::offset_of!(kgsl_context, fault_lock)];
const _: [(); 336] = [(); core::mem::offset_of!(kgsl_context, deferred_destroy_ws)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_context_property {
    pub data: u64, // offset=0
    pub size: u32, // offset=8
    pub r#type: u32, // offset=12
    pub contextid: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_context_property {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_context_property>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_context_property>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_context_property, data)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_context_property, size)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_context_property, r#type)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_context_property, contextid)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_context_property_fault {
    pub faults: i32, // offset=0
    pub timestamp: u32, // offset=4
}
unsafe impl Sync for kgsl_context_property_fault {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_context_property_fault>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_context_property_fault>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_context_property_fault, faults)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_context_property_fault, timestamp)];

// module-local | clang sizeof=6664 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_device {
    pub dev: *mut device, // offset=0
    pub name: *const u8, // offset=8
    pub id: u32, // offset=16
    _pad_0: [u8; 4],
    pub shader_mem_virt: *mut core::ffi::c_void, // offset=24
    pub qdss_gfx_virt: *mut core::ffi::c_void, // offset=32
    pub memstore: *mut kgsl_memdesc, // offset=40
    pub scratch: *mut kgsl_memdesc, // offset=48
    pub mmu: kgsl_mmu, // offset=56
    pub gmu_core: gmu_core_device, // offset=1488
    pub hwaccess_gate: completion, // offset=1536
    pub halt_gate: completion, // offset=1568
    pub ftbl: *const kgsl_functable, // offset=1600
    pub idle_check_ws: work_struct, // offset=1608
    pub idle_timer: timer_list, // offset=1640
    pub pwrctrl: kgsl_pwrctrl, // offset=1680
    pub open_count: i32, // offset=3792
    pub submit_now: u32, // offset=3796
    pub submit_lock: spinlock, // offset=3800
    pub skip_inline_submit: bool, // offset=3804
    _pad_1: [u8; 3],
    pub mutex: mutex, // offset=3808
    pub state: u32, // offset=3832
    pub requested_state: u32, // offset=3836
    pub active_cnt: atomic_t, // offset=3840
    _pad_2: [u8; 4],
    pub total_mapped: atomic64_t, // offset=3848
    pub active_cnt_wq: wait_queue_head, // offset=3856
    pub pdev: *mut platform_device, // offset=3880
    pub d_debugfs: *mut dentry, // offset=3888
    pub context_idr: idr, // offset=3896
    pub context_lock: rwlock, // offset=3920
    pub snapshot_memory: __anon_rec_44cee0cf001a, // offset=3928
    pub snapshot: *mut kgsl_snapshot, // offset=3952
    pub panic_nb: notifier_block, // offset=3960
    pub snapshot_memory_atomic: __anon_rec_def2dea1cf0e, // offset=3984
    pub snapshot_faultcount: u32, // offset=4000
    pub force_panic: bool, // offset=4004
    pub skip_ib_capture: bool, // offset=4005
    pub prioritize_unrecoverable: bool, // offset=4006
    pub set_isdb_breakpoint: bool, // offset=4007
    pub snapshot_atomic: bool, // offset=4008
    pub snapshot_crashdumper: bool, // offset=4009
    pub snapshot_legacy: bool, // offset=4010
    _pad_3: [u8; 5],
    pub snapshot_ctxt_record_size: u64, // offset=4016
    pub snapshot_kobj: kobject, // offset=4024
    pub pwrscale: kgsl_pwrscale, // offset=4088
    pub reset_counter: i32, // offset=5560
    _pad_4: [u8; 4],
    pub events_worker: *mut kthread_worker, // offset=5568
    pub active_context_count: i32, // offset=5576
    _pad_5: [u8; 4],
    pub gpu_sysfs_kobj: kobject, // offset=5584
    pub l3_freq: [u32; 3], // offset=5648
    pub num_l3_pwrlevels: u32, // offset=5660
    pub cur_l3_pwrlevel: u32, // offset=5664
    _pad_6: [u8; 4],
    pub globals: list_head, // offset=5672
    pub global_map: *mut u64, // offset=5688
    pub qdss_desc: *mut kgsl_memdesc, // offset=5696
    pub qtimer_desc: *mut kgsl_memdesc, // offset=5704
    pub event_groups: list_head, // offset=5712
    pub event_groups_lock: rwlock, // offset=5728
    pub speed_bin: u32, // offset=5736
    pub soc_code: u32, // offset=5740
    pub gmu_fault: bool, // offset=5744
    _pad_7: [u8; 7],
    pub regmap: kgsl_regmap, // offset=5752
    pub timelines: idr, // offset=5928
    pub timelines_lock: spinlock, // offset=5952
    _pad_8: [u8; 4],
    pub fence_trace_array: *mut trace_array, // offset=5960
    pub l3_vote: bool, // offset=5968
    pub pdev_loaded: bool, // offset=5969
    _pad_9: [u8; 6],
    pub nh: srcu_notifier_head, // offset=5976
    pub bcl_data_kobj: kobject, // offset=6432
    pub work_period_timer: timer_list, // offset=6496
    pub work_period_lock: spinlock, // offset=6536
    _pad_10: [u8; 4],
    pub work_period_ws: work_struct, // offset=6544
    pub flags: u64, // offset=6576
    pub gpu_period: __anon_rec_18bc5087d746, // offset=6584
    pub idle_jiffies: u64, // offset=6600
    pub dump_all_ibs: bool, // offset=6608
    _pad_11: [u8; 7],
    pub freq_limiter_irq_clear: *mut reset_control, // offset=6616
    pub freq_limiter_intr_num: i32, // offset=6624
    pub cx_host_irq_num: i32, // offset=6628
    pub max_syncobj_hw_fence_count: u32, // offset=6632
    _pad_12: [u8; 4],
    pub file_mutex: mutex, // offset=6640
}
unsafe impl Sync for kgsl_device {}
const _: [(); 6664] = [(); core::mem::size_of::<kgsl_device>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_device>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_device, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_device, name)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_device, id)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_device, shader_mem_virt)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_device, qdss_gfx_virt)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_device, memstore)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_device, scratch)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_device, mmu)];
const _: [(); 1488] = [(); core::mem::offset_of!(kgsl_device, gmu_core)];
const _: [(); 1536] = [(); core::mem::offset_of!(kgsl_device, hwaccess_gate)];
const _: [(); 1568] = [(); core::mem::offset_of!(kgsl_device, halt_gate)];
const _: [(); 1600] = [(); core::mem::offset_of!(kgsl_device, ftbl)];
const _: [(); 1608] = [(); core::mem::offset_of!(kgsl_device, idle_check_ws)];
const _: [(); 1640] = [(); core::mem::offset_of!(kgsl_device, idle_timer)];
const _: [(); 1680] = [(); core::mem::offset_of!(kgsl_device, pwrctrl)];
const _: [(); 3792] = [(); core::mem::offset_of!(kgsl_device, open_count)];
const _: [(); 3796] = [(); core::mem::offset_of!(kgsl_device, submit_now)];
const _: [(); 3800] = [(); core::mem::offset_of!(kgsl_device, submit_lock)];
const _: [(); 3804] = [(); core::mem::offset_of!(kgsl_device, skip_inline_submit)];
const _: [(); 3808] = [(); core::mem::offset_of!(kgsl_device, mutex)];
const _: [(); 3832] = [(); core::mem::offset_of!(kgsl_device, state)];
const _: [(); 3836] = [(); core::mem::offset_of!(kgsl_device, requested_state)];
const _: [(); 3840] = [(); core::mem::offset_of!(kgsl_device, active_cnt)];
const _: [(); 3848] = [(); core::mem::offset_of!(kgsl_device, total_mapped)];
const _: [(); 3856] = [(); core::mem::offset_of!(kgsl_device, active_cnt_wq)];
const _: [(); 3880] = [(); core::mem::offset_of!(kgsl_device, pdev)];
const _: [(); 3888] = [(); core::mem::offset_of!(kgsl_device, d_debugfs)];
const _: [(); 3896] = [(); core::mem::offset_of!(kgsl_device, context_idr)];
const _: [(); 3920] = [(); core::mem::offset_of!(kgsl_device, context_lock)];
const _: [(); 3928] = [(); core::mem::offset_of!(kgsl_device, snapshot_memory)];
const _: [(); 3952] = [(); core::mem::offset_of!(kgsl_device, snapshot)];
const _: [(); 3960] = [(); core::mem::offset_of!(kgsl_device, panic_nb)];
const _: [(); 3984] = [(); core::mem::offset_of!(kgsl_device, snapshot_memory_atomic)];
const _: [(); 4000] = [(); core::mem::offset_of!(kgsl_device, snapshot_faultcount)];
const _: [(); 4004] = [(); core::mem::offset_of!(kgsl_device, force_panic)];
const _: [(); 4005] = [(); core::mem::offset_of!(kgsl_device, skip_ib_capture)];
const _: [(); 4006] = [(); core::mem::offset_of!(kgsl_device, prioritize_unrecoverable)];
const _: [(); 4007] = [(); core::mem::offset_of!(kgsl_device, set_isdb_breakpoint)];
const _: [(); 4008] = [(); core::mem::offset_of!(kgsl_device, snapshot_atomic)];
const _: [(); 4009] = [(); core::mem::offset_of!(kgsl_device, snapshot_crashdumper)];
const _: [(); 4010] = [(); core::mem::offset_of!(kgsl_device, snapshot_legacy)];
const _: [(); 4016] = [(); core::mem::offset_of!(kgsl_device, snapshot_ctxt_record_size)];
const _: [(); 4024] = [(); core::mem::offset_of!(kgsl_device, snapshot_kobj)];
const _: [(); 4088] = [(); core::mem::offset_of!(kgsl_device, pwrscale)];
const _: [(); 5560] = [(); core::mem::offset_of!(kgsl_device, reset_counter)];
const _: [(); 5568] = [(); core::mem::offset_of!(kgsl_device, events_worker)];
const _: [(); 5576] = [(); core::mem::offset_of!(kgsl_device, active_context_count)];
const _: [(); 5584] = [(); core::mem::offset_of!(kgsl_device, gpu_sysfs_kobj)];
const _: [(); 5648] = [(); core::mem::offset_of!(kgsl_device, l3_freq)];
const _: [(); 5660] = [(); core::mem::offset_of!(kgsl_device, num_l3_pwrlevels)];
const _: [(); 5664] = [(); core::mem::offset_of!(kgsl_device, cur_l3_pwrlevel)];
const _: [(); 5672] = [(); core::mem::offset_of!(kgsl_device, globals)];
const _: [(); 5688] = [(); core::mem::offset_of!(kgsl_device, global_map)];
const _: [(); 5696] = [(); core::mem::offset_of!(kgsl_device, qdss_desc)];
const _: [(); 5704] = [(); core::mem::offset_of!(kgsl_device, qtimer_desc)];
const _: [(); 5712] = [(); core::mem::offset_of!(kgsl_device, event_groups)];
const _: [(); 5728] = [(); core::mem::offset_of!(kgsl_device, event_groups_lock)];
const _: [(); 5736] = [(); core::mem::offset_of!(kgsl_device, speed_bin)];
const _: [(); 5740] = [(); core::mem::offset_of!(kgsl_device, soc_code)];
const _: [(); 5744] = [(); core::mem::offset_of!(kgsl_device, gmu_fault)];
const _: [(); 5752] = [(); core::mem::offset_of!(kgsl_device, regmap)];
const _: [(); 5928] = [(); core::mem::offset_of!(kgsl_device, timelines)];
const _: [(); 5952] = [(); core::mem::offset_of!(kgsl_device, timelines_lock)];
const _: [(); 5960] = [(); core::mem::offset_of!(kgsl_device, fence_trace_array)];
const _: [(); 5968] = [(); core::mem::offset_of!(kgsl_device, l3_vote)];
const _: [(); 5969] = [(); core::mem::offset_of!(kgsl_device, pdev_loaded)];
const _: [(); 5976] = [(); core::mem::offset_of!(kgsl_device, nh)];
const _: [(); 6432] = [(); core::mem::offset_of!(kgsl_device, bcl_data_kobj)];
const _: [(); 6496] = [(); core::mem::offset_of!(kgsl_device, work_period_timer)];
const _: [(); 6536] = [(); core::mem::offset_of!(kgsl_device, work_period_lock)];
const _: [(); 6544] = [(); core::mem::offset_of!(kgsl_device, work_period_ws)];
const _: [(); 6576] = [(); core::mem::offset_of!(kgsl_device, flags)];
const _: [(); 6584] = [(); core::mem::offset_of!(kgsl_device, gpu_period)];
const _: [(); 6600] = [(); core::mem::offset_of!(kgsl_device, idle_jiffies)];
const _: [(); 6608] = [(); core::mem::offset_of!(kgsl_device, dump_all_ibs)];
const _: [(); 6616] = [(); core::mem::offset_of!(kgsl_device, freq_limiter_irq_clear)];
const _: [(); 6624] = [(); core::mem::offset_of!(kgsl_device, freq_limiter_intr_num)];
const _: [(); 6628] = [(); core::mem::offset_of!(kgsl_device, cx_host_irq_num)];
const _: [(); 6632] = [(); core::mem::offset_of!(kgsl_device, max_syncobj_hw_fence_count)];
const _: [(); 6640] = [(); core::mem::offset_of!(kgsl_device, file_mutex)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_device_constraint {
    pub r#type: u32, // offset=0
    pub context_id: u32, // offset=4
    pub data: *mut core::ffi::c_void, // offset=8
    pub size: u64, // offset=16
}
unsafe impl Sync for kgsl_device_constraint {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_device_constraint>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_device_constraint>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_device_constraint, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_device_constraint, context_id)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_device_constraint, data)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_device_constraint, size)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_device_constraint_pwrlevel {
    pub level: u32, // offset=0
}
unsafe impl Sync for kgsl_device_constraint_pwrlevel {}
const _: [(); 4] = [(); core::mem::size_of::<kgsl_device_constraint_pwrlevel>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_device_constraint_pwrlevel>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_device_constraint_pwrlevel, level)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_device_getproperty {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub value: *mut core::ffi::c_void, // offset=8
    pub sizebytes: u64, // offset=16
}
unsafe impl Sync for kgsl_device_getproperty {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_device_getproperty>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_device_getproperty>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_device_getproperty, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_device_getproperty, value)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_device_getproperty, sizebytes)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_device_private {
    pub device: *mut kgsl_device, // offset=0
    pub process_priv: *mut kgsl_process_private, // offset=8
}
unsafe impl Sync for kgsl_device_private {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_device_private>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_device_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_device_private, device)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_device_private, process_priv)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_device_waittimestamp_ctxtid {
    pub context_id: u32, // offset=0
    pub timestamp: u32, // offset=4
    pub timeout: u32, // offset=8
}
unsafe impl Sync for kgsl_device_waittimestamp_ctxtid {}
const _: [(); 12] = [(); core::mem::size_of::<kgsl_device_waittimestamp_ctxtid>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_device_waittimestamp_ctxtid>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_device_waittimestamp_ctxtid, context_id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_device_waittimestamp_ctxtid, timestamp)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_device_waittimestamp_ctxtid, timeout)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_devinfo {
    pub device_id: u32, // offset=0
    pub chip_id: u32, // offset=4
    pub mmu_enabled: u32, // offset=8
    _pad_0: [u8; 4],
    pub gmem_gpubaseaddr: u64, // offset=16
    pub gpu_id: u32, // offset=24
    _pad_1: [u8; 4],
    pub gmem_sizebytes: u64, // offset=32
}
unsafe impl Sync for kgsl_devinfo {}
const _: [(); 40] = [(); core::mem::size_of::<kgsl_devinfo>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_devinfo>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_devinfo, device_id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_devinfo, chip_id)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_devinfo, mmu_enabled)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_devinfo, gmem_gpubaseaddr)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_devinfo, gpu_id)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_devinfo, gmem_sizebytes)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_dma_buf_meta {
    pub entry: *mut kgsl_mem_entry, // offset=0
    pub attach: *mut dma_buf_attachment, // offset=8
    pub dmabuf: *mut dma_buf, // offset=16
    pub table: *mut sg_table, // offset=24
    pub dle: *mut dmabuf_list_entry, // offset=32
    pub node: list_head, // offset=40
}
unsafe impl Sync for kgsl_dma_buf_meta {}
const _: [(); 56] = [(); core::mem::size_of::<kgsl_dma_buf_meta>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_dma_buf_meta>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_dma_buf_meta, entry)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_dma_buf_meta, attach)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_dma_buf_meta, dmabuf)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_dma_buf_meta, table)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_dma_buf_meta, dle)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_dma_buf_meta, node)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_drawctxt_create {
    pub flags: u32, // offset=0
    pub drawctxt_id: u32, // offset=4
}
unsafe impl Sync for kgsl_drawctxt_create {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_drawctxt_create>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_drawctxt_create>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_drawctxt_create, flags)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_drawctxt_create, drawctxt_id)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_drawctxt_destroy {
    pub drawctxt_id: u32, // offset=0
}
unsafe impl Sync for kgsl_drawctxt_destroy {}
const _: [(); 4] = [(); core::mem::size_of::<kgsl_drawctxt_destroy>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_drawctxt_destroy>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_drawctxt_destroy, drawctxt_id)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_drawobj {
    pub device: *mut kgsl_device, // offset=0
    pub context: *mut kgsl_context, // offset=8
    pub r#type: u32, // offset=16
    pub timestamp: u32, // offset=20
    pub flags: u64, // offset=24
    pub refcount: kref, // offset=32
    _pad_0: [u8; 4],
    pub destroy: Option<unsafe extern "C" fn(*mut kgsl_drawobj)>, // offset=40
    pub destroy_object: Option<unsafe extern "C" fn(*mut kgsl_drawobj)>, // offset=48
}
unsafe impl Sync for kgsl_drawobj {}
const _: [(); 56] = [(); core::mem::size_of::<kgsl_drawobj>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_drawobj>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_drawobj, device)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_drawobj, context)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_drawobj, r#type)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_drawobj, timestamp)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_drawobj, flags)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_drawobj, refcount)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_drawobj, destroy)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_drawobj, destroy_object)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_drawobj_bind {
    pub base: kgsl_drawobj, // offset=0
    pub state: u64, // offset=56
    pub bind: *mut kgsl_sharedmem_bind_op, // offset=64
}
unsafe impl Sync for kgsl_drawobj_bind {}
const _: [(); 72] = [(); core::mem::size_of::<kgsl_drawobj_bind>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_drawobj_bind>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_drawobj_bind, base)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_drawobj_bind, state)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_drawobj_bind, bind)];

// module-local | clang sizeof=168 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_drawobj_cmd {
    pub base: kgsl_drawobj, // offset=0
    pub r#priv: u64, // offset=56
    pub global_ts: u32, // offset=64
    _pad_0: [u8; 4],
    pub fault_policy: u64, // offset=72
    pub fault_recovery: u64, // offset=80
    pub cmdlist: list_head, // offset=88
    pub memlist: list_head, // offset=104
    pub marker_timestamp: u32, // offset=120
    _pad_1: [u8; 4],
    pub profiling_buf_entry: *mut kgsl_mem_entry, // offset=128
    pub profiling_buffer_gpuaddr: u64, // offset=136
    pub profile_index: u32, // offset=144
    _pad_2: [u8; 4],
    pub submit_ticks: u64, // offset=152
    pub numibs: u32, // offset=160
    pub requeue_cnt: u32, // offset=164
}
unsafe impl Sync for kgsl_drawobj_cmd {}
const _: [(); 168] = [(); core::mem::size_of::<kgsl_drawobj_cmd>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_drawobj_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, base)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, r#priv)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, global_ts)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, fault_policy)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, fault_recovery)];
const _: [(); 88] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, cmdlist)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, memlist)];
const _: [(); 120] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, marker_timestamp)];
const _: [(); 128] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, profiling_buf_entry)];
const _: [(); 136] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, profiling_buffer_gpuaddr)];
const _: [(); 144] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, profile_index)];
const _: [(); 152] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, submit_ticks)];
const _: [(); 160] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, numibs)];
const _: [(); 164] = [(); core::mem::offset_of!(kgsl_drawobj_cmd, requeue_cnt)];

// module-local | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_drawobj_sync {
    pub base: kgsl_drawobj, // offset=0
    pub synclist: *mut kgsl_drawobj_sync_event, // offset=56
    pub numsyncs: u32, // offset=64
    _pad_0: [u8; 4],
    pub pending: u64, // offset=72
    pub timer: timer_list, // offset=80
    pub timeout_jiffies: u64, // offset=120
    pub flags: u32, // offset=128
    pub num_hw_fence: u32, // offset=132
    pub hw_fences: *mut kgsl_drawobj_sync_hw_fence, // offset=136
}
unsafe impl Sync for kgsl_drawobj_sync {}
const _: [(); 144] = [(); core::mem::size_of::<kgsl_drawobj_sync>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_drawobj_sync>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_drawobj_sync, base)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_drawobj_sync, synclist)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_drawobj_sync, numsyncs)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_drawobj_sync, pending)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_drawobj_sync, timer)];
const _: [(); 120] = [(); core::mem::offset_of!(kgsl_drawobj_sync, timeout_jiffies)];
const _: [(); 128] = [(); core::mem::offset_of!(kgsl_drawobj_sync, flags)];
const _: [(); 132] = [(); core::mem::offset_of!(kgsl_drawobj_sync, num_hw_fence)];
const _: [(); 136] = [(); core::mem::offset_of!(kgsl_drawobj_sync, hw_fences)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_drawobj_sync_event {
    pub id: u32, // offset=0
    pub r#type: i32, // offset=4
    pub syncobj: *mut kgsl_drawobj_sync, // offset=8
    pub context: *mut kgsl_context, // offset=16
    pub timestamp: u32, // offset=24
    _pad_0: [u8; 4],
    pub handle: *mut kgsl_sync_fence_cb, // offset=32
    pub device: *mut kgsl_device, // offset=40
    pub r#priv: *mut core::ffi::c_void, // offset=48
    pub fence: *mut dma_fence, // offset=56
    pub cb: dma_fence_cb, // offset=64
    pub work: work_struct, // offset=88
}
unsafe impl Sync for kgsl_drawobj_sync_event {}
const _: [(); 120] = [(); core::mem::size_of::<kgsl_drawobj_sync_event>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_drawobj_sync_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, syncobj)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, context)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, timestamp)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, handle)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, device)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, r#priv)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, fence)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, cb)];
const _: [(); 88] = [(); core::mem::offset_of!(kgsl_drawobj_sync_event, work)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_drawobj_sync_hw_fence {
    pub fence: *mut dma_fence, // offset=0
    pub context: *mut kgsl_context, // offset=8
}
unsafe impl Sync for kgsl_drawobj_sync_hw_fence {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_drawobj_sync_hw_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_drawobj_sync_hw_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_drawobj_sync_hw_fence, fence)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_drawobj_sync_hw_fence, context)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_drawobj_timeline {
    pub base: kgsl_drawobj, // offset=0
    pub sig_refcount: kref, // offset=56
    _pad_0: [u8; 4],
    pub timelines: *mut kgsl_timeline_event, // offset=64
    pub count: i32, // offset=72
    _pad_1: [u8; 4],
}
unsafe impl Sync for kgsl_drawobj_timeline {}
const _: [(); 80] = [(); core::mem::size_of::<kgsl_drawobj_timeline>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_drawobj_timeline>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_drawobj_timeline, base)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_drawobj_timeline, sig_refcount)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_drawobj_timeline, timelines)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_drawobj_timeline, count)];

// module-local | clang sizeof=1208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_driver {
    pub cdev: cdev, // offset=0
    pub major: u32, // offset=104
    _pad_0: [u8; 4],
    pub class: *mut class, // offset=112
    pub virtdev: device, // offset=120
    pub ptkobj: *mut kobject, // offset=944
    pub prockobj: *mut kobject, // offset=952
    pub devp: [*mut kgsl_device; 1], // offset=960
    pub process_list: list_head, // offset=968
    pub wp_list: list_head, // offset=984
    pub wp_list_lock: spinlock, // offset=1000
    _pad_1: [u8; 4],
    pub pagetable_list: list_head, // offset=1008
    pub ptlock: spinlock, // offset=1024
    _pad_2: [u8; 4],
    pub process_mutex: mutex, // offset=1032
    pub proclist_lock: rwlock, // offset=1056
    pub devlock: mutex, // offset=1064
    pub stats: __anon_rec_ea5c9d9de5b8, // offset=1088
    pub full_cache_threshold: u32, // offset=1168
    _pad_3: [u8; 4],
    pub workqueue: *mut workqueue_struct, // offset=1176
    pub lockless_workqueue: *mut workqueue_struct, // offset=1184
    pub pool_shrinker: *mut shrinker, // offset=1192
    pub reclaim_shrinker: *mut shrinker, // offset=1200
}
unsafe impl Sync for kgsl_driver {}
const _: [(); 1208] = [(); core::mem::size_of::<kgsl_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_driver, cdev)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_driver, major)];
const _: [(); 112] = [(); core::mem::offset_of!(kgsl_driver, class)];
const _: [(); 120] = [(); core::mem::offset_of!(kgsl_driver, virtdev)];
const _: [(); 944] = [(); core::mem::offset_of!(kgsl_driver, ptkobj)];
const _: [(); 952] = [(); core::mem::offset_of!(kgsl_driver, prockobj)];
const _: [(); 960] = [(); core::mem::offset_of!(kgsl_driver, devp)];
const _: [(); 968] = [(); core::mem::offset_of!(kgsl_driver, process_list)];
const _: [(); 984] = [(); core::mem::offset_of!(kgsl_driver, wp_list)];
const _: [(); 1000] = [(); core::mem::offset_of!(kgsl_driver, wp_list_lock)];
const _: [(); 1008] = [(); core::mem::offset_of!(kgsl_driver, pagetable_list)];
const _: [(); 1024] = [(); core::mem::offset_of!(kgsl_driver, ptlock)];
const _: [(); 1032] = [(); core::mem::offset_of!(kgsl_driver, process_mutex)];
const _: [(); 1056] = [(); core::mem::offset_of!(kgsl_driver, proclist_lock)];
const _: [(); 1064] = [(); core::mem::offset_of!(kgsl_driver, devlock)];
const _: [(); 1088] = [(); core::mem::offset_of!(kgsl_driver, stats)];
const _: [(); 1168] = [(); core::mem::offset_of!(kgsl_driver, full_cache_threshold)];
const _: [(); 1176] = [(); core::mem::offset_of!(kgsl_driver, workqueue)];
const _: [(); 1184] = [(); core::mem::offset_of!(kgsl_driver, lockless_workqueue)];
const _: [(); 1192] = [(); core::mem::offset_of!(kgsl_driver, pool_shrinker)];
const _: [(); 1200] = [(); core::mem::offset_of!(kgsl_driver, reclaim_shrinker)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_event {
    pub device: *mut kgsl_device, // offset=0
    pub context: *mut kgsl_context, // offset=8
    pub timestamp: u32, // offset=16
    _pad_0: [u8; 4],
    pub func: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_event_group, *mut core::ffi::c_void, i32)>, // offset=24
    pub r#priv: *mut core::ffi::c_void, // offset=32
    pub node: list_head, // offset=40
    pub created: u32, // offset=56
    _pad_1: [u8; 4],
    pub work: kthread_work, // offset=64
    pub result: i32, // offset=104
    _pad_2: [u8; 4],
    pub group: *mut kgsl_event_group, // offset=112
}
unsafe impl Sync for kgsl_event {}
const _: [(); 120] = [(); core::mem::size_of::<kgsl_event>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_event, device)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_event, context)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_event, timestamp)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_event, func)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_event, r#priv)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_event, node)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_event, created)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_event, work)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_event, result)];
const _: [(); 112] = [(); core::mem::offset_of!(kgsl_event, group)];

// module-local | clang sizeof=136 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_event_group {
    pub context: *mut kgsl_context, // offset=0
    pub lock: spinlock, // offset=8
    _pad_0: [u8; 4],
    pub events: list_head, // offset=16
    pub group: list_head, // offset=32
    pub processed: u32, // offset=48
    pub name: [u8; 64], // offset=52
    _pad_1: [u8; 4],
    pub readtimestamp: Option<unsafe extern "C" fn(*mut kgsl_device, *mut core::ffi::c_void, u32, *mut u32) -> i32>, // offset=120
    pub r#priv: *mut core::ffi::c_void, // offset=128
}
unsafe impl Sync for kgsl_event_group {}
const _: [(); 136] = [(); core::mem::size_of::<kgsl_event_group>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_event_group>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_event_group, context)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_event_group, lock)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_event_group, events)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_event_group, group)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_event_group, processed)];
const _: [(); 52] = [(); core::mem::offset_of!(kgsl_event_group, name)];
const _: [(); 120] = [(); core::mem::offset_of!(kgsl_event_group, readtimestamp)];
const _: [(); 128] = [(); core::mem::offset_of!(kgsl_event_group, r#priv)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_fault {
    pub fault: u64, // offset=0
    pub r#type: u32, // offset=8
    pub count: u32, // offset=12
    pub size: u32, // offset=16
    pub padding: u32, // offset=20
}
unsafe impl Sync for kgsl_fault {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_fault>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_fault>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_fault, fault)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_fault, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_fault, count)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_fault, size)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_fault, padding)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_fault_node {
    pub node: list_head, // offset=0
    pub r#type: u32, // offset=16
    _pad_0: [u8; 4],
    pub r#priv: *mut core::ffi::c_void, // offset=24
    pub time: i64, // offset=32
}
unsafe impl Sync for kgsl_fault_node {}
const _: [(); 40] = [(); core::mem::size_of::<kgsl_fault_node>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_fault_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_fault_node, node)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_fault_node, r#type)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_fault_node, r#priv)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_fault_node, time)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_fault_report {
    pub faultlist: u64, // offset=0
    pub faultnents: u32, // offset=8
    pub faultsize: u32, // offset=12
    pub context_id: u32, // offset=16
    pub padding: u32, // offset=20
}
unsafe impl Sync for kgsl_fault_report {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_fault_report>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_fault_report>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_fault_report, faultlist)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_fault_report, faultnents)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_fault_report, faultsize)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_fault_report, context_id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_fault_report, padding)];

// module-local | clang sizeof=304 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_functable {
    pub suspend_context: Option<unsafe extern "C" fn(*mut kgsl_device) -> i32>, // offset=0
    pub first_open: Option<unsafe extern "C" fn(*mut kgsl_device) -> i32>, // offset=8
    pub last_close: Option<unsafe extern "C" fn(*mut kgsl_device) -> i32>, // offset=16
    pub start: Option<unsafe extern "C" fn(*mut kgsl_device, i32) -> i32>, // offset=24
    pub stop: Option<unsafe extern "C" fn(*mut kgsl_device) -> i32>, // offset=32
    pub getproperty: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_device_getproperty) -> i32>, // offset=40
    pub getproperty_compat: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_device_getproperty) -> i32>, // offset=48
    pub waittimestamp: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_context, u32, u32) -> i32>, // offset=56
    pub readtimestamp: Option<unsafe extern "C" fn(*mut kgsl_device, *mut core::ffi::c_void, u32, *mut u32) -> i32>, // offset=64
    pub queue_cmds: Option<unsafe extern "C" fn(*mut kgsl_device_private, *mut kgsl_context, *mut *mut kgsl_drawobj, u32, *mut u32) -> i32>, // offset=72
    pub power_stats: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_power_stats)>, // offset=80
    pub snapshot: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_snapshot, *mut kgsl_context, *mut kgsl_context)>, // offset=88
    pub drain_and_idle: Option<unsafe extern "C" fn(*mut kgsl_device) -> i32>, // offset=96
    pub device_private_create: Option<unsafe extern "C" fn() -> *mut kgsl_device_private>, // offset=104
    pub device_private_destroy: Option<unsafe extern "C" fn(*mut kgsl_device_private)>, // offset=112
    pub drawctxt_create: Option<unsafe extern "C" fn(*mut kgsl_device_private, *mut u32) -> *mut kgsl_context>, // offset=120
    pub drawctxt_detach: Option<unsafe extern "C" fn(*mut kgsl_context)>, // offset=128
    pub drawctxt_destroy: Option<unsafe extern "C" fn(*mut kgsl_context)>, // offset=136
    pub drawctxt_dump: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_context)>, // offset=144
    pub ioctl: Option<unsafe extern "C" fn(*mut kgsl_device_private, u32, u64) -> i64>, // offset=152
    pub compat_ioctl: Option<unsafe extern "C" fn(*mut kgsl_device_private, u32, u64) -> i64>, // offset=160
    pub setproperty: Option<unsafe extern "C" fn(*mut kgsl_device_private, u32, *mut core::ffi::c_void, u32) -> i32>, // offset=168
    pub setproperty_compat: Option<unsafe extern "C" fn(*mut kgsl_device_private, u32, *mut core::ffi::c_void, u32) -> i32>, // offset=176
    pub drawctxt_sched: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_context)>, // offset=184
    pub resume: Option<unsafe extern "C" fn(*mut kgsl_device)>, // offset=192
    pub regulator_enable: Option<unsafe extern "C" fn(*mut kgsl_device) -> i32>, // offset=200
    pub is_hw_collapsible: Option<unsafe extern "C" fn(*mut kgsl_device) -> bool>, // offset=208
    pub regulator_disable: Option<unsafe extern "C" fn(*mut kgsl_device)>, // offset=216
    pub pwrlevel_change_settings: Option<unsafe extern "C" fn(*mut kgsl_device, u32, u32, bool)>, // offset=224
    pub query_property_list: Option<unsafe extern "C" fn(*mut kgsl_device, *mut u32, u32) -> i32>, // offset=232
    pub is_hwcg_on: Option<unsafe extern "C" fn(*mut kgsl_device) -> bool>, // offset=240
    pub gpu_clock_set: Option<unsafe extern "C" fn(*mut kgsl_device, u32) -> i32>, // offset=248
    pub gpu_bus_set: Option<unsafe extern "C" fn(*mut kgsl_device, i32, u32) -> i32>, // offset=256
    pub deassert_gbif_halt: Option<unsafe extern "C" fn(*mut kgsl_device)>, // offset=264
    pub queue_recurring_cmd: Option<unsafe extern "C" fn(*mut kgsl_device_private, *mut kgsl_context, *mut kgsl_drawobj) -> i32>, // offset=272
    pub dequeue_recurring_cmd: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_context) -> i32>, // offset=280
    pub set_isdb_breakpoint_registers: Option<unsafe extern "C" fn(*mut kgsl_device)>, // offset=288
    pub create_hw_fence: Option<unsafe extern "C" fn(*mut kgsl_device, *mut kgsl_sync_fence)>, // offset=296
}
unsafe impl Sync for kgsl_functable {}
const _: [(); 304] = [(); core::mem::size_of::<kgsl_functable>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_functable>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_functable, suspend_context)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_functable, first_open)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_functable, last_close)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_functable, start)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_functable, stop)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_functable, getproperty)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_functable, getproperty_compat)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_functable, waittimestamp)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_functable, readtimestamp)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_functable, queue_cmds)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_functable, power_stats)];
const _: [(); 88] = [(); core::mem::offset_of!(kgsl_functable, snapshot)];
const _: [(); 96] = [(); core::mem::offset_of!(kgsl_functable, drain_and_idle)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_functable, device_private_create)];
const _: [(); 112] = [(); core::mem::offset_of!(kgsl_functable, device_private_destroy)];
const _: [(); 120] = [(); core::mem::offset_of!(kgsl_functable, drawctxt_create)];
const _: [(); 128] = [(); core::mem::offset_of!(kgsl_functable, drawctxt_detach)];
const _: [(); 136] = [(); core::mem::offset_of!(kgsl_functable, drawctxt_destroy)];
const _: [(); 144] = [(); core::mem::offset_of!(kgsl_functable, drawctxt_dump)];
const _: [(); 152] = [(); core::mem::offset_of!(kgsl_functable, ioctl)];
const _: [(); 160] = [(); core::mem::offset_of!(kgsl_functable, compat_ioctl)];
const _: [(); 168] = [(); core::mem::offset_of!(kgsl_functable, setproperty)];
const _: [(); 176] = [(); core::mem::offset_of!(kgsl_functable, setproperty_compat)];
const _: [(); 184] = [(); core::mem::offset_of!(kgsl_functable, drawctxt_sched)];
const _: [(); 192] = [(); core::mem::offset_of!(kgsl_functable, resume)];
const _: [(); 200] = [(); core::mem::offset_of!(kgsl_functable, regulator_enable)];
const _: [(); 208] = [(); core::mem::offset_of!(kgsl_functable, is_hw_collapsible)];
const _: [(); 216] = [(); core::mem::offset_of!(kgsl_functable, regulator_disable)];
const _: [(); 224] = [(); core::mem::offset_of!(kgsl_functable, pwrlevel_change_settings)];
const _: [(); 232] = [(); core::mem::offset_of!(kgsl_functable, query_property_list)];
const _: [(); 240] = [(); core::mem::offset_of!(kgsl_functable, is_hwcg_on)];
const _: [(); 248] = [(); core::mem::offset_of!(kgsl_functable, gpu_clock_set)];
const _: [(); 256] = [(); core::mem::offset_of!(kgsl_functable, gpu_bus_set)];
const _: [(); 264] = [(); core::mem::offset_of!(kgsl_functable, deassert_gbif_halt)];
const _: [(); 272] = [(); core::mem::offset_of!(kgsl_functable, queue_recurring_cmd)];
const _: [(); 280] = [(); core::mem::offset_of!(kgsl_functable, dequeue_recurring_cmd)];
const _: [(); 288] = [(); core::mem::offset_of!(kgsl_functable, set_isdb_breakpoint_registers)];
const _: [(); 296] = [(); core::mem::offset_of!(kgsl_functable, create_hw_fence)];

// module-local | clang sizeof=232 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_global_memdesc {
    pub memdesc: kgsl_memdesc, // offset=0
    pub name: *const u8, // offset=208
    pub node: list_head, // offset=216
}
unsafe impl Sync for kgsl_global_memdesc {}
const _: [(); 232] = [(); core::mem::size_of::<kgsl_global_memdesc>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_global_memdesc>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_global_memdesc, memdesc)];
const _: [(); 208] = [(); core::mem::offset_of!(kgsl_global_memdesc, name)];
const _: [(); 216] = [(); core::mem::offset_of!(kgsl_global_memdesc, node)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gmu_trace {
    pub md: *mut kgsl_memdesc, // offset=0
    pub seq_num: u16, // offset=8
    pub reset_hdr: bool, // offset=10
    _pad_0: [u8; 5],
}
unsafe impl Sync for kgsl_gmu_trace {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_gmu_trace>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gmu_trace>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gmu_trace, md)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gmu_trace, seq_num)];
const _: [(); 10] = [(); core::mem::offset_of!(kgsl_gmu_trace, reset_hdr)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_aux_command {
    pub flags: u64, // offset=0
    pub cmdlist: u64, // offset=8
    pub cmdsize: u32, // offset=16
    pub numcmds: u32, // offset=20
    pub synclist: u64, // offset=24
    pub syncsize: u32, // offset=32
    pub numsyncs: u32, // offset=36
    pub context_id: u32, // offset=40
    pub timestamp: u32, // offset=44
}
unsafe impl Sync for kgsl_gpu_aux_command {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_gpu_aux_command>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpu_aux_command>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_aux_command, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpu_aux_command, cmdlist)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpu_aux_command, cmdsize)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_gpu_aux_command, numcmds)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpu_aux_command, synclist)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_gpu_aux_command, syncsize)];
const _: [(); 36] = [(); core::mem::offset_of!(kgsl_gpu_aux_command, numsyncs)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_gpu_aux_command, context_id)];
const _: [(); 44] = [(); core::mem::offset_of!(kgsl_gpu_aux_command, timestamp)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_aux_command_bind {
    pub rangeslist: u64, // offset=0
    pub numranges: u64, // offset=8
    pub rangesize: u64, // offset=16
    pub target: u32, // offset=24
    pub padding: u32, // offset=28
}
unsafe impl Sync for kgsl_gpu_aux_command_bind {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_gpu_aux_command_bind>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpu_aux_command_bind>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_bind, rangeslist)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_bind, numranges)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_bind, rangesize)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_bind, target)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_bind, padding)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_aux_command_generic {
    pub r#priv: u64, // offset=0
    pub size: u64, // offset=8
    pub r#type: u32, // offset=16
    pub padding: u32, // offset=20
}
unsafe impl Sync for kgsl_gpu_aux_command_generic {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_gpu_aux_command_generic>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpu_aux_command_generic>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_generic, r#priv)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_generic, size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_generic, r#type)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_generic, padding)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_aux_command_timeline {
    pub timelines: u64, // offset=0
    pub count: u32, // offset=8
    pub timelines_size: u32, // offset=12
}
unsafe impl Sync for kgsl_gpu_aux_command_timeline {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_gpu_aux_command_timeline>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpu_aux_command_timeline>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_timeline, timelines)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_timeline, count)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_gpu_aux_command_timeline, timelines_size)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_command {
    pub flags: u64, // offset=0
    pub cmdlist: u64, // offset=8
    pub cmdsize: u32, // offset=16
    pub numcmds: u32, // offset=20
    pub objlist: u64, // offset=24
    pub objsize: u32, // offset=32
    pub numobjs: u32, // offset=36
    pub synclist: u64, // offset=40
    pub syncsize: u32, // offset=48
    pub numsyncs: u32, // offset=52
    pub context_id: u32, // offset=56
    pub timestamp: u32, // offset=60
}
unsafe impl Sync for kgsl_gpu_command {}
const _: [(); 64] = [(); core::mem::size_of::<kgsl_gpu_command>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpu_command>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_command, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpu_command, cmdlist)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpu_command, cmdsize)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_gpu_command, numcmds)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpu_command, objlist)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_gpu_command, objsize)];
const _: [(); 36] = [(); core::mem::offset_of!(kgsl_gpu_command, numobjs)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_gpu_command, synclist)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_gpu_command, syncsize)];
const _: [(); 52] = [(); core::mem::offset_of!(kgsl_gpu_command, numsyncs)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_gpu_command, context_id)];
const _: [(); 60] = [(); core::mem::offset_of!(kgsl_gpu_command, timestamp)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_event_fence {
    pub fd: i32, // offset=0
}
unsafe impl Sync for kgsl_gpu_event_fence {}
const _: [(); 4] = [(); core::mem::size_of::<kgsl_gpu_event_fence>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_gpu_event_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_event_fence, fd)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_event_timestamp {
    pub context_id: u32, // offset=0
    pub timestamp: u32, // offset=4
}
unsafe impl Sync for kgsl_gpu_event_timestamp {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_gpu_event_timestamp>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_gpu_event_timestamp>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_event_timestamp, context_id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_gpu_event_timestamp, timestamp)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_freq_stat {
    pub freq: u32, // offset=0
    _pad_0: [u8; 4],
    pub active_time: u64, // offset=8
    pub idle_time: u64, // offset=16
}
unsafe impl Sync for kgsl_gpu_freq_stat {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_gpu_freq_stat>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpu_freq_stat>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_freq_stat, freq)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpu_freq_stat, active_time)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpu_freq_stat, idle_time)];

// module-local | clang sizeof=32 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_model {
    pub gpu_model: [u8; 32], // offset=0
}
unsafe impl Sync for kgsl_gpu_model {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_gpu_model>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_gpu_model>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_model, gpu_model)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpu_sysfs_attr {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kgsl_device, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kgsl_device, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for kgsl_gpu_sysfs_attr {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_gpu_sysfs_attr>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpu_sysfs_attr>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpu_sysfs_attr, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpu_sysfs_attr, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpu_sysfs_attr, store)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpumem_alloc {
    pub gpuaddr: u64, // offset=0
    pub size: u64, // offset=8
    pub flags: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_gpumem_alloc {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_gpumem_alloc>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpumem_alloc>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpumem_alloc, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpumem_alloc, size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpumem_alloc, flags)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpumem_alloc_id {
    pub id: u32, // offset=0
    pub flags: u32, // offset=4
    pub size: u64, // offset=8
    pub mmapsize: u64, // offset=16
    pub gpuaddr: u64, // offset=24
    pub __pad: [u64; 2], // offset=32
}
unsafe impl Sync for kgsl_gpumem_alloc_id {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_gpumem_alloc_id>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpumem_alloc_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpumem_alloc_id, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_gpumem_alloc_id, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpumem_alloc_id, size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpumem_alloc_id, mmapsize)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpumem_alloc_id, gpuaddr)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_gpumem_alloc_id, __pad)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpumem_bind_range {
    pub child_offset: u64, // offset=0
    pub target_offset: u64, // offset=8
    pub length: u64, // offset=16
    pub child_id: u32, // offset=24
    pub op: u32, // offset=28
}
unsafe impl Sync for kgsl_gpumem_bind_range {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_gpumem_bind_range>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpumem_bind_range>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpumem_bind_range, child_offset)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpumem_bind_range, target_offset)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpumem_bind_range, length)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpumem_bind_range, child_id)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_gpumem_bind_range, op)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpumem_bind_ranges {
    pub ranges: u64, // offset=0
    pub ranges_nents: u32, // offset=8
    pub ranges_size: u32, // offset=12
    pub id: u32, // offset=16
    pub flags: u32, // offset=20
    pub fence_id: i32, // offset=24
    pub padding: u32, // offset=28
}
unsafe impl Sync for kgsl_gpumem_bind_ranges {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_gpumem_bind_ranges>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpumem_bind_ranges>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpumem_bind_ranges, ranges)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpumem_bind_ranges, ranges_nents)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_gpumem_bind_ranges, ranges_size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpumem_bind_ranges, id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_gpumem_bind_ranges, flags)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpumem_bind_ranges, fence_id)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_gpumem_bind_ranges, padding)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpumem_free_id {
    pub id: u32, // offset=0
    pub __pad: u32, // offset=4
}
unsafe impl Sync for kgsl_gpumem_free_id {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_gpumem_free_id>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_gpumem_free_id>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpumem_free_id, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_gpumem_free_id, __pad)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpumem_get_info {
    pub gpuaddr: u64, // offset=0
    pub id: u32, // offset=8
    pub flags: u32, // offset=12
    pub size: u64, // offset=16
    pub mmapsize: u64, // offset=24
    pub useraddr: u64, // offset=32
    pub __pad: [u64; 4], // offset=40
}
unsafe impl Sync for kgsl_gpumem_get_info {}
const _: [(); 72] = [(); core::mem::size_of::<kgsl_gpumem_get_info>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpumem_get_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpumem_get_info, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpumem_get_info, id)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_gpumem_get_info, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpumem_get_info, size)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpumem_get_info, mmapsize)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_gpumem_get_info, useraddr)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_gpumem_get_info, __pad)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpumem_sync_cache {
    pub gpuaddr: u64, // offset=0
    pub id: u32, // offset=8
    pub op: u32, // offset=12
    pub offset: u64, // offset=16
    pub length: u64, // offset=24
}
unsafe impl Sync for kgsl_gpumem_sync_cache {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_gpumem_sync_cache>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpumem_sync_cache>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpumem_sync_cache, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpumem_sync_cache, id)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_gpumem_sync_cache, op)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpumem_sync_cache, offset)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpumem_sync_cache, length)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpumem_sync_cache_bulk {
    pub id_list: *mut u32, // offset=0
    pub count: u32, // offset=8
    pub op: u32, // offset=12
    pub __pad: [u32; 2], // offset=16
}
unsafe impl Sync for kgsl_gpumem_sync_cache_bulk {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_gpumem_sync_cache_bulk>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpumem_sync_cache_bulk>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpumem_sync_cache_bulk, id_list)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpumem_sync_cache_bulk, count)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_gpumem_sync_cache_bulk, op)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpumem_sync_cache_bulk, __pad)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpuobj_alloc {
    pub size: u64, // offset=0
    pub flags: u64, // offset=8
    pub va_len: u64, // offset=16
    pub mmapsize: u64, // offset=24
    pub id: u32, // offset=32
    pub metadata_len: u32, // offset=36
    pub metadata: u64, // offset=40
}
unsafe impl Sync for kgsl_gpuobj_alloc {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_gpuobj_alloc>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpuobj_alloc>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpuobj_alloc, size)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpuobj_alloc, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpuobj_alloc, va_len)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpuobj_alloc, mmapsize)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_gpuobj_alloc, id)];
const _: [(); 36] = [(); core::mem::offset_of!(kgsl_gpuobj_alloc, metadata_len)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_gpuobj_alloc, metadata)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpuobj_free {
    pub flags: u64, // offset=0
    pub r#priv: u64, // offset=8
    pub id: u32, // offset=16
    pub r#type: u32, // offset=20
    pub len: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_gpuobj_free {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_gpuobj_free>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpuobj_free>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpuobj_free, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpuobj_free, r#priv)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpuobj_free, id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_gpuobj_free, r#type)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpuobj_free, len)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpuobj_import {
    pub r#priv: u64, // offset=0
    pub priv_len: u64, // offset=8
    pub flags: u64, // offset=16
    pub r#type: u32, // offset=24
    pub id: u32, // offset=28
}
unsafe impl Sync for kgsl_gpuobj_import {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_gpuobj_import>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpuobj_import>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpuobj_import, r#priv)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpuobj_import, priv_len)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpuobj_import, flags)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpuobj_import, r#type)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_gpuobj_import, id)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpuobj_import_dma_buf {
    pub fd: i32, // offset=0
}
unsafe impl Sync for kgsl_gpuobj_import_dma_buf {}
const _: [(); 4] = [(); core::mem::size_of::<kgsl_gpuobj_import_dma_buf>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_gpuobj_import_dma_buf>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpuobj_import_dma_buf, fd)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpuobj_import_useraddr {
    pub virtaddr: u64, // offset=0
}
unsafe impl Sync for kgsl_gpuobj_import_useraddr {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_gpuobj_import_useraddr>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpuobj_import_useraddr>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpuobj_import_useraddr, virtaddr)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpuobj_info {
    pub gpuaddr: u64, // offset=0
    pub flags: u64, // offset=8
    pub size: u64, // offset=16
    pub va_len: u64, // offset=24
    pub va_addr: u64, // offset=32
    pub id: u32, // offset=40
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_gpuobj_info {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_gpuobj_info>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpuobj_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpuobj_info, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpuobj_info, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpuobj_info, size)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpuobj_info, va_len)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_gpuobj_info, va_addr)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_gpuobj_info, id)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpuobj_set_info {
    pub flags: u64, // offset=0
    pub metadata: u64, // offset=8
    pub id: u32, // offset=16
    pub metadata_len: u32, // offset=20
    pub r#type: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_gpuobj_set_info {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_gpuobj_set_info>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpuobj_set_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpuobj_set_info, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpuobj_set_info, metadata)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpuobj_set_info, id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_gpuobj_set_info, metadata_len)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_gpuobj_set_info, r#type)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpuobj_sync {
    pub objs: u64, // offset=0
    pub obj_len: u32, // offset=8
    pub count: u32, // offset=12
}
unsafe impl Sync for kgsl_gpuobj_sync {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_gpuobj_sync>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpuobj_sync>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpuobj_sync, objs)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpuobj_sync, obj_len)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_gpuobj_sync, count)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_gpuobj_sync_obj {
    pub offset: u64, // offset=0
    pub length: u64, // offset=8
    pub id: u32, // offset=16
    pub op: u32, // offset=20
}
unsafe impl Sync for kgsl_gpuobj_sync_obj {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_gpuobj_sync_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_gpuobj_sync_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_gpuobj_sync_obj, offset)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_gpuobj_sync_obj, length)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_gpuobj_sync_obj, id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_gpuobj_sync_obj, op)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_ibdesc {
    pub gpuaddr: u64, // offset=0
    pub __pad: u64, // offset=8
    pub sizedwords: u64, // offset=16
    pub ctrl: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_ibdesc {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_ibdesc>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_ibdesc>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_ibdesc, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_ibdesc, __pad)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_ibdesc, sizedwords)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_ibdesc, ctrl)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_ioctl {
    pub cmd: u32, // offset=0
    _pad_0: [u8; 4],
    pub func: Option<unsafe extern "C" fn(*mut kgsl_device_private, u32, *mut core::ffi::c_void) -> i64>, // offset=8
}
unsafe impl Sync for kgsl_ioctl {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_ioctl>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_ioctl>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_ioctl, cmd)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_ioctl, func)];

// module-local | clang sizeof=1368 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_iommu {
    pub user_context: kgsl_iommu_context, // offset=0
    pub secure_context: kgsl_iommu_context, // offset=272
    pub lpac_context: kgsl_iommu_context, // offset=544
    pub regbase: *mut core::ffi::c_void, // offset=816
    pub setstate: *mut kgsl_memdesc, // offset=824
    pub clk_enable_count: atomic_t, // offset=832
    _pad_0: [u8; 4],
    pub clks: *mut clk_bulk_data, // offset=840
    pub num_clks: i32, // offset=848
    _pad_1: [u8; 4],
    pub smmu_info: *mut kgsl_memdesc, // offset=856
    pub pdev: *mut platform_device, // offset=864
    pub ppt_active: bool, // offset=872
    _pad_2: [u8; 3],
    pub cb0_offset: u32, // offset=876
    pub pagesize: u32, // offset=880
    _pad_3: [u8; 4],
    pub cx_regulator: *mut regulator, // offset=888
    pub pf_type_counts: [u32; 6], // offset=896
    pub pf_procs: [kgsl_iommu_pf_proc; 10], // offset=920
    pub pf_stats_lock: rwlock, // offset=1360
}
unsafe impl Sync for kgsl_iommu {}
const _: [(); 1368] = [(); core::mem::size_of::<kgsl_iommu>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_iommu>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_iommu, user_context)];
const _: [(); 272] = [(); core::mem::offset_of!(kgsl_iommu, secure_context)];
const _: [(); 544] = [(); core::mem::offset_of!(kgsl_iommu, lpac_context)];
const _: [(); 816] = [(); core::mem::offset_of!(kgsl_iommu, regbase)];
const _: [(); 824] = [(); core::mem::offset_of!(kgsl_iommu, setstate)];
const _: [(); 832] = [(); core::mem::offset_of!(kgsl_iommu, clk_enable_count)];
const _: [(); 840] = [(); core::mem::offset_of!(kgsl_iommu, clks)];
const _: [(); 848] = [(); core::mem::offset_of!(kgsl_iommu, num_clks)];
const _: [(); 856] = [(); core::mem::offset_of!(kgsl_iommu, smmu_info)];
const _: [(); 864] = [(); core::mem::offset_of!(kgsl_iommu, pdev)];
const _: [(); 872] = [(); core::mem::offset_of!(kgsl_iommu, ppt_active)];
const _: [(); 876] = [(); core::mem::offset_of!(kgsl_iommu, cb0_offset)];
const _: [(); 880] = [(); core::mem::offset_of!(kgsl_iommu, pagesize)];
const _: [(); 888] = [(); core::mem::offset_of!(kgsl_iommu, cx_regulator)];
const _: [(); 896] = [(); core::mem::offset_of!(kgsl_iommu, pf_type_counts)];
const _: [(); 920] = [(); core::mem::offset_of!(kgsl_iommu, pf_procs)];
const _: [(); 1360] = [(); core::mem::offset_of!(kgsl_iommu, pf_stats_lock)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_iommu_addr_entry {
    pub base: u64, // offset=0
    pub size: u64, // offset=8
    pub node: rb_node, // offset=16
}
unsafe impl Sync for kgsl_iommu_addr_entry {}
const _: [(); 40] = [(); core::mem::size_of::<kgsl_iommu_addr_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_iommu_addr_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_iommu_addr_entry, base)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_iommu_addr_entry, size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_iommu_addr_entry, node)];

// module-local | clang sizeof=272 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_iommu_context {
    pub pdev: *mut platform_device, // offset=0
    pub name: *const u8, // offset=8
    pub cb_num: i32, // offset=16
    _pad_0: [u8; 4],
    pub kgsldev: *mut kgsl_device, // offset=24
    pub stalled_on_fault: bool, // offset=32
    _pad_1: [u8; 7],
    pub ratelimit: ratelimit_state, // offset=40
    pub domain: *mut iommu_domain, // offset=72
    pub adreno_smmu: adreno_smmu_priv, // offset=80
}
unsafe impl Sync for kgsl_iommu_context {}
const _: [(); 272] = [(); core::mem::size_of::<kgsl_iommu_context>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_iommu_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_iommu_context, pdev)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_iommu_context, name)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_iommu_context, cb_num)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_iommu_context, kgsldev)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_iommu_context, stalled_on_fault)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_iommu_context, ratelimit)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_iommu_context, domain)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_iommu_context, adreno_smmu)];

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_iommu_pf_proc {
    pub comm: [u8; 16], // offset=0
    pub pf_count: u32, // offset=16
    pub pf_type_counts: [u32; 6], // offset=20
}
unsafe impl Sync for kgsl_iommu_pf_proc {}
const _: [(); 44] = [(); core::mem::size_of::<kgsl_iommu_pf_proc>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_iommu_pf_proc>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_iommu_pf_proc, comm)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_iommu_pf_proc, pf_count)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_iommu_pf_proc, pf_type_counts)];

// module-local | clang sizeof=352 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_iommu_pt {
    pub base: kgsl_pagetable, // offset=0
    pub ttbr0: u64, // offset=192
    pub pgtbl_ops: *mut io_pgtable_ops, // offset=200
    pub info: qcom_io_pgtable_info, // offset=208
}
unsafe impl Sync for kgsl_iommu_pt {}
const _: [(); 352] = [(); core::mem::size_of::<kgsl_iommu_pt>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_iommu_pt>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_iommu_pt, base)];
const _: [(); 192] = [(); core::mem::offset_of!(kgsl_iommu_pt, ttbr0)];
const _: [(); 200] = [(); core::mem::offset_of!(kgsl_iommu_pt, pgtbl_ops)];
const _: [(); 208] = [(); core::mem::offset_of!(kgsl_iommu_pt, info)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_log_header {
    pub magic: u32, // offset=0
    pub pid: i32, // offset=4
    pub time: u64, // offset=8
    pub event: u32, // offset=16
    pub size: u32, // offset=20
}
unsafe impl Sync for kgsl_log_header {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_log_header>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_log_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_log_header, magic)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_log_header, pid)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_log_header, time)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_log_header, event)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_log_header, size)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_mailbox {
    pub client: mbox_client, // offset=0
    pub channel: *mut mbox_chan, // offset=56
}
unsafe impl Sync for kgsl_mailbox {}
const _: [(); 64] = [(); core::mem::size_of::<kgsl_mailbox>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_mailbox>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_mailbox, client)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_mailbox, channel)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_map_user_mem {
    pub fd: i32, // offset=0
    _pad_0: [u8; 4],
    pub gpuaddr: u64, // offset=8
    pub len: u64, // offset=16
    pub offset: u64, // offset=24
    pub hostptr: u64, // offset=32
    pub memtype: u32, // offset=40
    pub flags: u32, // offset=44
}
unsafe impl Sync for kgsl_map_user_mem {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_map_user_mem>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_map_user_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_map_user_mem, fd)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_map_user_mem, gpuaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_map_user_mem, len)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_map_user_mem, offset)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_map_user_mem, hostptr)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_map_user_mem, memtype)];
const _: [(); 44] = [(); core::mem::offset_of!(kgsl_map_user_mem, flags)];

// module-local | clang sizeof=376 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_mem_entry {
    pub refcount: kref, // offset=0
    _pad_0: [u8; 4],
    pub memdesc: kgsl_memdesc, // offset=8
    pub priv_data: *mut core::ffi::c_void, // offset=216
    pub node: rb_node, // offset=224
    pub id: u32, // offset=248
    _pad_1: [u8; 4],
    pub r#priv: *mut kgsl_process_private, // offset=256
    pub pending_free: i32, // offset=264
    pub metadata: [u8; 65], // offset=268
    _pad_2: [u8; 3],
    pub work: work_struct, // offset=336
    pub map_count: atomic_t, // offset=368
    pub vbo_count: atomic_t, // offset=372
}
unsafe impl Sync for kgsl_mem_entry {}
const _: [(); 376] = [(); core::mem::size_of::<kgsl_mem_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_mem_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_mem_entry, refcount)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_mem_entry, memdesc)];
const _: [(); 216] = [(); core::mem::offset_of!(kgsl_mem_entry, priv_data)];
const _: [(); 224] = [(); core::mem::offset_of!(kgsl_mem_entry, node)];
const _: [(); 248] = [(); core::mem::offset_of!(kgsl_mem_entry, id)];
const _: [(); 256] = [(); core::mem::offset_of!(kgsl_mem_entry, r#priv)];
const _: [(); 264] = [(); core::mem::offset_of!(kgsl_mem_entry, pending_free)];
const _: [(); 268] = [(); core::mem::offset_of!(kgsl_mem_entry, metadata)];
const _: [(); 336] = [(); core::mem::offset_of!(kgsl_mem_entry, work)];
const _: [(); 368] = [(); core::mem::offset_of!(kgsl_mem_entry, map_count)];
const _: [(); 372] = [(); core::mem::offset_of!(kgsl_mem_entry, vbo_count)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_mem_entry_attribute {
    pub attr: kgsl_process_attribute, // offset=0
    pub memtype: i32, // offset=32
    _pad_0: [u8; 4],
    pub show: Option<unsafe extern "C" fn(*mut kgsl_process_private, i32, *mut u8) -> i64>, // offset=40
}
unsafe impl Sync for kgsl_mem_entry_attribute {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_mem_entry_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_mem_entry_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_mem_entry_attribute, attr)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_mem_entry_attribute, memtype)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_mem_entry_attribute, show)];

// module-local | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_memdesc {
    pub pagetable: *mut kgsl_pagetable, // offset=0
    pub hostptr: *mut core::ffi::c_void, // offset=8
    pub hostptr_count: u32, // offset=16
    _pad_0: [u8; 4],
    pub gpuaddr: u64, // offset=24
    pub physaddr: u64, // offset=32
    pub size: u64, // offset=40
    pub r#priv: atomic_t, // offset=48
    _pad_1: [u8; 4],
    pub sgt: *mut sg_table, // offset=56
    pub ops: *const kgsl_memdesc_ops, // offset=64
    pub flags: u64, // offset=72
    pub dev: *mut device, // offset=80
    pub attrs: u64, // offset=88
    pub pages: *mut *mut page, // offset=96
    pub page_count: u32, // offset=104
    _pad_2: [u8; 4],
    pub lock: mutex, // offset=112
    pub shmem_filp: *mut file, // offset=136
    pub ranges: rb_root_cached, // offset=144
    pub ranges_lock: mutex, // offset=160
    pub gmuaddr: u32, // offset=184
    _pad_3: [u8; 4],
    pub shmem_page_list: list_head, // offset=192
}
unsafe impl Sync for kgsl_memdesc {}
const _: [(); 208] = [(); core::mem::size_of::<kgsl_memdesc>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_memdesc>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_memdesc, pagetable)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_memdesc, hostptr)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_memdesc, hostptr_count)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_memdesc, gpuaddr)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_memdesc, physaddr)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_memdesc, size)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_memdesc, r#priv)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_memdesc, sgt)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_memdesc, ops)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_memdesc, flags)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_memdesc, dev)];
const _: [(); 88] = [(); core::mem::offset_of!(kgsl_memdesc, attrs)];
const _: [(); 96] = [(); core::mem::offset_of!(kgsl_memdesc, pages)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_memdesc, page_count)];
const _: [(); 112] = [(); core::mem::offset_of!(kgsl_memdesc, lock)];
const _: [(); 136] = [(); core::mem::offset_of!(kgsl_memdesc, shmem_filp)];
const _: [(); 144] = [(); core::mem::offset_of!(kgsl_memdesc, ranges)];
const _: [(); 160] = [(); core::mem::offset_of!(kgsl_memdesc, ranges_lock)];
const _: [(); 184] = [(); core::mem::offset_of!(kgsl_memdesc, gmuaddr)];
const _: [(); 192] = [(); core::mem::offset_of!(kgsl_memdesc, shmem_page_list)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_memdesc_bind_range {
    pub entry: *mut kgsl_mem_entry, // offset=0
    pub range: interval_tree_node, // offset=8
}
unsafe impl Sync for kgsl_memdesc_bind_range {}
const _: [(); 56] = [(); core::mem::size_of::<kgsl_memdesc_bind_range>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_memdesc_bind_range>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_memdesc_bind_range, entry)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_memdesc_bind_range, range)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_memdesc_ops {
    pub vmflags: u32, // offset=0
    _pad_0: [u8; 4],
    pub vmfault: Option<unsafe extern "C" fn(*mut kgsl_memdesc, *mut vm_area_struct, *mut vm_fault) -> u32>, // offset=8
    pub free: Option<unsafe extern "C" fn(*mut kgsl_memdesc)>, // offset=16
    pub map_kernel: Option<unsafe extern "C" fn(*mut kgsl_memdesc) -> i32>, // offset=24
    pub unmap_kernel: Option<unsafe extern "C" fn(*mut kgsl_memdesc)>, // offset=32
    pub put_gpuaddr: Option<unsafe extern "C" fn(*mut kgsl_memdesc)>, // offset=40
}
unsafe impl Sync for kgsl_memdesc_ops {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_memdesc_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_memdesc_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_memdesc_ops, vmflags)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_memdesc_ops, vmfault)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_memdesc_ops, free)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_memdesc_ops, map_kernel)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_memdesc_ops, unmap_kernel)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_memdesc_ops, put_gpuaddr)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_memobj_node {
    pub node: list_head, // offset=0
    pub id: u32, // offset=16
    _pad_0: [u8; 4],
    pub offset: u64, // offset=24
    pub gpuaddr: u64, // offset=32
    pub size: u64, // offset=40
    pub flags: u64, // offset=48
    pub r#priv: u64, // offset=56
}
unsafe impl Sync for kgsl_memobj_node {}
const _: [(); 64] = [(); core::mem::size_of::<kgsl_memobj_node>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_memobj_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_memobj_node, node)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_memobj_node, id)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_memobj_node, offset)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_memobj_node, gpuaddr)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_memobj_node, size)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_memobj_node, flags)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_memobj_node, r#priv)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_memtype {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub attr: attribute, // offset=8
}
unsafe impl Sync for kgsl_memtype {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_memtype>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_memtype>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_memtype, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_memtype, attr)];

// module-local | clang sizeof=1432 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_mmu {
    pub flags: u64, // offset=0
    pub r#type: u32, // offset=8
    pub subtype: u32, // offset=12
    pub defaultpagetable: *mut kgsl_pagetable, // offset=16
    pub securepagetable: *mut kgsl_pagetable, // offset=24
    pub mmu_ops: *const kgsl_mmu_ops, // offset=32
    pub secured: bool, // offset=40
    _pad_0: [u8; 7],
    pub features: u64, // offset=48
    pub pfpolicy: u64, // offset=56
    pub iommu: kgsl_iommu, // offset=64
}
unsafe impl Sync for kgsl_mmu {}
const _: [(); 1432] = [(); core::mem::size_of::<kgsl_mmu>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_mmu>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_mmu, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_mmu, r#type)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_mmu, subtype)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_mmu, defaultpagetable)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_mmu, securepagetable)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_mmu, mmu_ops)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_mmu, secured)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_mmu, features)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_mmu, pfpolicy)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_mmu, iommu)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_mmu_ops {
    pub mmu_close: Option<unsafe extern "C" fn(*mut kgsl_mmu)>, // offset=0
    pub mmu_start: Option<unsafe extern "C" fn(*mut kgsl_mmu) -> i32>, // offset=8
    pub mmu_ctx_terminated_on_fault: Option<unsafe extern "C" fn(*mut kgsl_mmu) -> bool>, // offset=16
    pub mmu_get_current_ttbr0: Option<unsafe extern "C" fn(*mut kgsl_mmu, *mut kgsl_context) -> u64>, // offset=24
    pub mmu_pagefault_resume: Option<unsafe extern "C" fn(*mut kgsl_mmu, bool)>, // offset=32
    pub mmu_clear_fsr: Option<unsafe extern "C" fn(*mut kgsl_mmu)>, // offset=40
    pub mmu_enable_clk: Option<unsafe extern "C" fn(*mut kgsl_mmu)>, // offset=48
    pub mmu_disable_clk: Option<unsafe extern "C" fn(*mut kgsl_mmu)>, // offset=56
    pub mmu_set_pf_policy: Option<unsafe extern "C" fn(*mut kgsl_mmu, u64) -> i32>, // offset=64
    pub mmu_init_pt: Option<unsafe extern "C" fn(*mut kgsl_mmu, *mut kgsl_pagetable) -> i32>, // offset=72
    pub mmu_getpagetable: Option<unsafe extern "C" fn(*mut kgsl_mmu, u64) -> *mut kgsl_pagetable>, // offset=80
    pub mmu_map_global: Option<unsafe extern "C" fn(*mut kgsl_mmu, *mut kgsl_memdesc, u32)>, // offset=88
    pub mmu_send_tlb_hint: Option<unsafe extern "C" fn(*mut kgsl_mmu, bool)>, // offset=96
    pub mmu_sysfs_init: Option<unsafe extern "C" fn(*mut kgsl_mmu)>, // offset=104
}
unsafe impl Sync for kgsl_mmu_ops {}
const _: [(); 112] = [(); core::mem::size_of::<kgsl_mmu_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_mmu_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_close)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_start)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_ctx_terminated_on_fault)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_get_current_ttbr0)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_pagefault_resume)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_clear_fsr)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_enable_clk)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_disable_clk)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_set_pf_policy)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_init_pt)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_getpagetable)];
const _: [(); 88] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_map_global)];
const _: [(); 96] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_send_tlb_hint)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_mmu_ops, mmu_sysfs_init)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_mmu_pt_ops {
    pub mmu_map: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut kgsl_memdesc) -> i32>, // offset=0
    pub mmu_map_child: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut kgsl_memdesc, u64, *mut kgsl_memdesc, u64, u64) -> i32>, // offset=8
    pub mmu_map_zero_page_to_range: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut kgsl_memdesc, u64, u64) -> i32>, // offset=16
    pub mmu_unmap: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut kgsl_memdesc) -> i32>, // offset=24
    pub mmu_unmap_range: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut kgsl_memdesc, u64, u64) -> i32>, // offset=32
    pub mmu_destroy_pagetable: Option<unsafe extern "C" fn(*mut kgsl_pagetable)>, // offset=40
    pub get_ttbr0: Option<unsafe extern "C" fn(*mut kgsl_pagetable) -> u64>, // offset=48
    pub get_context_bank: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut kgsl_context) -> i32>, // offset=56
    pub get_asid: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut kgsl_context) -> i32>, // offset=64
    pub get_gpuaddr: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut kgsl_memdesc) -> i32>, // offset=72
    pub put_gpuaddr: Option<unsafe extern "C" fn(*mut kgsl_memdesc)>, // offset=80
    pub find_svm_region: Option<unsafe extern "C" fn(*mut kgsl_pagetable, u64, u64, u64, u64) -> u64>, // offset=88
    pub set_svm_region: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut kgsl_memdesc, u64, u64) -> i32>, // offset=96
    pub svm_range: Option<unsafe extern "C" fn(*mut kgsl_pagetable, *mut u64, *mut u64, u64) -> i32>, // offset=104
    pub addr_in_range: Option<unsafe extern "C" fn(*mut kgsl_pagetable, u64, u64) -> bool>, // offset=112
}
unsafe impl Sync for kgsl_mmu_pt_ops {}
const _: [(); 120] = [(); core::mem::size_of::<kgsl_mmu_pt_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_mmu_pt_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, mmu_map)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, mmu_map_child)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, mmu_map_zero_page_to_range)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, mmu_unmap)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, mmu_unmap_range)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, mmu_destroy_pagetable)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, get_ttbr0)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, get_context_bank)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, get_asid)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, get_gpuaddr)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, put_gpuaddr)];
const _: [(); 88] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, find_svm_region)];
const _: [(); 96] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, set_svm_region)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, svm_range)];
const _: [(); 112] = [(); core::mem::offset_of!(kgsl_mmu_pt_ops, addr_in_range)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_pagefault_report {
    pub fault_addr: u64, // offset=0
    pub reserved: [u64; 2], // offset=8
    pub fault_type: u32, // offset=24
    pub __pad: u32, // offset=28
}
unsafe impl Sync for kgsl_pagefault_report {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_pagefault_report>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_pagefault_report>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_pagefault_report, fault_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_pagefault_report, reserved)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_pagefault_report, fault_type)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_pagefault_report, __pad)];

// module-local | clang sizeof=192 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_pagetable {
    pub lock: spinlock, // offset=0
    pub refcount: kref, // offset=4
    pub list: list_head, // offset=8
    pub name: u32, // offset=24
    _pad_0: [u8; 4],
    pub kobj: *mut kobject, // offset=32
    pub destroy_ws: work_struct, // offset=40
    pub stats: __anon_rec_6d15d658d076, // offset=72
    pub pt_ops: *const kgsl_mmu_pt_ops, // offset=96
    pub fault_addr: u64, // offset=104
    pub mmu: *mut kgsl_mmu, // offset=112
    pub rbtree: rb_root, // offset=120
    pub va_start: u64, // offset=128
    pub va_end: u64, // offset=136
    pub svm_start: u64, // offset=144
    pub svm_end: u64, // offset=152
    pub compat_va_start: u64, // offset=160
    pub compat_va_end: u64, // offset=168
    pub va_hint: u64, // offset=176
    pub global_base: u64, // offset=184
}
unsafe impl Sync for kgsl_pagetable {}
const _: [(); 192] = [(); core::mem::size_of::<kgsl_pagetable>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_pagetable>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_pagetable, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_pagetable, refcount)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_pagetable, list)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_pagetable, name)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_pagetable, kobj)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_pagetable, destroy_ws)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_pagetable, stats)];
const _: [(); 96] = [(); core::mem::offset_of!(kgsl_pagetable, pt_ops)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_pagetable, fault_addr)];
const _: [(); 112] = [(); core::mem::offset_of!(kgsl_pagetable, mmu)];
const _: [(); 120] = [(); core::mem::offset_of!(kgsl_pagetable, rbtree)];
const _: [(); 128] = [(); core::mem::offset_of!(kgsl_pagetable, va_start)];
const _: [(); 136] = [(); core::mem::offset_of!(kgsl_pagetable, va_end)];
const _: [(); 144] = [(); core::mem::offset_of!(kgsl_pagetable, svm_start)];
const _: [(); 152] = [(); core::mem::offset_of!(kgsl_pagetable, svm_end)];
const _: [(); 160] = [(); core::mem::offset_of!(kgsl_pagetable, compat_va_start)];
const _: [(); 168] = [(); core::mem::offset_of!(kgsl_pagetable, compat_va_end)];
const _: [(); 176] = [(); core::mem::offset_of!(kgsl_pagetable, va_hint)];
const _: [(); 184] = [(); core::mem::offset_of!(kgsl_pagetable, global_base)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_perfcounter_get {
    pub groupid: u32, // offset=0
    pub countable: u32, // offset=4
    pub offset: u32, // offset=8
    pub offset_hi: u32, // offset=12
    pub __pad: u32, // offset=16
}
unsafe impl Sync for kgsl_perfcounter_get {}
const _: [(); 20] = [(); core::mem::size_of::<kgsl_perfcounter_get>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_perfcounter_get>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_perfcounter_get, groupid)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_perfcounter_get, countable)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_perfcounter_get, offset)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_perfcounter_get, offset_hi)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_perfcounter_get, __pad)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_perfcounter_put {
    pub groupid: u32, // offset=0
    pub countable: u32, // offset=4
    pub __pad: [u32; 2], // offset=8
}
unsafe impl Sync for kgsl_perfcounter_put {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_perfcounter_put>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_perfcounter_put>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_perfcounter_put, groupid)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_perfcounter_put, countable)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_perfcounter_put, __pad)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_perfcounter_query {
    pub groupid: u32, // offset=0
    _pad_0: [u8; 4],
    pub countables: *mut u32, // offset=8
    pub count: u32, // offset=16
    pub max_counters: u32, // offset=20
    pub __pad: [u32; 2], // offset=24
}
unsafe impl Sync for kgsl_perfcounter_query {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_perfcounter_query>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_perfcounter_query>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_perfcounter_query, groupid)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_perfcounter_query, countables)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_perfcounter_query, count)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_perfcounter_query, max_counters)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_perfcounter_query, __pad)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_perfcounter_read {
    pub reads: *mut kgsl_perfcounter_read_group, // offset=0
    pub count: u32, // offset=8
    pub __pad: [u32; 2], // offset=12
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_perfcounter_read {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_perfcounter_read>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_perfcounter_read>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_perfcounter_read, reads)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_perfcounter_read, count)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_perfcounter_read, __pad)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_perfcounter_read_group {
    pub groupid: u32, // offset=0
    pub countable: u32, // offset=4
    pub value: u64, // offset=8
}
unsafe impl Sync for kgsl_perfcounter_read_group {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_perfcounter_read_group>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_perfcounter_read_group>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_perfcounter_read_group, groupid)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_perfcounter_read_group, countable)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_perfcounter_read_group, value)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_power_stats {
    pub busy_time: u64, // offset=0
    pub ram_time: u64, // offset=8
    pub ram_wait: u64, // offset=16
}
unsafe impl Sync for kgsl_power_stats {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_power_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_power_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_power_stats, busy_time)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_power_stats, ram_time)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_power_stats, ram_wait)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_preemption_counters_query {
    pub counters: u64, // offset=0
    pub size_user: u32, // offset=8
    pub size_priority_level: u32, // offset=12
    pub max_priority_level: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_preemption_counters_query {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_preemption_counters_query>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_preemption_counters_query>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_preemption_counters_query, counters)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_preemption_counters_query, size_user)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_preemption_counters_query, size_priority_level)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_preemption_counters_query, max_priority_level)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_process_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *const u8, i64) -> i64>, // offset=24
}
unsafe impl Sync for kgsl_process_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_process_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_process_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_process_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_process_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_process_attribute, store)];

// module-local | clang sizeof=584 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_process_private {
    pub r#priv: u64, // offset=0
    pub pid: *mut pid, // offset=8
    pub comm: [u8; 16], // offset=16
    pub mm: *mut mm_struct, // offset=32
    pub mem_lock: spinlock, // offset=40
    pub refcount: kref, // offset=44
    pub mem_idr: idr, // offset=48
    pub pagetable: *mut kgsl_pagetable, // offset=72
    pub list: list_head, // offset=80
    pub reclaim_list: list_head, // offset=96
    pub kobj: kobject, // offset=112
    pub debug_root: *mut dentry, // offset=176
    pub stats: [__anon_rec_f0e69463cffa; 8], // offset=184
    pub gpumem_mapped: atomic64_t, // offset=312
    pub syncsource_idr: idr, // offset=320
    pub syncsource_lock: spinlock, // offset=344
    pub fd_count: i32, // offset=348
    pub ctxt_count: atomic_t, // offset=352
    pub ctxt_count_lock: spinlock, // offset=356
    pub frame_count: atomic64_t, // offset=360
    pub state: u64, // offset=368
    pub unpinned_page_count: atomic_t, // offset=376
    _pad_0: [u8; 4],
    pub fg_work: work_struct, // offset=384
    pub reclaim_lock: mutex, // offset=416
    pub period: *mut gpu_work_period, // offset=440
    pub cmd_count: atomic_t, // offset=448
    _pad_1: [u8; 4],
    pub kobj_memtype: kobject, // offset=456
    pub private_mutex: mutex, // offset=520
    pub cmdline: *mut u8, // offset=544
    pub fault_count: u32, // offset=552
    pub pf_count: u32, // offset=556
    pub pf_type_counts: [u32; 6], // offset=560
}
unsafe impl Sync for kgsl_process_private {}
const _: [(); 584] = [(); core::mem::size_of::<kgsl_process_private>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_process_private>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_process_private, r#priv)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_process_private, pid)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_process_private, comm)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_process_private, mm)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_process_private, mem_lock)];
const _: [(); 44] = [(); core::mem::offset_of!(kgsl_process_private, refcount)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_process_private, mem_idr)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_process_private, pagetable)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_process_private, list)];
const _: [(); 96] = [(); core::mem::offset_of!(kgsl_process_private, reclaim_list)];
const _: [(); 112] = [(); core::mem::offset_of!(kgsl_process_private, kobj)];
const _: [(); 176] = [(); core::mem::offset_of!(kgsl_process_private, debug_root)];
const _: [(); 184] = [(); core::mem::offset_of!(kgsl_process_private, stats)];
const _: [(); 312] = [(); core::mem::offset_of!(kgsl_process_private, gpumem_mapped)];
const _: [(); 320] = [(); core::mem::offset_of!(kgsl_process_private, syncsource_idr)];
const _: [(); 344] = [(); core::mem::offset_of!(kgsl_process_private, syncsource_lock)];
const _: [(); 348] = [(); core::mem::offset_of!(kgsl_process_private, fd_count)];
const _: [(); 352] = [(); core::mem::offset_of!(kgsl_process_private, ctxt_count)];
const _: [(); 356] = [(); core::mem::offset_of!(kgsl_process_private, ctxt_count_lock)];
const _: [(); 360] = [(); core::mem::offset_of!(kgsl_process_private, frame_count)];
const _: [(); 368] = [(); core::mem::offset_of!(kgsl_process_private, state)];
const _: [(); 376] = [(); core::mem::offset_of!(kgsl_process_private, unpinned_page_count)];
const _: [(); 384] = [(); core::mem::offset_of!(kgsl_process_private, fg_work)];
const _: [(); 416] = [(); core::mem::offset_of!(kgsl_process_private, reclaim_lock)];
const _: [(); 440] = [(); core::mem::offset_of!(kgsl_process_private, period)];
const _: [(); 448] = [(); core::mem::offset_of!(kgsl_process_private, cmd_count)];
const _: [(); 456] = [(); core::mem::offset_of!(kgsl_process_private, kobj_memtype)];
const _: [(); 520] = [(); core::mem::offset_of!(kgsl_process_private, private_mutex)];
const _: [(); 544] = [(); core::mem::offset_of!(kgsl_process_private, cmdline)];
const _: [(); 552] = [(); core::mem::offset_of!(kgsl_process_private, fault_count)];
const _: [(); 556] = [(); core::mem::offset_of!(kgsl_process_private, pf_count)];
const _: [(); 560] = [(); core::mem::offset_of!(kgsl_process_private, pf_type_counts)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_pwr_constraint {
    pub r#type: u32, // offset=0
    pub sub_type: u32, // offset=4
    pub expires: u64, // offset=8
    pub owner_id: u32, // offset=16
    pub owner_timestamp: u32, // offset=20
}
unsafe impl Sync for kgsl_pwr_constraint {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_pwr_constraint>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_pwr_constraint>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_pwr_constraint, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_pwr_constraint, sub_type)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_pwr_constraint, expires)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_pwr_constraint, owner_id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_pwr_constraint, owner_timestamp)];

// module-local | clang sizeof=2112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_pwrctrl {
    pub interrupt_num: i32, // offset=0
    _pad_0: [u8; 4],
    pub grp_clks: [*mut clk; 20], // offset=8
    pub gpu_bimc_int_clk: *mut clk, // offset=168
    pub cx_regulator: *mut regulator, // offset=176
    pub gx_regulator: *mut regulator, // offset=184
    pub cx_pd: *mut device, // offset=192
    pub gmu_cx_pd: *mut device, // offset=200
    pub gx_pd: *mut device, // offset=208
    pub gx_regulator_parent: *mut regulator, // offset=216
    pub gx_regulator_parent_min_corner: u32, // offset=224
    _pad_1: [u8; 4],
    pub cx_gdsc_nb: notifier_block, // offset=232
    pub cx_gdsc_gate: completion, // offset=256
    pub cx_gdsc_wait: bool, // offset=288
    _pad_2: [u8; 3],
    pub cx_cfg_gdsc_offset: u32, // offset=292
    pub isense_clk_indx: i32, // offset=296
    pub isense_clk_on_level: i32, // offset=300
    pub power_flags: u64, // offset=304
    pub ctrl_flags: u64, // offset=312
    pub pwrlevels: [kgsl_pwrlevel; 32], // offset=320
    pub active_pwrlevel: u32, // offset=1216
    pub previous_pwrlevel: u32, // offset=1220
    pub thermal_pwrlevel: u32, // offset=1224
    pub default_pwrlevel: u32, // offset=1228
    pub max_pwrlevel: u32, // offset=1232
    pub min_pwrlevel: u32, // offset=1236
    pub min_render_pwrlevel: u32, // offset=1240
    pub num_pwrlevels: u32, // offset=1244
    pub throttle_mask: u32, // offset=1248
    _pad_3: [u8; 4],
    pub interval_timeout: atomic64_t, // offset=1256
    pub clock_times: [u64; 32], // offset=1264
    pub thermal_time: u64, // offset=1520
    pub clk_stats: kgsl_clk_stats, // offset=1528
    pub bus_control: bool, // offset=1544
    _pad_4: [u8; 3],
    pub bus_mod: i32, // offset=1548
    pub bus_percent_ab: u32, // offset=1552
    pub bus_width: u32, // offset=1556
    pub bus_ab_mbytes: u64, // offset=1560
    pub ddr_table: *mut u32, // offset=1568
    pub ddr_table_count: i32, // offset=1576
    pub cur_buslevel: i32, // offset=1580
    pub bus_max: u64, // offset=1584
    pub constraint: kgsl_pwr_constraint, // offset=1592
    pub superfast: bool, // offset=1616
    _pad_5: [u8; 3],
    pub gpu_bimc_int_clk_freq: u32, // offset=1620
    pub gpu_bimc_interface_enabled: bool, // offset=1624
    _pad_6: [u8; 7],
    pub icc_path: *mut icc_path, // offset=1632
    pub cur_ab: u32, // offset=1640
    _pad_7: [u8; 4],
    pub sysfs_thermal_req: dev_pm_qos_request, // offset=1648
    pub pmqos_max_pwrlevel: u32, // offset=1720
    _pad_8: [u8; 4],
    pub cooling_dev: *mut thermal_cooling_device, // offset=1728
    pub pmqos_max_freq: dev_pm_qos_request, // offset=1736
    pub time_in_pwrlevel: [u64; 32], // offset=1808
    pub last_stat_updated: i64, // offset=2064
    pub nb_max: notifier_block, // offset=2072
    pub cur_dcvs_buslevel: u32, // offset=2096
    pub rt_bus_hint: u32, // offset=2100
    pub rt_bus_hint_active: bool, // offset=2104
    pub wake_on_touch: bool, // offset=2105
    _pad_9: [u8; 6],
}
unsafe impl Sync for kgsl_pwrctrl {}
const _: [(); 2112] = [(); core::mem::size_of::<kgsl_pwrctrl>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_pwrctrl>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_pwrctrl, interrupt_num)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_pwrctrl, grp_clks)];
const _: [(); 168] = [(); core::mem::offset_of!(kgsl_pwrctrl, gpu_bimc_int_clk)];
const _: [(); 176] = [(); core::mem::offset_of!(kgsl_pwrctrl, cx_regulator)];
const _: [(); 184] = [(); core::mem::offset_of!(kgsl_pwrctrl, gx_regulator)];
const _: [(); 192] = [(); core::mem::offset_of!(kgsl_pwrctrl, cx_pd)];
const _: [(); 200] = [(); core::mem::offset_of!(kgsl_pwrctrl, gmu_cx_pd)];
const _: [(); 208] = [(); core::mem::offset_of!(kgsl_pwrctrl, gx_pd)];
const _: [(); 216] = [(); core::mem::offset_of!(kgsl_pwrctrl, gx_regulator_parent)];
const _: [(); 224] = [(); core::mem::offset_of!(kgsl_pwrctrl, gx_regulator_parent_min_corner)];
const _: [(); 232] = [(); core::mem::offset_of!(kgsl_pwrctrl, cx_gdsc_nb)];
const _: [(); 256] = [(); core::mem::offset_of!(kgsl_pwrctrl, cx_gdsc_gate)];
const _: [(); 288] = [(); core::mem::offset_of!(kgsl_pwrctrl, cx_gdsc_wait)];
const _: [(); 292] = [(); core::mem::offset_of!(kgsl_pwrctrl, cx_cfg_gdsc_offset)];
const _: [(); 296] = [(); core::mem::offset_of!(kgsl_pwrctrl, isense_clk_indx)];
const _: [(); 300] = [(); core::mem::offset_of!(kgsl_pwrctrl, isense_clk_on_level)];
const _: [(); 304] = [(); core::mem::offset_of!(kgsl_pwrctrl, power_flags)];
const _: [(); 312] = [(); core::mem::offset_of!(kgsl_pwrctrl, ctrl_flags)];
const _: [(); 320] = [(); core::mem::offset_of!(kgsl_pwrctrl, pwrlevels)];
const _: [(); 1216] = [(); core::mem::offset_of!(kgsl_pwrctrl, active_pwrlevel)];
const _: [(); 1220] = [(); core::mem::offset_of!(kgsl_pwrctrl, previous_pwrlevel)];
const _: [(); 1224] = [(); core::mem::offset_of!(kgsl_pwrctrl, thermal_pwrlevel)];
const _: [(); 1228] = [(); core::mem::offset_of!(kgsl_pwrctrl, default_pwrlevel)];
const _: [(); 1232] = [(); core::mem::offset_of!(kgsl_pwrctrl, max_pwrlevel)];
const _: [(); 1236] = [(); core::mem::offset_of!(kgsl_pwrctrl, min_pwrlevel)];
const _: [(); 1240] = [(); core::mem::offset_of!(kgsl_pwrctrl, min_render_pwrlevel)];
const _: [(); 1244] = [(); core::mem::offset_of!(kgsl_pwrctrl, num_pwrlevels)];
const _: [(); 1248] = [(); core::mem::offset_of!(kgsl_pwrctrl, throttle_mask)];
const _: [(); 1256] = [(); core::mem::offset_of!(kgsl_pwrctrl, interval_timeout)];
const _: [(); 1264] = [(); core::mem::offset_of!(kgsl_pwrctrl, clock_times)];
const _: [(); 1520] = [(); core::mem::offset_of!(kgsl_pwrctrl, thermal_time)];
const _: [(); 1528] = [(); core::mem::offset_of!(kgsl_pwrctrl, clk_stats)];
const _: [(); 1544] = [(); core::mem::offset_of!(kgsl_pwrctrl, bus_control)];
const _: [(); 1548] = [(); core::mem::offset_of!(kgsl_pwrctrl, bus_mod)];
const _: [(); 1552] = [(); core::mem::offset_of!(kgsl_pwrctrl, bus_percent_ab)];
const _: [(); 1556] = [(); core::mem::offset_of!(kgsl_pwrctrl, bus_width)];
const _: [(); 1560] = [(); core::mem::offset_of!(kgsl_pwrctrl, bus_ab_mbytes)];
const _: [(); 1568] = [(); core::mem::offset_of!(kgsl_pwrctrl, ddr_table)];
const _: [(); 1576] = [(); core::mem::offset_of!(kgsl_pwrctrl, ddr_table_count)];
const _: [(); 1580] = [(); core::mem::offset_of!(kgsl_pwrctrl, cur_buslevel)];
const _: [(); 1584] = [(); core::mem::offset_of!(kgsl_pwrctrl, bus_max)];
const _: [(); 1592] = [(); core::mem::offset_of!(kgsl_pwrctrl, constraint)];
const _: [(); 1616] = [(); core::mem::offset_of!(kgsl_pwrctrl, superfast)];
const _: [(); 1620] = [(); core::mem::offset_of!(kgsl_pwrctrl, gpu_bimc_int_clk_freq)];
const _: [(); 1624] = [(); core::mem::offset_of!(kgsl_pwrctrl, gpu_bimc_interface_enabled)];
const _: [(); 1632] = [(); core::mem::offset_of!(kgsl_pwrctrl, icc_path)];
const _: [(); 1640] = [(); core::mem::offset_of!(kgsl_pwrctrl, cur_ab)];
const _: [(); 1648] = [(); core::mem::offset_of!(kgsl_pwrctrl, sysfs_thermal_req)];
const _: [(); 1720] = [(); core::mem::offset_of!(kgsl_pwrctrl, pmqos_max_pwrlevel)];
const _: [(); 1728] = [(); core::mem::offset_of!(kgsl_pwrctrl, cooling_dev)];
const _: [(); 1736] = [(); core::mem::offset_of!(kgsl_pwrctrl, pmqos_max_freq)];
const _: [(); 1808] = [(); core::mem::offset_of!(kgsl_pwrctrl, time_in_pwrlevel)];
const _: [(); 2064] = [(); core::mem::offset_of!(kgsl_pwrctrl, last_stat_updated)];
const _: [(); 2072] = [(); core::mem::offset_of!(kgsl_pwrctrl, nb_max)];
const _: [(); 2096] = [(); core::mem::offset_of!(kgsl_pwrctrl, cur_dcvs_buslevel)];
const _: [(); 2100] = [(); core::mem::offset_of!(kgsl_pwrctrl, rt_bus_hint)];
const _: [(); 2104] = [(); core::mem::offset_of!(kgsl_pwrctrl, rt_bus_hint_active)];
const _: [(); 2105] = [(); core::mem::offset_of!(kgsl_pwrctrl, wake_on_touch)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_pwrlevel {
    pub gpu_freq: u32, // offset=0
    pub bus_freq: u32, // offset=4
    pub bus_min: u32, // offset=8
    pub bus_max: u32, // offset=12
    pub acd_level: u32, // offset=16
    pub cx_level: u32, // offset=20
    pub voltage_level: u32, // offset=24
}
unsafe impl Sync for kgsl_pwrlevel {}
const _: [(); 28] = [(); core::mem::size_of::<kgsl_pwrlevel>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_pwrlevel>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_pwrlevel, gpu_freq)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_pwrlevel, bus_freq)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_pwrlevel, bus_min)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_pwrlevel, bus_max)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_pwrlevel, acd_level)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_pwrlevel, cx_level)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_pwrlevel, voltage_level)];

// module-local | clang sizeof=1472 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_pwrscale {
    pub devfreqptr: *mut devfreq, // offset=0
    pub gpu_profile: msm_adreno_extended_profile, // offset=8
    pub bus_profile: msm_busmon_extended_profile, // offset=88
    pub freq_table: [u64; 32], // offset=192
    pub accum_stats: kgsl_power_stats, // offset=448
    pub enabled: bool, // offset=472
    _pad_0: [u8; 7],
    pub time: i64, // offset=480
    pub devfreq_wq: *mut workqueue_struct, // offset=488
    pub devfreq_suspend_ws: work_struct, // offset=496
    pub devfreq_resume_ws: work_struct, // offset=528
    pub devfreq_notify_worker: *mut kthread_worker, // offset=560
    pub devfreq_notify_work: kthread_work, // offset=568
    pub next_governor_call: i64, // offset=608
    pub ctxt_aware_enable: bool, // offset=616
    _pad_1: [u8; 3],
    pub ctxt_aware_target_pwrlevel: u32, // offset=620
    pub ctxt_aware_busy_penalty: u32, // offset=624
    _pad_2: [u8; 4],
    pub busmondev: device, // offset=632
    pub bus_devfreq: *mut devfreq, // offset=1456
    pub devfreq_enabled: bool, // offset=1464
    _pad_3: [u8; 7],
}
unsafe impl Sync for kgsl_pwrscale {}
const _: [(); 1472] = [(); core::mem::size_of::<kgsl_pwrscale>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_pwrscale>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_pwrscale, devfreqptr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_pwrscale, gpu_profile)];
const _: [(); 88] = [(); core::mem::offset_of!(kgsl_pwrscale, bus_profile)];
const _: [(); 192] = [(); core::mem::offset_of!(kgsl_pwrscale, freq_table)];
const _: [(); 448] = [(); core::mem::offset_of!(kgsl_pwrscale, accum_stats)];
const _: [(); 472] = [(); core::mem::offset_of!(kgsl_pwrscale, enabled)];
const _: [(); 480] = [(); core::mem::offset_of!(kgsl_pwrscale, time)];
const _: [(); 488] = [(); core::mem::offset_of!(kgsl_pwrscale, devfreq_wq)];
const _: [(); 496] = [(); core::mem::offset_of!(kgsl_pwrscale, devfreq_suspend_ws)];
const _: [(); 528] = [(); core::mem::offset_of!(kgsl_pwrscale, devfreq_resume_ws)];
const _: [(); 560] = [(); core::mem::offset_of!(kgsl_pwrscale, devfreq_notify_worker)];
const _: [(); 568] = [(); core::mem::offset_of!(kgsl_pwrscale, devfreq_notify_work)];
const _: [(); 608] = [(); core::mem::offset_of!(kgsl_pwrscale, next_governor_call)];
const _: [(); 616] = [(); core::mem::offset_of!(kgsl_pwrscale, ctxt_aware_enable)];
const _: [(); 620] = [(); core::mem::offset_of!(kgsl_pwrscale, ctxt_aware_target_pwrlevel)];
const _: [(); 624] = [(); core::mem::offset_of!(kgsl_pwrscale, ctxt_aware_busy_penalty)];
const _: [(); 632] = [(); core::mem::offset_of!(kgsl_pwrscale, busmondev)];
const _: [(); 1456] = [(); core::mem::offset_of!(kgsl_pwrscale, bus_devfreq)];
const _: [(); 1464] = [(); core::mem::offset_of!(kgsl_pwrscale, devfreq_enabled)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_qdss_stm_prop {
    pub gpuaddr: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for kgsl_qdss_stm_prop {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_qdss_stm_prop>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_qdss_stm_prop>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_qdss_stm_prop, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_qdss_stm_prop, size)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_qtimer_prop {
    pub gpuaddr: u64, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for kgsl_qtimer_prop {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_qtimer_prop>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_qtimer_prop>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_qtimer_prop, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_qtimer_prop, size)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_read_calibrated_timestamps {
    pub sources: u64, // offset=0
    pub ts: u64, // offset=8
    pub deviation: u64, // offset=16
    pub count: u32, // offset=24
    pub padding: u32, // offset=28
}
unsafe impl Sync for kgsl_read_calibrated_timestamps {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_read_calibrated_timestamps>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_read_calibrated_timestamps>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_read_calibrated_timestamps, sources)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_read_calibrated_timestamps, ts)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_read_calibrated_timestamps, deviation)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_read_calibrated_timestamps, count)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_read_calibrated_timestamps, padding)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_recurring_command {
    pub flags: u64, // offset=0
    pub cmdlist: u64, // offset=8
    pub cmdsize: u32, // offset=16
    pub numcmds: u32, // offset=20
    pub objlist: u64, // offset=24
    pub objsize: u32, // offset=32
    pub numobjs: u32, // offset=36
    pub context_id: u32, // offset=40
    pub padding: u32, // offset=44
}
unsafe impl Sync for kgsl_recurring_command {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_recurring_command>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_recurring_command>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_recurring_command, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_recurring_command, cmdlist)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_recurring_command, cmdsize)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_recurring_command, numcmds)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_recurring_command, objlist)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_recurring_command, objsize)];
const _: [(); 36] = [(); core::mem::offset_of!(kgsl_recurring_command, numobjs)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_recurring_command, context_id)];
const _: [(); 44] = [(); core::mem::offset_of!(kgsl_recurring_command, padding)];

// module-local | clang sizeof=176 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_regmap {
    pub base: *mut resource, // offset=0
    pub region: [kgsl_regmap_region; 5], // offset=8
    pub count: i32, // offset=168
    pub use_relaxed: bool, // offset=172
    _pad_0: [u8; 3],
}
unsafe impl Sync for kgsl_regmap {}
const _: [(); 176] = [(); core::mem::size_of::<kgsl_regmap>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_regmap>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_regmap, base)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_regmap, region)];
const _: [(); 168] = [(); core::mem::offset_of!(kgsl_regmap, count)];
const _: [(); 172] = [(); core::mem::offset_of!(kgsl_regmap, use_relaxed)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_regmap_list {
    pub offset: u32, // offset=0
    pub val: u32, // offset=4
}
unsafe impl Sync for kgsl_regmap_list {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_regmap_list>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_regmap_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_regmap_list, offset)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_regmap_list, val)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_regmap_ops {
    pub preaccess: Option<unsafe extern "C" fn(*mut kgsl_regmap_region)>, // offset=0
}
unsafe impl Sync for kgsl_regmap_ops {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_regmap_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_regmap_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_regmap_ops, preaccess)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_regmap_region {
    pub virt: *mut core::ffi::c_void, // offset=0
    pub offset: u32, // offset=8
    pub size: u32, // offset=12
    pub ops: *const kgsl_regmap_ops, // offset=16
    pub r#priv: *mut core::ffi::c_void, // offset=24
}
unsafe impl Sync for kgsl_regmap_region {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_regmap_region>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_regmap_region>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_regmap_region, virt)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_regmap_region, offset)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_regmap_region, size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_regmap_region, ops)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_regmap_region, r#priv)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_ringbuffer_issueibcmds {
    pub drawctxt_id: u32, // offset=0
    _pad_0: [u8; 4],
    pub ibdesc_addr: u64, // offset=8
    pub numibs: u32, // offset=16
    pub timestamp: u32, // offset=20
    pub flags: u32, // offset=24
    _pad_1: [u8; 4],
}
unsafe impl Sync for kgsl_ringbuffer_issueibcmds {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_ringbuffer_issueibcmds>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_ringbuffer_issueibcmds>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_ringbuffer_issueibcmds, drawctxt_id)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_ringbuffer_issueibcmds, ibdesc_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_ringbuffer_issueibcmds, numibs)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_ringbuffer_issueibcmds, timestamp)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_ringbuffer_issueibcmds, flags)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_shadowprop {
    pub gpuaddr: u64, // offset=0
    pub size: u64, // offset=8
    pub flags: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_shadowprop {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_shadowprop>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_shadowprop>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_shadowprop, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_shadowprop, size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_shadowprop, flags)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_sharedmem_bind_fence {
    pub base: dma_fence, // offset=0
    pub lock: spinlock, // offset=64
    pub fd: i32, // offset=68
    pub op: *mut kgsl_sharedmem_bind_op, // offset=72
}
unsafe impl Sync for kgsl_sharedmem_bind_fence {}
const _: [(); 80] = [(); core::mem::size_of::<kgsl_sharedmem_bind_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_sharedmem_bind_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_fence, base)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_fence, lock)];
const _: [(); 68] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_fence, fd)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_fence, op)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_sharedmem_bind_op {
    pub target: *mut kgsl_mem_entry, // offset=0
    pub ops: *mut kgsl_sharedmem_bind_op_range, // offset=8
    pub nr_ops: i32, // offset=16
    _pad_0: [u8; 4],
    pub callback: Option<unsafe extern "C" fn(*mut kgsl_sharedmem_bind_op)>, // offset=24
    pub data: *mut core::ffi::c_void, // offset=32
    pub work: work_struct, // offset=40
    pub comp: completion, // offset=72
    pub r#ref: kref, // offset=104
    _pad_1: [u8; 4],
}
unsafe impl Sync for kgsl_sharedmem_bind_op {}
const _: [(); 112] = [(); core::mem::size_of::<kgsl_sharedmem_bind_op>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_sharedmem_bind_op>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op, target)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op, ops)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op, nr_ops)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op, callback)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op, data)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op, work)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op, comp)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op, r#ref)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_sharedmem_bind_op_range {
    pub start: u64, // offset=0
    pub last: u64, // offset=8
    pub child_offset: u32, // offset=16
    pub op: u32, // offset=20
    pub entry: *mut kgsl_mem_entry, // offset=24
}
unsafe impl Sync for kgsl_sharedmem_bind_op_range {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_sharedmem_bind_op_range>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_sharedmem_bind_op_range>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op_range, start)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op_range, last)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op_range, child_offset)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op_range, op)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_sharedmem_bind_op_range, entry)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_sharedmem_free {
    pub gpuaddr: u64, // offset=0
}
unsafe impl Sync for kgsl_sharedmem_free {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_sharedmem_free>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_sharedmem_free>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_sharedmem_free, gpuaddr)];

// module-local | clang sizeof=256 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot {
    pub ib1base: u64, // offset=0
    pub ib2base: u64, // offset=8
    pub ib3base: u64, // offset=16
    pub ib1size: u32, // offset=24
    pub ib2size: u32, // offset=28
    pub ib3size: u32, // offset=32
    pub ib1dumped: bool, // offset=36
    pub ib2dumped: bool, // offset=37
    _pad_0: [u8; 2],
    pub ib1base_lpac: u64, // offset=40
    pub ib2base_lpac: u64, // offset=48
    pub ib1size_lpac: u32, // offset=56
    pub ib2size_lpac: u32, // offset=60
    pub ib1dumped_lpac: bool, // offset=64
    pub ib2dumped_lpac: bool, // offset=65
    _pad_1: [u8; 6],
    pub start: *mut u8, // offset=72
    pub size: u64, // offset=80
    pub ptr: *mut u8, // offset=88
    pub remain: u64, // offset=96
    pub timestamp: u64, // offset=104
    pub mempool: *mut u8, // offset=112
    pub mempool_size: u64, // offset=120
    pub obj_list: list_head, // offset=128
    pub cp_list: list_head, // offset=144
    pub work: work_struct, // offset=160
    pub dump_gate: completion, // offset=192
    pub process: *mut kgsl_process_private, // offset=224
    pub process_lpac: *mut kgsl_process_private, // offset=232
    pub sysfs_read: u32, // offset=240
    pub first_read: bool, // offset=244
    pub recovered: bool, // offset=245
    _pad_2: [u8; 2],
    pub device: *mut kgsl_device, // offset=248
}
unsafe impl Sync for kgsl_snapshot {}
const _: [(); 256] = [(); core::mem::size_of::<kgsl_snapshot>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_snapshot>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot, ib1base)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot, ib2base)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot, ib3base)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_snapshot, ib1size)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_snapshot, ib2size)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_snapshot, ib3size)];
const _: [(); 36] = [(); core::mem::offset_of!(kgsl_snapshot, ib1dumped)];
const _: [(); 37] = [(); core::mem::offset_of!(kgsl_snapshot, ib2dumped)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_snapshot, ib1base_lpac)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_snapshot, ib2base_lpac)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_snapshot, ib1size_lpac)];
const _: [(); 60] = [(); core::mem::offset_of!(kgsl_snapshot, ib2size_lpac)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_snapshot, ib1dumped_lpac)];
const _: [(); 65] = [(); core::mem::offset_of!(kgsl_snapshot, ib2dumped_lpac)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_snapshot, start)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_snapshot, size)];
const _: [(); 88] = [(); core::mem::offset_of!(kgsl_snapshot, ptr)];
const _: [(); 96] = [(); core::mem::offset_of!(kgsl_snapshot, remain)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_snapshot, timestamp)];
const _: [(); 112] = [(); core::mem::offset_of!(kgsl_snapshot, mempool)];
const _: [(); 120] = [(); core::mem::offset_of!(kgsl_snapshot, mempool_size)];
const _: [(); 128] = [(); core::mem::offset_of!(kgsl_snapshot, obj_list)];
const _: [(); 144] = [(); core::mem::offset_of!(kgsl_snapshot, cp_list)];
const _: [(); 160] = [(); core::mem::offset_of!(kgsl_snapshot, work)];
const _: [(); 192] = [(); core::mem::offset_of!(kgsl_snapshot, dump_gate)];
const _: [(); 224] = [(); core::mem::offset_of!(kgsl_snapshot, process)];
const _: [(); 232] = [(); core::mem::offset_of!(kgsl_snapshot, process_lpac)];
const _: [(); 240] = [(); core::mem::offset_of!(kgsl_snapshot, sysfs_read)];
const _: [(); 244] = [(); core::mem::offset_of!(kgsl_snapshot, first_read)];
const _: [(); 245] = [(); core::mem::offset_of!(kgsl_snapshot, recovered)];
const _: [(); 248] = [(); core::mem::offset_of!(kgsl_snapshot, device)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kgsl_device, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kgsl_device, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for kgsl_snapshot_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_snapshot_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_snapshot_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_snapshot_attribute, store)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_cp_obj {
    pub ib_obj_list: *mut adreno_ib_object_list, // offset=0
    pub node: list_head, // offset=8
}
unsafe impl Sync for kgsl_snapshot_cp_obj {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_snapshot_cp_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_snapshot_cp_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_cp_obj, ib_obj_list)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_cp_obj, node)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_debug {
    pub r#type: i32, // offset=0
    pub size: i32, // offset=4
}
unsafe impl Sync for kgsl_snapshot_debug {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_snapshot_debug>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_debug>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_debug, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_debug, size)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_debugbus {
    pub id: i32, // offset=0
    pub count: i32, // offset=4
}
unsafe impl Sync for kgsl_snapshot_debugbus {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_snapshot_debugbus>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_debugbus>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_debugbus, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_debugbus, count)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_eventlog {
    pub r#type: u16, // offset=0
    pub version: u16, // offset=2
    pub size: u32, // offset=4
}
unsafe impl Sync for kgsl_snapshot_eventlog {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_snapshot_eventlog>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_eventlog>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_eventlog, r#type)];
const _: [(); 2] = [(); core::mem::offset_of!(kgsl_snapshot_eventlog, version)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_eventlog, size)];

// module-local | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_gmu_mem {
    pub r#type: i32, // offset=0
    pub hostaddr: u64, // offset=4
    pub gmuaddr: u64, // offset=12
    pub gpuaddr: u64, // offset=20
}
unsafe impl Sync for kgsl_snapshot_gmu_mem {}
const _: [(); 28] = [(); core::mem::size_of::<kgsl_snapshot_gmu_mem>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_gmu_mem>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_gmu_mem, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_gmu_mem, hostaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_gmu_mem, gmuaddr)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_snapshot_gmu_mem, gpuaddr)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_gmu_version {
    pub r#type: u32, // offset=0
    pub value: u32, // offset=4
}
unsafe impl Sync for kgsl_snapshot_gmu_version {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_snapshot_gmu_version>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_gmu_version>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_gmu_version, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_gmu_version, value)];

// module-local | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_gpu_object_v2 {
    pub r#type: i32, // offset=0
    pub gpuaddr: u64, // offset=4
    pub ptbase: u64, // offset=12
    pub size: u64, // offset=20
}
unsafe impl Sync for kgsl_snapshot_gpu_object_v2 {}
const _: [(); 28] = [(); core::mem::size_of::<kgsl_snapshot_gpu_object_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_gpu_object_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_gpu_object_v2, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_gpu_object_v2, gpuaddr)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_gpu_object_v2, ptbase)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_snapshot_gpu_object_v2, size)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_header {
    pub magic: u32, // offset=0
    pub gpuid: u32, // offset=4
    pub chipid: u32, // offset=8
}
unsafe impl Sync for kgsl_snapshot_header {}
const _: [(); 12] = [(); core::mem::size_of::<kgsl_snapshot_header>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_header, magic)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_header, gpuid)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_header, chipid)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_ib_v2 {
    pub gpuaddr: u64, // offset=0
    pub ptbase: u64, // offset=8
    pub size: u64, // offset=16
}
unsafe impl Sync for kgsl_snapshot_ib_v2 {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_snapshot_ib_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_ib_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_ib_v2, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_ib_v2, ptbase)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_ib_v2, size)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_indexed_registers {
    pub index: u32, // offset=0
    pub data: u32, // offset=4
    pub start: u32, // offset=8
    pub count: u32, // offset=12
}
unsafe impl Sync for kgsl_snapshot_indexed_registers {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_snapshot_indexed_registers>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_snapshot_indexed_registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers, index)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers, data)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers, start)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers, count)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_indexed_registers_v2 {
    pub index: u32, // offset=0
    pub data: u32, // offset=4
    pub start: u32, // offset=8
    pub count: u32, // offset=12
    pub pipe_id: u32, // offset=16
    pub slice_id: u32, // offset=20
}
unsafe impl Sync for kgsl_snapshot_indexed_registers_v2 {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_snapshot_indexed_registers_v2>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_snapshot_indexed_registers_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers_v2, index)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers_v2, data)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers_v2, start)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers_v2, count)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers_v2, pipe_id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_registers_v2, slice_id)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_indexed_regs {
    pub index_reg: u32, // offset=0
    pub data_reg: u32, // offset=4
    pub start: i32, // offset=8
    pub count: i32, // offset=12
}
unsafe impl Sync for kgsl_snapshot_indexed_regs {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_snapshot_indexed_regs>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_indexed_regs>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs, index_reg)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs, data_reg)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs, start)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs, count)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_indexed_regs_v2 {
    pub index_reg: u32, // offset=0
    pub data_reg: u32, // offset=4
    pub start: u32, // offset=8
    pub count: u32, // offset=12
    pub pipe_id: u32, // offset=16
    pub slice_id: u32, // offset=20
}
unsafe impl Sync for kgsl_snapshot_indexed_regs_v2 {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_snapshot_indexed_regs_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_indexed_regs_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs_v2, index_reg)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs_v2, data_reg)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs_v2, start)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs_v2, count)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs_v2, pipe_id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_snapshot_indexed_regs_v2, slice_id)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_linux_context_v2 {
    pub id: u32, // offset=0
    pub timestamp_queued: u32, // offset=4
    pub timestamp_consumed: u32, // offset=8
    pub timestamp_retired: u32, // offset=12
}
unsafe impl Sync for kgsl_snapshot_linux_context_v2 {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_snapshot_linux_context_v2>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_snapshot_linux_context_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_linux_context_v2, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_linux_context_v2, timestamp_queued)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_linux_context_v2, timestamp_consumed)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_linux_context_v2, timestamp_retired)];

// module-local | clang sizeof=160 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_linux_v4 {
    pub osid: i32, // offset=0
    pub seconds: u32, // offset=4
    pub power_flags: u32, // offset=8
    pub power_level: u32, // offset=12
    pub power_interval_timeout: u32, // offset=16
    pub grpclk: u32, // offset=20
    pub busclk: u32, // offset=24
    pub ptbase: u64, // offset=28
    pub ptbase_lpac: u64, // offset=36
    pub pid: u32, // offset=44
    pub pid_lpac: u32, // offset=48
    pub current_context: u32, // offset=52
    pub current_context_lpac: u32, // offset=56
    pub ctxtcount: u32, // offset=60
    pub release: [u8; 32], // offset=64
    pub version: [u8; 32], // offset=96
    pub comm: [u8; 16], // offset=128
    pub comm_lpac: [u8; 16], // offset=144
}
unsafe impl Sync for kgsl_snapshot_linux_v4 {}
const _: [(); 160] = [(); core::mem::size_of::<kgsl_snapshot_linux_v4>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_linux_v4>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, osid)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, seconds)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, power_flags)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, power_level)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, power_interval_timeout)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, grpclk)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, busclk)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, ptbase)];
const _: [(); 36] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, ptbase_lpac)];
const _: [(); 44] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, pid)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, pid_lpac)];
const _: [(); 52] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, current_context)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, current_context_lpac)];
const _: [(); 60] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, ctxtcount)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, release)];
const _: [(); 96] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, version)];
const _: [(); 128] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, comm)];
const _: [(); 144] = [(); core::mem::offset_of!(kgsl_snapshot_linux_v4, comm_lpac)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_mem_list_v2 {
    pub num_entries: i32, // offset=0
    pub ptbase: u64, // offset=4
}
unsafe impl Sync for kgsl_snapshot_mem_list_v2 {}
const _: [(); 12] = [(); core::mem::size_of::<kgsl_snapshot_mem_list_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_mem_list_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_mem_list_v2, num_entries)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_mem_list_v2, ptbase)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_mvc_regs {
    pub ctxt_id: i32, // offset=0
    pub cluster_id: i32, // offset=4
}
unsafe impl Sync for kgsl_snapshot_mvc_regs {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_snapshot_mvc_regs>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_mvc_regs>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs, ctxt_id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs, cluster_id)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_mvc_regs_v2 {
    pub ctxt_id: i32, // offset=0
    pub cluster_id: i32, // offset=4
    pub pipe_id: i32, // offset=8
    pub location_id: i32, // offset=12
}
unsafe impl Sync for kgsl_snapshot_mvc_regs_v2 {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_snapshot_mvc_regs_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_mvc_regs_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v2, ctxt_id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v2, cluster_id)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v2, pipe_id)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v2, location_id)];

// module-local | clang sizeof=28 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_mvc_regs_v3 {
    pub ctxt_id: u32, // offset=0
    pub cluster_id: u32, // offset=4
    pub pipe_id: u32, // offset=8
    pub location_id: u32, // offset=12
    pub slice_id: u32, // offset=16
    pub sp_id: u32, // offset=20
    pub usptp_id: u32, // offset=24
}
unsafe impl Sync for kgsl_snapshot_mvc_regs_v3 {}
const _: [(); 28] = [(); core::mem::size_of::<kgsl_snapshot_mvc_regs_v3>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_mvc_regs_v3>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v3, ctxt_id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v3, cluster_id)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v3, pipe_id)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v3, location_id)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v3, slice_id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v3, sp_id)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_snapshot_mvc_regs_v3, usptp_id)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_object {
    pub gpuaddr: u64, // offset=0
    pub size: u64, // offset=8
    pub offset: u64, // offset=16
    pub r#type: i32, // offset=24
    _pad_0: [u8; 4],
    pub entry: *mut kgsl_mem_entry, // offset=32
    pub node: list_head, // offset=40
}
unsafe impl Sync for kgsl_snapshot_object {}
const _: [(); 56] = [(); core::mem::size_of::<kgsl_snapshot_object>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_snapshot_object>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_object, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_object, size)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_object, offset)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_snapshot_object, r#type)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_snapshot_object, entry)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_snapshot_object, node)];

// module-local | clang sizeof=44 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_rb_v2 {
    pub start: i32, // offset=0
    pub end: i32, // offset=4
    pub rbsize: i32, // offset=8
    pub wptr: i32, // offset=12
    pub rptr: i32, // offset=16
    pub count: i32, // offset=20
    pub timestamp_queued: u32, // offset=24
    pub timestamp_retired: u32, // offset=28
    pub gpuaddr: u64, // offset=32
    pub id: u32, // offset=40
}
unsafe impl Sync for kgsl_snapshot_rb_v2 {}
const _: [(); 44] = [(); core::mem::size_of::<kgsl_snapshot_rb_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_rb_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, start)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, end)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, rbsize)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, wptr)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, rptr)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, count)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, timestamp_queued)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, timestamp_retired)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, gpuaddr)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_snapshot_rb_v2, id)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_registers {
    pub regs: *const u32, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_snapshot_registers {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_snapshot_registers>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_snapshot_registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_registers, regs)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_registers, count)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_regs {
    pub count: u32, // offset=0
}
unsafe impl Sync for kgsl_snapshot_regs {}
const _: [(); 4] = [(); core::mem::size_of::<kgsl_snapshot_regs>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_regs>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_regs, count)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_section_header {
    pub magic: u16, // offset=0
    pub id: u16, // offset=2
    pub size: u32, // offset=4
}
unsafe impl Sync for kgsl_snapshot_section_header {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_snapshot_section_header>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_section_header>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_section_header, magic)];
const _: [(); 2] = [(); core::mem::offset_of!(kgsl_snapshot_section_header, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_section_header, size)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_shader {
    pub r#type: i32, // offset=0
    pub index: i32, // offset=4
    pub size: i32, // offset=8
}
unsafe impl Sync for kgsl_snapshot_shader {}
const _: [(); 12] = [(); core::mem::size_of::<kgsl_snapshot_shader>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_shader>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_shader, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_shader, index)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_shader, size)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_shader_v2 {
    pub r#type: i32, // offset=0
    pub index: i32, // offset=4
    pub usptp: i32, // offset=8
    pub pipe_id: i32, // offset=12
    pub location: i32, // offset=16
    pub size: u32, // offset=20
}
unsafe impl Sync for kgsl_snapshot_shader_v2 {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_snapshot_shader_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_shader_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v2, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v2, index)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v2, usptp)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v2, pipe_id)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v2, location)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v2, size)];

// module-local | clang sizeof=32 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_shader_v3 {
    pub r#type: u32, // offset=0
    pub slice_id: u32, // offset=4
    pub sp_index: u32, // offset=8
    pub usptp: u32, // offset=12
    pub pipe_id: u32, // offset=16
    pub location: u32, // offset=20
    pub ctxt_id: u32, // offset=24
    pub size: u32, // offset=28
}
unsafe impl Sync for kgsl_snapshot_shader_v3 {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_snapshot_shader_v3>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_shader_v3>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v3, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v3, slice_id)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v3, sp_index)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v3, usptp)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v3, pipe_id)];
const _: [(); 20] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v3, location)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v3, ctxt_id)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_snapshot_shader_v3, size)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_side_debugbus {
    pub id: i32, // offset=0
    pub size: i32, // offset=4
    pub valid_data: i32, // offset=8
}
unsafe impl Sync for kgsl_snapshot_side_debugbus {}
const _: [(); 12] = [(); core::mem::size_of::<kgsl_snapshot_side_debugbus>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_side_debugbus>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_side_debugbus, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_side_debugbus, size)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_snapshot_side_debugbus, valid_data)];

// module-local | clang sizeof=26 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct kgsl_snapshot_trace_buffer {
    pub dbgc_ctrl: u16, // offset=0
    pub segment: u16, // offset=2
    pub granularity: u16, // offset=4
    pub ping_blk: [u16; 4], // offset=6
    pub ping_idx: [u16; 4], // offset=14
    pub size: u32, // offset=22
}
unsafe impl Sync for kgsl_snapshot_trace_buffer {}
const _: [(); 26] = [(); core::mem::size_of::<kgsl_snapshot_trace_buffer>()];
const _: [(); 1] = [(); core::mem::align_of::<kgsl_snapshot_trace_buffer>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_snapshot_trace_buffer, dbgc_ctrl)];
const _: [(); 2] = [(); core::mem::offset_of!(kgsl_snapshot_trace_buffer, segment)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_snapshot_trace_buffer, granularity)];
const _: [(); 6] = [(); core::mem::offset_of!(kgsl_snapshot_trace_buffer, ping_blk)];
const _: [(); 14] = [(); core::mem::offset_of!(kgsl_snapshot_trace_buffer, ping_idx)];
const _: [(); 22] = [(); core::mem::offset_of!(kgsl_snapshot_trace_buffer, size)];

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_submit_commands {
    pub context_id: u32, // offset=0
    pub flags: u32, // offset=4
    pub cmdlist: *mut kgsl_ibdesc, // offset=8
    pub numcmds: u32, // offset=16
    _pad_0: [u8; 4],
    pub synclist: *mut kgsl_cmd_syncpoint, // offset=24
    pub numsyncs: u32, // offset=32
    pub timestamp: u32, // offset=36
    pub __pad: [u32; 4], // offset=40
}
unsafe impl Sync for kgsl_submit_commands {}
const _: [(); 56] = [(); core::mem::size_of::<kgsl_submit_commands>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_submit_commands>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_submit_commands, context_id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_submit_commands, flags)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_submit_commands, cmdlist)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_submit_commands, numcmds)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_submit_commands, synclist)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_submit_commands, numsyncs)];
const _: [(); 36] = [(); core::mem::offset_of!(kgsl_submit_commands, timestamp)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_submit_commands, __pad)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_sync_fence {
    pub fence: dma_fence, // offset=0
    pub sync_file: *mut sync_file, // offset=64
    pub parent: *mut kgsl_sync_timeline, // offset=72
    pub child_list: list_head, // offset=80
    pub context_id: u32, // offset=96
    pub timestamp: u32, // offset=100
    pub hw_fence_index: u64, // offset=104
}
unsafe impl Sync for kgsl_sync_fence {}
const _: [(); 112] = [(); core::mem::size_of::<kgsl_sync_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_sync_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_sync_fence, fence)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_sync_fence, sync_file)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_sync_fence, parent)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_sync_fence, child_list)];
const _: [(); 96] = [(); core::mem::offset_of!(kgsl_sync_fence, context_id)];
const _: [(); 100] = [(); core::mem::offset_of!(kgsl_sync_fence, timestamp)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_sync_fence, hw_fence_index)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_sync_fence_cb {
    pub fence_cb: dma_fence_cb, // offset=0
    pub fence: *mut dma_fence, // offset=24
    pub r#priv: *mut core::ffi::c_void, // offset=32
    pub func: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> bool>, // offset=40
}
unsafe impl Sync for kgsl_sync_fence_cb {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_sync_fence_cb>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_sync_fence_cb>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_sync_fence_cb, fence_cb)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_sync_fence_cb, fence)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_sync_fence_cb, r#priv)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_sync_fence_cb, func)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_sync_fence_event_priv {
    pub context: *mut kgsl_context, // offset=0
    pub timestamp: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_sync_fence_event_priv {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_sync_fence_event_priv>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_sync_fence_event_priv>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_sync_fence_event_priv, context)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_sync_fence_event_priv, timestamp)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_sync_timeline {
    pub kref: kref, // offset=0
    pub name: [u8; 32], // offset=4
    _pad_0: [u8; 4],
    pub fence_context: u64, // offset=40
    pub child_list_head: list_head, // offset=48
    pub lock: spinlock, // offset=64
    pub last_timestamp: u32, // offset=68
    pub device: *mut kgsl_device, // offset=72
    pub context: *mut kgsl_context, // offset=80
}
unsafe impl Sync for kgsl_sync_timeline {}
const _: [(); 88] = [(); core::mem::size_of::<kgsl_sync_timeline>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_sync_timeline>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_sync_timeline, kref)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_sync_timeline, name)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_sync_timeline, fence_context)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_sync_timeline, child_list_head)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_sync_timeline, lock)];
const _: [(); 68] = [(); core::mem::offset_of!(kgsl_sync_timeline, last_timestamp)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_sync_timeline, device)];
const _: [(); 80] = [(); core::mem::offset_of!(kgsl_sync_timeline, context)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_syncsource {
    pub refcount: kref, // offset=0
    pub name: [u8; 32], // offset=4
    pub id: i32, // offset=36
    pub private: *mut kgsl_process_private, // offset=40
    pub child_list_head: list_head, // offset=48
    pub lock: spinlock, // offset=64
    _pad_0: [u8; 4],
}
unsafe impl Sync for kgsl_syncsource {}
const _: [(); 72] = [(); core::mem::size_of::<kgsl_syncsource>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_syncsource>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_syncsource, refcount)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_syncsource, name)];
const _: [(); 36] = [(); core::mem::offset_of!(kgsl_syncsource, id)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_syncsource, private)];
const _: [(); 48] = [(); core::mem::offset_of!(kgsl_syncsource, child_list_head)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_syncsource, lock)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_syncsource_create {
    pub id: u32, // offset=0
    pub __pad: [u32; 3], // offset=4
}
unsafe impl Sync for kgsl_syncsource_create {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_syncsource_create>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_syncsource_create>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_syncsource_create, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_syncsource_create, __pad)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_syncsource_create_fence {
    pub id: u32, // offset=0
    pub fence_fd: i32, // offset=4
    pub __pad: [u32; 4], // offset=8
}
unsafe impl Sync for kgsl_syncsource_create_fence {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_syncsource_create_fence>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_syncsource_create_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_syncsource_create_fence, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_syncsource_create_fence, fence_fd)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_syncsource_create_fence, __pad)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_syncsource_destroy {
    pub id: u32, // offset=0
    pub __pad: [u32; 3], // offset=4
}
unsafe impl Sync for kgsl_syncsource_destroy {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_syncsource_destroy>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_syncsource_destroy>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_syncsource_destroy, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_syncsource_destroy, __pad)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_syncsource_fence {
    pub fence: dma_fence, // offset=0
    pub parent: *mut kgsl_syncsource, // offset=64
    pub child_list: list_head, // offset=72
}
unsafe impl Sync for kgsl_syncsource_fence {}
const _: [(); 88] = [(); core::mem::size_of::<kgsl_syncsource_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_syncsource_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_syncsource_fence, fence)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_syncsource_fence, parent)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_syncsource_fence, child_list)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_syncsource_signal_fence {
    pub id: u32, // offset=0
    pub fence_fd: i32, // offset=4
    pub __pad: [u32; 4], // offset=8
}
unsafe impl Sync for kgsl_syncsource_signal_fence {}
const _: [(); 24] = [(); core::mem::size_of::<kgsl_syncsource_signal_fence>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_syncsource_signal_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_syncsource_signal_fence, id)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_syncsource_signal_fence, fence_fd)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_syncsource_signal_fence, __pad)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timeline {
    pub context: u64, // offset=0
    pub id: i32, // offset=8
    _pad_0: [u8; 4],
    pub value: u64, // offset=16
    pub fence_lock: spinlock, // offset=24
    pub lock: spinlock, // offset=28
    pub r#ref: kref, // offset=32
    _pad_1: [u8; 4],
    pub fences: list_head, // offset=40
    pub events: list_head, // offset=56
    pub name: [u8; 32], // offset=72
    pub dev_priv: *mut kgsl_device_private, // offset=104
}
unsafe impl Sync for kgsl_timeline {}
const _: [(); 112] = [(); core::mem::size_of::<kgsl_timeline>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_timeline>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timeline, context)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_timeline, id)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_timeline, value)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_timeline, fence_lock)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_timeline, lock)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_timeline, r#ref)];
const _: [(); 40] = [(); core::mem::offset_of!(kgsl_timeline, fences)];
const _: [(); 56] = [(); core::mem::offset_of!(kgsl_timeline, events)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_timeline, name)];
const _: [(); 104] = [(); core::mem::offset_of!(kgsl_timeline, dev_priv)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timeline_create {
    pub seqno: u64, // offset=0
    pub id: u32, // offset=8
    pub padding: u32, // offset=12
}
unsafe impl Sync for kgsl_timeline_create {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_timeline_create>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_timeline_create>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timeline_create, seqno)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_timeline_create, id)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_timeline_create, padding)];

// module-local | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timeline_event {
    pub timeline: *mut kgsl_timeline, // offset=0
    pub seqno: u64, // offset=8
    pub context: *mut kgsl_context, // offset=16
    pub timestamp: u32, // offset=24
    _pad_0: [u8; 4],
    pub node: list_head, // offset=32
}
unsafe impl Sync for kgsl_timeline_event {}
const _: [(); 48] = [(); core::mem::size_of::<kgsl_timeline_event>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_timeline_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timeline_event, timeline)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_timeline_event, seqno)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_timeline_event, context)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_timeline_event, timestamp)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_timeline_event, node)];

// module-local | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timeline_fence {
    pub base: dma_fence, // offset=0
    pub timeline: *mut kgsl_timeline, // offset=64
    pub node: list_head, // offset=72
}
unsafe impl Sync for kgsl_timeline_fence {}
const _: [(); 88] = [(); core::mem::size_of::<kgsl_timeline_fence>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_timeline_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timeline_fence, base)];
const _: [(); 64] = [(); core::mem::offset_of!(kgsl_timeline_fence, timeline)];
const _: [(); 72] = [(); core::mem::offset_of!(kgsl_timeline_fence, node)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timeline_fence_get {
    pub seqno: u64, // offset=0
    pub timeline: u32, // offset=8
    pub handle: i32, // offset=12
}
unsafe impl Sync for kgsl_timeline_fence_get {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_timeline_fence_get>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_timeline_fence_get>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timeline_fence_get, seqno)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_timeline_fence_get, timeline)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_timeline_fence_get, handle)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timeline_signal {
    pub timelines: u64, // offset=0
    pub count: u32, // offset=8
    pub timelines_size: u32, // offset=12
}
unsafe impl Sync for kgsl_timeline_signal {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_timeline_signal>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_timeline_signal>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timeline_signal, timelines)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_timeline_signal, count)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_timeline_signal, timelines_size)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timeline_val {
    pub seqno: u64, // offset=0
    pub timeline: u32, // offset=8
    pub padding: u32, // offset=12
}
unsafe impl Sync for kgsl_timeline_val {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_timeline_val>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_timeline_val>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timeline_val, seqno)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_timeline_val, timeline)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_timeline_val, padding)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timeline_wait {
    pub tv_sec: i64, // offset=0
    pub tv_nsec: i64, // offset=8
    pub timelines: u64, // offset=16
    pub count: u32, // offset=24
    pub timelines_size: u32, // offset=28
    pub flags: u32, // offset=32
    pub padding: u32, // offset=36
}
unsafe impl Sync for kgsl_timeline_wait {}
const _: [(); 40] = [(); core::mem::size_of::<kgsl_timeline_wait>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_timeline_wait>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timeline_wait, tv_sec)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_timeline_wait, tv_nsec)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_timeline_wait, timelines)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_timeline_wait, count)];
const _: [(); 28] = [(); core::mem::offset_of!(kgsl_timeline_wait, timelines_size)];
const _: [(); 32] = [(); core::mem::offset_of!(kgsl_timeline_wait, flags)];
const _: [(); 36] = [(); core::mem::offset_of!(kgsl_timeline_wait, padding)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timestamp_event {
    pub r#type: i32, // offset=0
    pub timestamp: u32, // offset=4
    pub context_id: u32, // offset=8
    _pad_0: [u8; 4],
    pub r#priv: *mut core::ffi::c_void, // offset=16
    pub len: u64, // offset=24
}
unsafe impl Sync for kgsl_timestamp_event {}
const _: [(); 32] = [(); core::mem::size_of::<kgsl_timestamp_event>()];
const _: [(); 8] = [(); core::mem::align_of::<kgsl_timestamp_event>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timestamp_event, r#type)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_timestamp_event, timestamp)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_timestamp_event, context_id)];
const _: [(); 16] = [(); core::mem::offset_of!(kgsl_timestamp_event, r#priv)];
const _: [(); 24] = [(); core::mem::offset_of!(kgsl_timestamp_event, len)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_timestamp_event_fence {
    pub fence_fd: i32, // offset=0
}
unsafe impl Sync for kgsl_timestamp_event_fence {}
const _: [(); 4] = [(); core::mem::size_of::<kgsl_timestamp_event_fence>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_timestamp_event_fence>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_timestamp_event_fence, fence_fd)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_ucode_version {
    pub pfp: u32, // offset=0
    pub pm4: u32, // offset=4
}
unsafe impl Sync for kgsl_ucode_version {}
const _: [(); 8] = [(); core::mem::size_of::<kgsl_ucode_version>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_ucode_version>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_ucode_version, pfp)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_ucode_version, pm4)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kgsl_version {
    pub drv_major: u32, // offset=0
    pub drv_minor: u32, // offset=4
    pub dev_major: u32, // offset=8
    pub dev_minor: u32, // offset=12
}
unsafe impl Sync for kgsl_version {}
const _: [(); 16] = [(); core::mem::size_of::<kgsl_version>()];
const _: [(); 4] = [(); core::mem::align_of::<kgsl_version>()];
const _: [(); 0] = [(); core::mem::offset_of!(kgsl_version, drv_major)];
const _: [(); 4] = [(); core::mem::offset_of!(kgsl_version, drv_minor)];
const _: [(); 8] = [(); core::mem::offset_of!(kgsl_version, dev_major)];
const _: [(); 12] = [(); core::mem::offset_of!(kgsl_version, dev_minor)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmem_cache { _opaque: [u8; 0] }
unsafe impl Sync for kmem_cache {}

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct kmem_cache_args {
    pub align: u32, // offset=0
    _pad_0: [u8; 36],
}
unsafe impl Sync for kmem_cache_args {}
const _: [(); 40] = [(); core::mem::size_of::<kmem_cache_args>()];
const _: [(); 8] = [(); core::mem::align_of::<kmem_cache_args>()];
const _: [(); 0] = [(); core::mem::offset_of!(kmem_cache_args, align)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_attribute {
    pub attr: attribute, // offset=0
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *mut u8) -> i64>, // offset=16
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>, // offset=24
}
unsafe impl Sync for kobj_attribute {}
const _: [(); 32] = [(); core::mem::size_of::<kobj_attribute>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_attribute>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_attribute, attr)];
const _: [(); 16] = [(); core::mem::offset_of!(kobj_attribute, show)];
const _: [(); 24] = [(); core::mem::offset_of!(kobj_attribute, store)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobj_type {
    pub release: Option<unsafe extern "C" fn(*mut kobject)>, // offset=0
    pub sysfs_ops: *const sysfs_ops, // offset=8
    pub default_groups: *mut *const attribute_group, // offset=16
    _pad_0: [u8; 24],
}
unsafe impl Sync for kobj_type {}
const _: [(); 48] = [(); core::mem::size_of::<kobj_type>()];
const _: [(); 8] = [(); core::mem::align_of::<kobj_type>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobj_type, release)];
const _: [(); 8] = [(); core::mem::offset_of!(kobj_type, sysfs_ops)];
const _: [(); 16] = [(); core::mem::offset_of!(kobj_type, default_groups)];

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kobject {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for kobject {}
impl kobject {
    #[inline(always)]
    pub const unsafe fn __bf_get_state_in_sysfs(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(60);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_state_in_sysfs(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(60);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_state_initialized(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(60);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_state_initialized(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(60);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 64] = [(); core::mem::size_of::<kobject>()];
const _: [(); 8] = [(); core::mem::align_of::<kobject>()];
const _: [(); 0] = [(); core::mem::offset_of!(kobject, name)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct kref {
    _pad_0: [u8; 4],
}
unsafe impl Sync for kref {}
const _: [(); 4] = [(); core::mem::size_of::<kref>()];
const _: [(); 4] = [(); core::mem::align_of::<kref>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kthread_work {
    pub node: list_head, // offset=0
    pub func: Option<unsafe extern "C" fn(*mut kthread_work)>, // offset=16
    _pad_0: [u8; 16],
}
unsafe impl Sync for kthread_work {}
const _: [(); 40] = [(); core::mem::size_of::<kthread_work>()];
const _: [(); 8] = [(); core::mem::align_of::<kthread_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(kthread_work, node)];
const _: [(); 16] = [(); core::mem::offset_of!(kthread_work, func)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kthread_worker {
    _pad_0: [u8; 40],
    pub task: *mut task_struct, // offset=40
    _pad_1: [u8; 8],
}
unsafe impl Sync for kthread_worker {}
const _: [(); 56] = [(); core::mem::size_of::<kthread_worker>()];
const _: [(); 8] = [(); core::mem::align_of::<kthread_worker>()];
const _: [(); 40] = [(); core::mem::offset_of!(kthread_worker, task)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kuid_t {
    pub val: u32, // offset=0
}
unsafe impl Sync for kuid_t {}
const _: [(); 4] = [(); core::mem::size_of::<kuid_t>()];
const _: [(); 4] = [(); core::mem::align_of::<kuid_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(kuid_t, val)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct list_head {
    pub next: *mut list_head, // offset=0
    pub prev: *mut list_head, // offset=8
}
unsafe impl Sync for list_head {}
const _: [(); 16] = [(); core::mem::size_of::<list_head>()];
const _: [(); 8] = [(); core::mem::align_of::<list_head>()];
const _: [(); 0] = [(); core::mem::offset_of!(list_head, next)];
const _: [(); 8] = [(); core::mem::offset_of!(list_head, prev)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct llcc_slice_desc {
    _pad_0: [u8; 24],
}
unsafe impl Sync for llcc_slice_desc {}
const _: [(); 24] = [(); core::mem::size_of::<llcc_slice_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<llcc_slice_desc>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct llist_head {
    _pad_0: [u8; 8],
}
unsafe impl Sync for llist_head {}
const _: [(); 8] = [(); core::mem::size_of::<llist_head>()];
const _: [(); 8] = [(); core::mem::align_of::<llist_head>()];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct llist_node {
    pub next: *mut llist_node, // offset=0
}
unsafe impl Sync for llist_node {}
const _: [(); 8] = [(); core::mem::size_of::<llist_node>()];
const _: [(); 8] = [(); core::mem::align_of::<llist_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(llist_node, next)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mbox_chan { _opaque: [u8; 0] }
unsafe impl Sync for mbox_chan {}

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mbox_client {
    pub dev: *mut device, // offset=0
    pub tx_block: bool, // offset=8
    _pad_0: [u8; 7],
    pub tx_tout: u64, // offset=16
    pub knows_txdone: bool, // offset=24
    _pad_1: [u8; 31],
}
unsafe impl Sync for mbox_client {}
const _: [(); 56] = [(); core::mem::size_of::<mbox_client>()];
const _: [(); 8] = [(); core::mem::align_of::<mbox_client>()];
const _: [(); 0] = [(); core::mem::offset_of!(mbox_client, dev)];
const _: [(); 8] = [(); core::mem::offset_of!(mbox_client, tx_block)];
const _: [(); 16] = [(); core::mem::offset_of!(mbox_client, tx_tout)];
const _: [(); 24] = [(); core::mem::offset_of!(mbox_client, knows_txdone)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct md_region {
    pub name: [u8; 13], // offset=0
    _pad_0: [u8; 11],
    pub virt_addr: u64, // offset=24
    pub phys_addr: u64, // offset=32
    pub size: u64, // offset=40
}
unsafe impl Sync for md_region {}
const _: [(); 48] = [(); core::mem::size_of::<md_region>()];
const _: [(); 8] = [(); core::mem::align_of::<md_region>()];
const _: [(); 0] = [(); core::mem::offset_of!(md_region, name)];
const _: [(); 24] = [(); core::mem::offset_of!(md_region, virt_addr)];
const _: [(); 32] = [(); core::mem::offset_of!(md_region, phys_addr)];
const _: [(); 40] = [(); core::mem::offset_of!(md_region, size)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct mem_entry {
    pub gpuaddr: u64, // offset=0
    pub size: u64, // offset=8
    pub r#type: u32, // offset=16
}
unsafe impl Sync for mem_entry {}
const _: [(); 20] = [(); core::mem::size_of::<mem_entry>()];
const _: [(); 1] = [(); core::mem::align_of::<mem_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(mem_entry, gpuaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(mem_entry, size)];
const _: [(); 16] = [(); core::mem::offset_of!(mem_entry, r#type)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct memfree_entry {
    pub ptname: i32, // offset=0
    _pad_0: [u8; 4],
    pub gpuaddr: u64, // offset=8
    pub size: u64, // offset=16
    pub pid: i32, // offset=24
    _pad_1: [u8; 4],
    pub flags: u64, // offset=32
}
unsafe impl Sync for memfree_entry {}
const _: [(); 40] = [(); core::mem::size_of::<memfree_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<memfree_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(memfree_entry, ptname)];
const _: [(); 8] = [(); core::mem::offset_of!(memfree_entry, gpuaddr)];
const _: [(); 16] = [(); core::mem::offset_of!(memfree_entry, size)];
const _: [(); 24] = [(); core::mem::offset_of!(memfree_entry, pid)];
const _: [(); 32] = [(); core::mem::offset_of!(memfree_entry, flags)];

// kernel-abi | clang sizeof=1472 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct mm_struct {
    _pad_0: [u8; 1472],
}
unsafe impl Sync for mm_struct {}
const _: [(); 1472] = [(); core::mem::size_of::<mm_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<mm_struct>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_adreno_extended_profile {
    pub private_data: *mut devfreq_msm_adreno_tz_data, // offset=0
    pub profile: devfreq_dev_profile, // offset=8
}
unsafe impl Sync for msm_adreno_extended_profile {}
const _: [(); 80] = [(); core::mem::size_of::<msm_adreno_extended_profile>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_adreno_extended_profile>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_adreno_extended_profile, private_data)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_adreno_extended_profile, profile)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msm_busmon_extended_profile {
    pub flag: u32, // offset=0
    _pad_0: [u8; 4],
    pub percent_ab: u64, // offset=8
    pub ab_mbytes: u64, // offset=16
    pub private_data: *mut devfreq_msm_adreno_tz_data, // offset=24
    pub profile: devfreq_dev_profile, // offset=32
}
unsafe impl Sync for msm_busmon_extended_profile {}
const _: [(); 104] = [(); core::mem::size_of::<msm_busmon_extended_profile>()];
const _: [(); 8] = [(); core::mem::align_of::<msm_busmon_extended_profile>()];
const _: [(); 0] = [(); core::mem::offset_of!(msm_busmon_extended_profile, flag)];
const _: [(); 8] = [(); core::mem::offset_of!(msm_busmon_extended_profile, percent_ab)];
const _: [(); 16] = [(); core::mem::offset_of!(msm_busmon_extended_profile, ab_mbytes)];
const _: [(); 24] = [(); core::mem::offset_of!(msm_busmon_extended_profile, private_data)];
const _: [(); 32] = [(); core::mem::offset_of!(msm_busmon_extended_profile, profile)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex {
    pub owner: atomic64_t, // offset=0
    pub wait_lock: raw_spinlock, // offset=8
    _pad_0: [u8; 4],
    pub first_waiter: *mut mutex_waiter, // offset=16
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];
const _: [(); 0] = [(); core::mem::offset_of!(mutex, owner)];
const _: [(); 8] = [(); core::mem::offset_of!(mutex, wait_lock)];
const _: [(); 16] = [(); core::mem::offset_of!(mutex, first_waiter)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct mutex_waiter { _opaque: [u8; 0] }
unsafe impl Sync for mutex_waiter {}

// kernel-abi | clang sizeof=390 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct new_utsname {
    _pad_0: [u8; 130],
    pub release: [u8; 65], // offset=130
    pub version: [u8; 65], // offset=195
    _pad_1: [u8; 130],
}
unsafe impl Sync for new_utsname {}
const _: [(); 390] = [(); core::mem::size_of::<new_utsname>()];
const _: [(); 1] = [(); core::mem::align_of::<new_utsname>()];
const _: [(); 130] = [(); core::mem::offset_of!(new_utsname, release)];
const _: [(); 195] = [(); core::mem::offset_of!(new_utsname, version)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct notifier_block {
    pub notifier_call: Option<unsafe extern "C" fn(*mut notifier_block, u64, *mut core::ffi::c_void) -> i32>, // offset=0
    _pad_0: [u8; 8],
    pub priority: i32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for notifier_block {}
const _: [(); 24] = [(); core::mem::size_of::<notifier_block>()];
const _: [(); 8] = [(); core::mem::align_of::<notifier_block>()];
const _: [(); 0] = [(); core::mem::offset_of!(notifier_block, notifier_call)];
const _: [(); 16] = [(); core::mem::offset_of!(notifier_block, priority)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct nvmem_cell { _opaque: [u8; 0] }
unsafe impl Sync for nvmem_cell {}

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_dev_auxdata {
    _pad_0: [u8; 32],
}
unsafe impl Sync for of_dev_auxdata {}
const _: [(); 32] = [(); core::mem::size_of::<of_dev_auxdata>()];
const _: [(); 8] = [(); core::mem::align_of::<of_dev_auxdata>()];

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    pub data: *const core::ffi::c_void, // offset=192
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];
const _: [(); 192] = [(); core::mem::offset_of!(of_device_id, data)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct opp_desc {
    pub vote: u32, // offset=0
    pub freq: u32, // offset=4
}
unsafe impl Sync for opp_desc {}
const _: [(); 8] = [(); core::mem::size_of::<opp_desc>()];
const _: [(); 1] = [(); core::mem::align_of::<opp_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(opp_desc, vote)];
const _: [(); 4] = [(); core::mem::offset_of!(opp_desc, freq)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct opp_gx_desc {
    pub vote: u32, // offset=0
    pub dep_vote: u32, // offset=4
    pub freq: u32, // offset=8
}
unsafe impl Sync for opp_gx_desc {}
const _: [(); 12] = [(); core::mem::size_of::<opp_gx_desc>()];
const _: [(); 1] = [(); core::mem::align_of::<opp_gx_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(opp_gx_desc, vote)];
const _: [(); 4] = [(); core::mem::offset_of!(opp_gx_desc, dep_vote)];
const _: [(); 8] = [(); core::mem::offset_of!(opp_gx_desc, freq)];

// kernel-abi | clang sizeof=64 align=16 packed=false
#[repr(C, align(16))]
#[derive(Copy, Clone)]
pub struct page {
    _pad_0: [u8; 8],
    pub lru: list_head, // offset=8
    _pad_1: [u8; 40],
}
unsafe impl Sync for page {}
const _: [(); 64] = [(); core::mem::size_of::<page>()];
const _: [(); 16] = [(); core::mem::align_of::<page>()];
const _: [(); 8] = [(); core::mem::offset_of!(page, lru)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct payload_section {
    pub r#type: u16, // offset=0
    pub dwords: u16, // offset=2
    pub data: [u32; 0], // offset=4
}
unsafe impl Sync for payload_section {}
const _: [(); 4] = [(); core::mem::size_of::<payload_section>()];
const _: [(); 1] = [(); core::mem::align_of::<payload_section>()];
const _: [(); 0] = [(); core::mem::offset_of!(payload_section, r#type)];
const _: [(); 2] = [(); core::mem::offset_of!(payload_section, dwords)];
const _: [(); 4] = [(); core::mem::offset_of!(payload_section, data)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pending_cmd {
    pub sent_hdr: u32, // offset=0
    pub results: [u32; 19], // offset=4
    pub complete: completion, // offset=80
    pub node: list_head, // offset=112
}
unsafe impl Sync for pending_cmd {}
const _: [(); 128] = [(); core::mem::size_of::<pending_cmd>()];
const _: [(); 8] = [(); core::mem::align_of::<pending_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(pending_cmd, sent_hdr)];
const _: [(); 4] = [(); core::mem::offset_of!(pending_cmd, results)];
const _: [(); 80] = [(); core::mem::offset_of!(pending_cmd, complete)];
const _: [(); 112] = [(); core::mem::offset_of!(pending_cmd, node)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct pgprot_t {
    pub pgprot: u64, // offset=0
}
unsafe impl Sync for pgprot_t {}
const _: [(); 8] = [(); core::mem::size_of::<pgprot_t>()];
const _: [(); 8] = [(); core::mem::align_of::<pgprot_t>()];
const _: [(); 0] = [(); core::mem::offset_of!(pgprot_t, pgprot)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct pid {
    _pad_0: [u8; 128],
}
unsafe impl Sync for pid {}
const _: [(); 128] = [(); core::mem::size_of::<pid>()];
const _: [(); 8] = [(); core::mem::align_of::<pid>()];

// kernel-abi | clang sizeof=896 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_device {
    _pad_0: [u8; 16],
    pub dev: device, // offset=16
    _pad_1: [u8; 56],
}
unsafe impl Sync for platform_device {}
const _: [(); 896] = [(); core::mem::size_of::<platform_device>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_device>()];
const _: [(); 16] = [(); core::mem::offset_of!(platform_device, dev)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct platform_driver {
    pub probe: Option<unsafe extern "C" fn(*mut platform_device) -> i32>, // offset=0
    pub remove: Option<unsafe extern "C" fn(*mut platform_device)>, // offset=8
    _pad_0: [u8; 24],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 8] = [(); core::mem::offset_of!(platform_driver, remove)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct property {
    _pad_0: [u8; 104],
}
unsafe impl Sync for property {}
const _: [(); 104] = [(); core::mem::size_of::<property>()];
const _: [(); 8] = [(); core::mem::align_of::<property>()];

// kernel-abi | clang sizeof=144 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qcom_io_pgtable_info {
    pub cfg: io_pgtable_cfg, // offset=0
    _pad_0: [u8; 40],
}
unsafe impl Sync for qcom_io_pgtable_info {}
const _: [(); 144] = [(); core::mem::size_of::<qcom_io_pgtable_info>()];
const _: [(); 8] = [(); core::mem::align_of::<qcom_io_pgtable_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(qcom_io_pgtable_info, cfg)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmp { _opaque: [u8; 0] }
unsafe impl Sync for qmp {}

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qmp_pkt {
    pub size: u32, // offset=0
    _pad_0: [u8; 4],
    pub data: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for qmp_pkt {}
const _: [(); 16] = [(); core::mem::size_of::<qmp_pkt>()];
const _: [(); 8] = [(); core::mem::align_of::<qmp_pkt>()];
const _: [(); 0] = [(); core::mem::offset_of!(qmp_pkt, size)];
const _: [(); 8] = [(); core::mem::offset_of!(qmp_pkt, data)];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qrwlock {
    pub cnts: atomic_t, // offset=0
    pub wait_lock: qspinlock, // offset=4
}
unsafe impl Sync for qrwlock {}
const _: [(); 8] = [(); core::mem::size_of::<qrwlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qrwlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qrwlock, cnts)];
const _: [(); 4] = [(); core::mem::offset_of!(qrwlock, wait_lock)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct qspinlock {
    pub val: atomic_t, // offset=0
}
unsafe impl Sync for qspinlock {}
const _: [(); 4] = [(); core::mem::size_of::<qspinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<qspinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(qspinlock, val)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct ratelimit_state {
    pub lock: raw_spinlock, // offset=0
    pub interval: i32, // offset=4
    pub burst: i32, // offset=8
    _pad_0: [u8; 8],
    pub flags: u32, // offset=20
    _pad_1: [u8; 8],
}
unsafe impl Sync for ratelimit_state {}
const _: [(); 32] = [(); core::mem::size_of::<ratelimit_state>()];
const _: [(); 8] = [(); core::mem::align_of::<ratelimit_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(ratelimit_state, lock)];
const _: [(); 4] = [(); core::mem::offset_of!(ratelimit_state, interval)];
const _: [(); 8] = [(); core::mem::offset_of!(ratelimit_state, burst)];
const _: [(); 20] = [(); core::mem::offset_of!(ratelimit_state, flags)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct raw_spinlock {
    pub raw_lock: qspinlock, // offset=0
}
unsafe impl Sync for raw_spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<raw_spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<raw_spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(raw_spinlock, raw_lock)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rb_node {
    _pad_0: [u8; 8],
    pub rb_right: *mut rb_node, // offset=8
    pub rb_left: *mut rb_node, // offset=16
}
unsafe impl Sync for rb_node {}
const _: [(); 24] = [(); core::mem::size_of::<rb_node>()];
const _: [(); 8] = [(); core::mem::align_of::<rb_node>()];
const _: [(); 8] = [(); core::mem::offset_of!(rb_node, rb_right)];
const _: [(); 16] = [(); core::mem::offset_of!(rb_node, rb_left)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rb_root {
    pub rb_node: *mut rb_node, // offset=0
}
unsafe impl Sync for rb_root {}
const _: [(); 8] = [(); core::mem::size_of::<rb_root>()];
const _: [(); 8] = [(); core::mem::align_of::<rb_root>()];
const _: [(); 0] = [(); core::mem::offset_of!(rb_root, rb_node)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rb_root_cached {
    pub rb_root: rb_root, // offset=0
    pub rb_leftmost: *mut rb_node, // offset=8
}
unsafe impl Sync for rb_root_cached {}
const _: [(); 16] = [(); core::mem::size_of::<rb_root_cached>()];
const _: [(); 8] = [(); core::mem::align_of::<rb_root_cached>()];
const _: [(); 0] = [(); core::mem::offset_of!(rb_root_cached, rb_root)];
const _: [(); 8] = [(); core::mem::offset_of!(rb_root_cached, rb_leftmost)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reg_list {
    pub regs: *const u32, // offset=0
    pub count: u32, // offset=8
    _pad_0: [u8; 4],
    pub sel: *const sel_reg, // offset=16
    pub offset: u64, // offset=24
}
unsafe impl Sync for reg_list {}
const _: [(); 32] = [(); core::mem::size_of::<reg_list>()];
const _: [(); 8] = [(); core::mem::align_of::<reg_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(reg_list, regs)];
const _: [(); 8] = [(); core::mem::offset_of!(reg_list, count)];
const _: [(); 16] = [(); core::mem::offset_of!(reg_list, sel)];
const _: [(); 24] = [(); core::mem::offset_of!(reg_list, offset)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct registers {
    pub regs: *const u32, // offset=0
    pub size: u64, // offset=8
}
unsafe impl Sync for registers {}
const _: [(); 16] = [(); core::mem::size_of::<registers>()];
const _: [(); 8] = [(); core::mem::align_of::<registers>()];
const _: [(); 0] = [(); core::mem::offset_of!(registers, regs)];
const _: [(); 8] = [(); core::mem::offset_of!(registers, size)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct regulator { _opaque: [u8; 0] }
unsafe impl Sync for regulator {}

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct reset_control { _opaque: [u8; 0] }
unsafe impl Sync for reset_control {}

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct resource {
    pub start: u64, // offset=0
    _pad_0: [u8; 56],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];
const _: [(); 0] = [(); core::mem::offset_of!(resource, start)];

// module-local | clang sizeof=64 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct retire_info {
    pub inflight: i32, // offset=0
    pub rb_id: i32, // offset=4
    pub rptr: u32, // offset=8
    pub wptr: u32, // offset=12
    pub gmu_dispatch_queue: u32, // offset=16
    pub timestamp: u32, // offset=20
    pub submitted_to_rb: u64, // offset=24
    pub sop: u64, // offset=32
    pub eop: u64, // offset=40
    pub retired_on_gmu: u64, // offset=48
    pub active: u64, // offset=56
}
unsafe impl Sync for retire_info {}
const _: [(); 64] = [(); core::mem::size_of::<retire_info>()];
const _: [(); 8] = [(); core::mem::align_of::<retire_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(retire_info, inflight)];
const _: [(); 4] = [(); core::mem::offset_of!(retire_info, rb_id)];
const _: [(); 8] = [(); core::mem::offset_of!(retire_info, rptr)];
const _: [(); 12] = [(); core::mem::offset_of!(retire_info, wptr)];
const _: [(); 16] = [(); core::mem::offset_of!(retire_info, gmu_dispatch_queue)];
const _: [(); 20] = [(); core::mem::offset_of!(retire_info, timestamp)];
const _: [(); 24] = [(); core::mem::offset_of!(retire_info, submitted_to_rb)];
const _: [(); 32] = [(); core::mem::offset_of!(retire_info, sop)];
const _: [(); 40] = [(); core::mem::offset_of!(retire_info, eop)];
const _: [(); 48] = [(); core::mem::offset_of!(retire_info, retired_on_gmu)];
const _: [(); 56] = [(); core::mem::offset_of!(retire_info, active)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmh_arc_vals {
    pub num: u32, // offset=0
    _pad_0: [u8; 4],
    pub val: *const u16, // offset=8
}
unsafe impl Sync for rpmh_arc_vals {}
const _: [(); 16] = [(); core::mem::size_of::<rpmh_arc_vals>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmh_arc_vals>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmh_arc_vals, num)];
const _: [(); 8] = [(); core::mem::offset_of!(rpmh_arc_vals, val)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rpmh_bw_votes {
    pub wait_bitmask: u32, // offset=0
    pub num_cmds: u32, // offset=4
    pub addrs: *mut u32, // offset=8
    pub num_levels: u32, // offset=16
    _pad_0: [u8; 4],
    pub cmds: *mut *mut u32, // offset=24
}
unsafe impl Sync for rpmh_bw_votes {}
const _: [(); 32] = [(); core::mem::size_of::<rpmh_bw_votes>()];
const _: [(); 8] = [(); core::mem::align_of::<rpmh_bw_votes>()];
const _: [(); 0] = [(); core::mem::offset_of!(rpmh_bw_votes, wait_bitmask)];
const _: [(); 4] = [(); core::mem::offset_of!(rpmh_bw_votes, num_cmds)];
const _: [(); 8] = [(); core::mem::offset_of!(rpmh_bw_votes, addrs)];
const _: [(); 16] = [(); core::mem::offset_of!(rpmh_bw_votes, num_levels)];
const _: [(); 24] = [(); core::mem::offset_of!(rpmh_bw_votes, cmds)];

// kernel-abi | clang sizeof=1360 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct rproc {
    _pad_0: [u8; 1360],
}
unsafe impl Sync for rproc {}
const _: [(); 1360] = [(); core::mem::size_of::<rproc>()];
const _: [(); 8] = [(); core::mem::align_of::<rproc>()];

// kernel-abi | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct rwlock {
    pub raw_lock: qrwlock, // offset=0
}
unsafe impl Sync for rwlock {}
const _: [(); 8] = [(); core::mem::size_of::<rwlock>()];
const _: [(); 4] = [(); core::mem::align_of::<rwlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(rwlock, raw_lock)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct scatterlist {
    _pad_0: [u8; 12],
    pub length: u32, // offset=12
    pub dma_address: u64, // offset=16
    _pad_1: [u8; 8],
}
unsafe impl Sync for scatterlist {}
const _: [(); 32] = [(); core::mem::size_of::<scatterlist>()];
const _: [(); 8] = [(); core::mem::align_of::<scatterlist>()];
const _: [(); 12] = [(); core::mem::offset_of!(scatterlist, length)];
const _: [(); 16] = [(); core::mem::offset_of!(scatterlist, dma_address)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sel_reg {
    pub host_reg: u32, // offset=0
    pub cd_reg: u32, // offset=4
    pub val: u32, // offset=8
}
unsafe impl Sync for sel_reg {}
const _: [(); 12] = [(); core::mem::size_of::<sel_reg>()];
const _: [(); 4] = [(); core::mem::align_of::<sel_reg>()];
const _: [(); 0] = [(); core::mem::offset_of!(sel_reg, host_reg)];
const _: [(); 4] = [(); core::mem::offset_of!(sel_reg, cd_reg)];
const _: [(); 8] = [(); core::mem::offset_of!(sel_reg, val)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct seq_file {
    _pad_0: [u8; 104],
    pub private: *mut core::ffi::c_void, // offset=104
}
unsafe impl Sync for seq_file {}
const _: [(); 112] = [(); core::mem::size_of::<seq_file>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_file>()];
const _: [(); 104] = [(); core::mem::offset_of!(seq_file, private)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct seq_operations {
    pub start: Option<unsafe extern "C" fn(*mut seq_file, *mut i64) -> *mut core::ffi::c_void>, // offset=0
    pub stop: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void)>, // offset=8
    pub next: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void, *mut i64) -> *mut core::ffi::c_void>, // offset=16
    pub show: Option<unsafe extern "C" fn(*mut seq_file, *mut core::ffi::c_void) -> i32>, // offset=24
}
unsafe impl Sync for seq_operations {}
const _: [(); 32] = [(); core::mem::size_of::<seq_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<seq_operations>()];
const _: [(); 0] = [(); core::mem::offset_of!(seq_operations, start)];
const _: [(); 8] = [(); core::mem::offset_of!(seq_operations, stop)];
const _: [(); 16] = [(); core::mem::offset_of!(seq_operations, next)];
const _: [(); 24] = [(); core::mem::offset_of!(seq_operations, show)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct set_draw_state {
    pub cmd_stream_addr: u64, // offset=0
    pub cmd_stream_dwords: u64, // offset=8
}
unsafe impl Sync for set_draw_state {}
const _: [(); 16] = [(); core::mem::size_of::<set_draw_state>()];
const _: [(); 8] = [(); core::mem::align_of::<set_draw_state>()];
const _: [(); 0] = [(); core::mem::offset_of!(set_draw_state, cmd_stream_addr)];
const _: [(); 8] = [(); core::mem::offset_of!(set_draw_state, cmd_stream_dwords)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct sg_page_iter {
    _pad_0: [u8; 24],
}
unsafe impl Sync for sg_page_iter {}
const _: [(); 24] = [(); core::mem::size_of::<sg_page_iter>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_page_iter>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sg_table {
    pub sgl: *mut scatterlist, // offset=0
    pub nents: u32, // offset=8
    pub orig_nents: u32, // offset=12
}
unsafe impl Sync for sg_table {}
const _: [(); 16] = [(); core::mem::size_of::<sg_table>()];
const _: [(); 8] = [(); core::mem::align_of::<sg_table>()];
const _: [(); 0] = [(); core::mem::offset_of!(sg_table, sgl)];
const _: [(); 8] = [(); core::mem::offset_of!(sg_table, nents)];
const _: [(); 12] = [(); core::mem::offset_of!(sg_table, orig_nents)];

// kernel-abi | clang sizeof=696 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct shmem_inode_info {
    _pad_0: [u8; 688],
    pub android_vendor_data1: u64, // offset=688
}
unsafe impl Sync for shmem_inode_info {}
const _: [(); 696] = [(); core::mem::size_of::<shmem_inode_info>()];
const _: [(); 8] = [(); core::mem::align_of::<shmem_inode_info>()];
const _: [(); 688] = [(); core::mem::offset_of!(shmem_inode_info, android_vendor_data1)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct shrink_control {
    _pad_0: [u8; 8],
    pub nr_to_scan: u64, // offset=8
    _pad_1: [u8; 16],
}
unsafe impl Sync for shrink_control {}
const _: [(); 32] = [(); core::mem::size_of::<shrink_control>()];
const _: [(); 8] = [(); core::mem::align_of::<shrink_control>()];
const _: [(); 8] = [(); core::mem::offset_of!(shrink_control, nr_to_scan)];

// kernel-abi | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct shrinker {
    pub count_objects: Option<unsafe extern "C" fn(*mut shrinker, *mut shrink_control) -> u64>, // offset=0
    pub scan_objects: Option<unsafe extern "C" fn(*mut shrinker, *mut shrink_control) -> u64>, // offset=8
    pub batch: i64, // offset=16
    pub seeks: i32, // offset=24
    _pad_0: [u8; 100],
}
unsafe impl Sync for shrinker {}
const _: [(); 128] = [(); core::mem::size_of::<shrinker>()];
const _: [(); 8] = [(); core::mem::align_of::<shrinker>()];
const _: [(); 0] = [(); core::mem::offset_of!(shrinker, count_objects)];
const _: [(); 8] = [(); core::mem::offset_of!(shrinker, scan_objects)];
const _: [(); 16] = [(); core::mem::offset_of!(shrinker, batch)];
const _: [(); 24] = [(); core::mem::offset_of!(shrinker, seeks)];

// module-local | clang sizeof=96 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snapshot_ib_meta {
    pub snapshot: *mut kgsl_snapshot, // offset=0
    pub obj: *mut kgsl_snapshot_object, // offset=8
    pub ib1base: u64, // offset=16
    pub ib1size: u64, // offset=24
    pub ib2base: u64, // offset=32
    pub ib2size: u64, // offset=40
    pub ib3base: u64, // offset=48
    pub ib3size: u64, // offset=56
    pub ib1base_lpac: u64, // offset=64
    pub ib1size_lpac: u64, // offset=72
    pub ib2base_lpac: u64, // offset=80
    pub ib2size_lpac: u64, // offset=88
}
unsafe impl Sync for snapshot_ib_meta {}
const _: [(); 96] = [(); core::mem::size_of::<snapshot_ib_meta>()];
const _: [(); 8] = [(); core::mem::align_of::<snapshot_ib_meta>()];
const _: [(); 0] = [(); core::mem::offset_of!(snapshot_ib_meta, snapshot)];
const _: [(); 8] = [(); core::mem::offset_of!(snapshot_ib_meta, obj)];
const _: [(); 16] = [(); core::mem::offset_of!(snapshot_ib_meta, ib1base)];
const _: [(); 24] = [(); core::mem::offset_of!(snapshot_ib_meta, ib1size)];
const _: [(); 32] = [(); core::mem::offset_of!(snapshot_ib_meta, ib2base)];
const _: [(); 40] = [(); core::mem::offset_of!(snapshot_ib_meta, ib2size)];
const _: [(); 48] = [(); core::mem::offset_of!(snapshot_ib_meta, ib3base)];
const _: [(); 56] = [(); core::mem::offset_of!(snapshot_ib_meta, ib3size)];
const _: [(); 64] = [(); core::mem::offset_of!(snapshot_ib_meta, ib1base_lpac)];
const _: [(); 72] = [(); core::mem::offset_of!(snapshot_ib_meta, ib1size_lpac)];
const _: [(); 80] = [(); core::mem::offset_of!(snapshot_ib_meta, ib2base_lpac)];
const _: [(); 88] = [(); core::mem::offset_of!(snapshot_ib_meta, ib2size_lpac)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snapshot_obj_itr {
    pub buf: *mut u8, // offset=0
    pub pos: i32, // offset=8
    _pad_0: [u8; 4],
    pub offset: i64, // offset=16
    pub remain: u64, // offset=24
    pub write: u64, // offset=32
}
unsafe impl Sync for snapshot_obj_itr {}
const _: [(); 40] = [(); core::mem::size_of::<snapshot_obj_itr>()];
const _: [(); 8] = [(); core::mem::align_of::<snapshot_obj_itr>()];
const _: [(); 0] = [(); core::mem::offset_of!(snapshot_obj_itr, buf)];
const _: [(); 8] = [(); core::mem::offset_of!(snapshot_obj_itr, pos)];
const _: [(); 16] = [(); core::mem::offset_of!(snapshot_obj_itr, offset)];
const _: [(); 24] = [(); core::mem::offset_of!(snapshot_obj_itr, remain)];
const _: [(); 32] = [(); core::mem::offset_of!(snapshot_obj_itr, write)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct snapshot_rb_params {
    pub snapshot: *mut kgsl_snapshot, // offset=0
    pub rb: *mut adreno_ringbuffer, // offset=8
}
unsafe impl Sync for snapshot_rb_params {}
const _: [(); 16] = [(); core::mem::size_of::<snapshot_rb_params>()];
const _: [(); 8] = [(); core::mem::align_of::<snapshot_rb_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(snapshot_rb_params, snapshot)];
const _: [(); 8] = [(); core::mem::offset_of!(snapshot_rb_params, rb)];

// kernel-abi | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct spinlock {
    pub rlock: raw_spinlock, // offset=0
}
unsafe impl Sync for spinlock {}
const _: [(); 4] = [(); core::mem::size_of::<spinlock>()];
const _: [(); 4] = [(); core::mem::align_of::<spinlock>()];
const _: [(); 0] = [(); core::mem::offset_of!(spinlock, rlock)];

// kernel-abi | clang sizeof=456 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct srcu_notifier_head {
    _pad_0: [u8; 416],
    pub srcu: srcu_struct, // offset=416
    _pad_1: [u8; 8],
}
unsafe impl Sync for srcu_notifier_head {}
const _: [(); 456] = [(); core::mem::size_of::<srcu_notifier_head>()];
const _: [(); 8] = [(); core::mem::align_of::<srcu_notifier_head>()];
const _: [(); 416] = [(); core::mem::offset_of!(srcu_notifier_head, srcu)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct srcu_struct {
    _pad_0: [u8; 32],
}
unsafe impl Sync for srcu_struct {}
const _: [(); 32] = [(); core::mem::size_of::<srcu_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<srcu_struct>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct static_key {
    _pad_0: [u8; 16],
}
unsafe impl Sync for static_key {}
const _: [(); 16] = [(); core::mem::size_of::<static_key>()];
const _: [(); 8] = [(); core::mem::align_of::<static_key>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct static_key_false {
    pub key: static_key, // offset=0
}
unsafe impl Sync for static_key_false {}
const _: [(); 16] = [(); core::mem::size_of::<static_key_false>()];
const _: [(); 8] = [(); core::mem::align_of::<static_key_false>()];
const _: [(); 0] = [(); core::mem::offset_of!(static_key_false, key)];

// module-local | clang sizeof=20 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct submission_info {
    pub inflight: i32, // offset=0
    pub rb_id: u32, // offset=4
    pub rptr: u32, // offset=8
    pub wptr: u32, // offset=12
    pub gmu_dispatch_queue: u32, // offset=16
}
unsafe impl Sync for submission_info {}
const _: [(); 20] = [(); core::mem::size_of::<submission_info>()];
const _: [(); 4] = [(); core::mem::align_of::<submission_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(submission_info, inflight)];
const _: [(); 4] = [(); core::mem::offset_of!(submission_info, rb_id)];
const _: [(); 8] = [(); core::mem::offset_of!(submission_info, rptr)];
const _: [(); 12] = [(); core::mem::offset_of!(submission_info, wptr)];
const _: [(); 16] = [(); core::mem::offset_of!(submission_info, gmu_dispatch_queue)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sync_file {
    pub file: *mut file, // offset=0
    _pad_0: [u8; 112],
}
unsafe impl Sync for sync_file {}
const _: [(); 120] = [(); core::mem::size_of::<sync_file>()];
const _: [(); 8] = [(); core::mem::align_of::<sync_file>()];
const _: [(); 0] = [(); core::mem::offset_of!(sync_file, file)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct syncobj_flags {
    pub mask: u64, // offset=0
    pub name: *const u8, // offset=8
}
unsafe impl Sync for syncobj_flags {}
const _: [(); 16] = [(); core::mem::size_of::<syncobj_flags>()];
const _: [(); 8] = [(); core::mem::align_of::<syncobj_flags>()];
const _: [(); 0] = [(); core::mem::offset_of!(syncobj_flags, mask)];
const _: [(); 8] = [(); core::mem::offset_of!(syncobj_flags, name)];

// module-local | clang sizeof=80 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct syncobj_query_work {
    pub cmd: hfi_syncobj_query_cmd, // offset=0
    pub context: *mut kgsl_context, // offset=32
    pub work: kthread_work, // offset=40
}
unsafe impl Sync for syncobj_query_work {}
const _: [(); 80] = [(); core::mem::size_of::<syncobj_query_work>()];
const _: [(); 8] = [(); core::mem::align_of::<syncobj_query_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(syncobj_query_work, cmd)];
const _: [(); 32] = [(); core::mem::offset_of!(syncobj_query_work, context)];
const _: [(); 40] = [(); core::mem::offset_of!(syncobj_query_work, work)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_create_params {
    pub name: *const u8, // offset=0
    pub h_synx: *mut u32, // offset=8
    pub fence: *mut core::ffi::c_void, // offset=16
    pub flags: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for synx_create_params {}
const _: [(); 32] = [(); core::mem::size_of::<synx_create_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_create_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_create_params, name)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_create_params, h_synx)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_create_params, fence)];
const _: [(); 24] = [(); core::mem::offset_of!(synx_create_params, flags)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_hw_fence_descriptor {
    pub handle: *mut synx_session, // offset=0
    pub mem_descriptor: synx_queue_desc, // offset=8
}
unsafe impl Sync for synx_hw_fence_descriptor {}
const _: [(); 40] = [(); core::mem::size_of::<synx_hw_fence_descriptor>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_hw_fence_descriptor>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_hw_fence_descriptor, handle)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_hw_fence_descriptor, mem_descriptor)];

// kernel-abi | clang sizeof=192 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_hw_fence_hfi_queue_header {
    _pad_0: [u8; 12],
    pub queue_size: u32, // offset=12
    pub pkt_size: u32, // offset=16
    _pad_1: [u8; 44],
    pub read_index: u32, // offset=64
    _pad_2: [u8; 60],
    pub write_index: u32, // offset=128
    _pad_3: [u8; 60],
}
unsafe impl Sync for synx_hw_fence_hfi_queue_header {}
const _: [(); 192] = [(); core::mem::size_of::<synx_hw_fence_hfi_queue_header>()];
const _: [(); 4] = [(); core::mem::align_of::<synx_hw_fence_hfi_queue_header>()];
const _: [(); 12] = [(); core::mem::offset_of!(synx_hw_fence_hfi_queue_header, queue_size)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_hw_fence_hfi_queue_header, pkt_size)];
const _: [(); 64] = [(); core::mem::offset_of!(synx_hw_fence_hfi_queue_header, read_index)];
const _: [(); 128] = [(); core::mem::offset_of!(synx_hw_fence_hfi_queue_header, write_index)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_import_indv_params {
    pub new_h_synx: *mut u32, // offset=0
    pub flags: u32, // offset=8
    _pad_0: [u8; 4],
    pub fence: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for synx_import_indv_params {}
const _: [(); 24] = [(); core::mem::size_of::<synx_import_indv_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_import_indv_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_import_indv_params, new_h_synx)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_import_indv_params, flags)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_import_indv_params, fence)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_import_params {
    pub r#type: u32, // offset=0
    _pad_0: [u8; 4],
    pub indv: synx_import_indv_params, // offset=8
    _pad_1: [u8; 16],
}
unsafe impl Sync for synx_import_params {}
const _: [(); 48] = [(); core::mem::size_of::<synx_import_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_import_params>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_import_params, r#type)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_import_params, indv)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_initialization_params {
    _pad_0: [u8; 8],
    pub ptr: *mut synx_queue_desc, // offset=8
    pub id: u32, // offset=16
    _pad_1: [u8; 4],
}
unsafe impl Sync for synx_initialization_params {}
const _: [(); 24] = [(); core::mem::size_of::<synx_initialization_params>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_initialization_params>()];
const _: [(); 8] = [(); core::mem::offset_of!(synx_initialization_params, ptr)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_initialization_params, id)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct synx_queue_desc {
    pub vaddr: *mut core::ffi::c_void, // offset=0
    pub dev_addr: u64, // offset=8
    pub size: u64, // offset=16
    _pad_0: [u8; 8],
}
unsafe impl Sync for synx_queue_desc {}
const _: [(); 32] = [(); core::mem::size_of::<synx_queue_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_queue_desc>()];
const _: [(); 0] = [(); core::mem::offset_of!(synx_queue_desc, vaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(synx_queue_desc, dev_addr)];
const _: [(); 16] = [(); core::mem::offset_of!(synx_queue_desc, size)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct synx_session {
    _pad_0: [u8; 24],
}
unsafe impl Sync for synx_session {}
const _: [(); 24] = [(); core::mem::size_of::<synx_session>()];
const _: [(); 8] = [(); core::mem::align_of::<synx_session>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct sysfs_ops {
    pub show: Option<unsafe extern "C" fn(*mut kobject, *mut attribute, *mut u8) -> i64>, // offset=0
    pub store: Option<unsafe extern "C" fn(*mut kobject, *mut attribute, *const u8, u64) -> i64>, // offset=8
}
unsafe impl Sync for sysfs_ops {}
const _: [(); 16] = [(); core::mem::size_of::<sysfs_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<sysfs_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(sysfs_ops, show)];
const _: [(); 8] = [(); core::mem::offset_of!(sysfs_ops, store)];

// kernel-abi | clang sizeof=3968 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct task_struct {
    _pad_0: [u8; 24],
    pub __state: u32, // offset=24
    _pad_1: [u8; 1188],
    pub mm: *mut mm_struct, // offset=1216
    _pad_2: [u8; 120],
    pub pid: i32, // offset=1344
    _pad_3: [u8; 52],
    pub group_leader: *mut task_struct, // offset=1400
    _pad_4: [u8; 392],
    pub cred: *const cred, // offset=1800
    _pad_5: [u8; 8],
    pub comm: [u8; 16], // offset=1816
    _pad_6: [u8; 2136],
}
unsafe impl Sync for task_struct {}
const _: [(); 3968] = [(); core::mem::size_of::<task_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<task_struct>()];
const _: [(); 24] = [(); core::mem::offset_of!(task_struct, __state)];
const _: [(); 1216] = [(); core::mem::offset_of!(task_struct, mm)];
const _: [(); 1344] = [(); core::mem::offset_of!(task_struct, pid)];
const _: [(); 1400] = [(); core::mem::offset_of!(task_struct, group_leader)];
const _: [(); 1800] = [(); core::mem::offset_of!(task_struct, cred)];
const _: [(); 1816] = [(); core::mem::offset_of!(task_struct, comm)];

// kernel-abi | clang sizeof=952 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct thermal_cooling_device {
    _pad_0: [u8; 848],
    pub devdata: *mut core::ffi::c_void, // offset=848
    _pad_1: [u8; 96],
}
unsafe impl Sync for thermal_cooling_device {}
const _: [(); 952] = [(); core::mem::size_of::<thermal_cooling_device>()];
const _: [(); 8] = [(); core::mem::align_of::<thermal_cooling_device>()];
const _: [(); 848] = [(); core::mem::offset_of!(thermal_cooling_device, devdata)];

// kernel-abi | clang sizeof=48 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct thermal_cooling_device_ops {
    pub get_max_state: Option<unsafe extern "C" fn(*mut thermal_cooling_device, *mut u64) -> i32>, // offset=0
    pub get_cur_state: Option<unsafe extern "C" fn(*mut thermal_cooling_device, *mut u64) -> i32>, // offset=8
    pub set_cur_state: Option<unsafe extern "C" fn(*mut thermal_cooling_device, u64) -> i32>, // offset=16
    _pad_0: [u8; 24],
}
unsafe impl Sync for thermal_cooling_device_ops {}
const _: [(); 48] = [(); core::mem::size_of::<thermal_cooling_device_ops>()];
const _: [(); 8] = [(); core::mem::align_of::<thermal_cooling_device_ops>()];
const _: [(); 0] = [(); core::mem::offset_of!(thermal_cooling_device_ops, get_max_state)];
const _: [(); 8] = [(); core::mem::offset_of!(thermal_cooling_device_ops, get_cur_state)];
const _: [(); 16] = [(); core::mem::offset_of!(thermal_cooling_device_ops, set_cur_state)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct thermal_zone_device { _opaque: [u8; 0] }
unsafe impl Sync for thermal_zone_device {}

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct timer_list {
    _pad_0: [u8; 40],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timespec64 {
    pub tv_sec: i64, // offset=0
    pub tv_nsec: i64, // offset=8
}
unsafe impl Sync for timespec64 {}
const _: [(); 16] = [(); core::mem::size_of::<timespec64>()];
const _: [(); 8] = [(); core::mem::align_of::<timespec64>()];
const _: [(); 0] = [(); core::mem::offset_of!(timespec64, tv_sec)];
const _: [(); 8] = [(); core::mem::offset_of!(timespec64, tv_nsec)];

// module-local | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct trace_array { _opaque: [u8; 0] }
unsafe impl Sync for trace_array {}

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct trace_ext_hw_fence_signal {
    pub context: u64, // offset=0
    pub seq_no: u64, // offset=8
    pub flags: u32, // offset=16
}
unsafe impl Sync for trace_ext_hw_fence_signal {}
const _: [(); 20] = [(); core::mem::size_of::<trace_ext_hw_fence_signal>()];
const _: [(); 1] = [(); core::mem::align_of::<trace_ext_hw_fence_signal>()];
const _: [(); 0] = [(); core::mem::offset_of!(trace_ext_hw_fence_signal, context)];
const _: [(); 8] = [(); core::mem::offset_of!(trace_ext_hw_fence_signal, seq_no)];
const _: [(); 16] = [(); core::mem::offset_of!(trace_ext_hw_fence_signal, flags)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct trace_preempt_done {
    pub prev_rb: u32, // offset=0
    pub next_rb: u32, // offset=4
    pub ctx_switch_cntl: u32, // offset=8
}
unsafe impl Sync for trace_preempt_done {}
const _: [(); 12] = [(); core::mem::size_of::<trace_preempt_done>()];
const _: [(); 1] = [(); core::mem::align_of::<trace_preempt_done>()];
const _: [(); 0] = [(); core::mem::offset_of!(trace_preempt_done, prev_rb)];
const _: [(); 4] = [(); core::mem::offset_of!(trace_preempt_done, next_rb)];
const _: [(); 8] = [(); core::mem::offset_of!(trace_preempt_done, ctx_switch_cntl)];

// module-local | clang sizeof=12 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct trace_preempt_trigger {
    pub cur_rb: u32, // offset=0
    pub next_rb: u32, // offset=4
    pub ctx_switch_cntl: u32, // offset=8
}
unsafe impl Sync for trace_preempt_trigger {}
const _: [(); 12] = [(); core::mem::size_of::<trace_preempt_trigger>()];
const _: [(); 1] = [(); core::mem::align_of::<trace_preempt_trigger>()];
const _: [(); 0] = [(); core::mem::offset_of!(trace_preempt_trigger, cur_rb)];
const _: [(); 4] = [(); core::mem::offset_of!(trace_preempt_trigger, next_rb)];
const _: [(); 8] = [(); core::mem::offset_of!(trace_preempt_trigger, ctx_switch_cntl)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct trace_syncobj_retire {
    pub gmu_ctxt_id: u32, // offset=0
    pub timestamp: u32, // offset=4
}
unsafe impl Sync for trace_syncobj_retire {}
const _: [(); 8] = [(); core::mem::size_of::<trace_syncobj_retire>()];
const _: [(); 1] = [(); core::mem::align_of::<trace_syncobj_retire>()];
const _: [(); 0] = [(); core::mem::offset_of!(trace_syncobj_retire, gmu_ctxt_id)];
const _: [(); 4] = [(); core::mem::offset_of!(trace_syncobj_retire, timestamp)];

// kernel-abi | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct tracepoint {
    _pad_0: [u8; 8],
    pub key: static_key_false, // offset=8
    _pad_1: [u8; 48],
}
unsafe impl Sync for tracepoint {}
const _: [(); 72] = [(); core::mem::size_of::<tracepoint>()];
const _: [(); 8] = [(); core::mem::align_of::<tracepoint>()];
const _: [(); 8] = [(); core::mem::offset_of!(tracepoint, key)];

// kernel-abi | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct va_md_entry {
    pub vaddr: u64, // offset=0
    pub owner: [u8; 32], // offset=8
    pub size: u32, // offset=40
    _pad_0: [u8; 12],
}
unsafe impl Sync for va_md_entry {}
const _: [(); 56] = [(); core::mem::size_of::<va_md_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<va_md_entry>()];
const _: [(); 0] = [(); core::mem::offset_of!(va_md_entry, vaddr)];
const _: [(); 8] = [(); core::mem::offset_of!(va_md_entry, owner)];
const _: [(); 40] = [(); core::mem::offset_of!(va_md_entry, size)];

// kernel-abi | clang sizeof=192 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct vm_area_struct {
    pub vm_start: u64, // offset=0
    pub vm_end: u64, // offset=8
    pub vm_mm: *mut mm_struct, // offset=16
    pub vm_page_prot: pgprot_t, // offset=24
    pub vm_flags: u64, // offset=32
    _pad_0: [u8; 32],
    pub vm_ops: *const vm_operations_struct, // offset=72
    pub vm_pgoff: u64, // offset=80
    pub vm_file: *mut file, // offset=88
    pub vm_private_data: *mut core::ffi::c_void, // offset=96
    _pad_1: [u8; 88],
}
unsafe impl Sync for vm_area_struct {}
const _: [(); 192] = [(); core::mem::size_of::<vm_area_struct>()];
const _: [(); 64] = [(); core::mem::align_of::<vm_area_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_area_struct, vm_start)];
const _: [(); 8] = [(); core::mem::offset_of!(vm_area_struct, vm_end)];
const _: [(); 16] = [(); core::mem::offset_of!(vm_area_struct, vm_mm)];
const _: [(); 24] = [(); core::mem::offset_of!(vm_area_struct, vm_page_prot)];
const _: [(); 32] = [(); core::mem::offset_of!(vm_area_struct, vm_flags)];
const _: [(); 72] = [(); core::mem::offset_of!(vm_area_struct, vm_ops)];
const _: [(); 80] = [(); core::mem::offset_of!(vm_area_struct, vm_pgoff)];
const _: [(); 88] = [(); core::mem::offset_of!(vm_area_struct, vm_file)];
const _: [(); 96] = [(); core::mem::offset_of!(vm_area_struct, vm_private_data)];

// kernel-abi | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vm_fault {
    pub vma: *mut vm_area_struct, // offset=0
    _pad_0: [u8; 16],
    pub address: u64, // offset=24
    _pad_1: [u8; 80],
}
unsafe impl Sync for vm_fault {}
const _: [(); 112] = [(); core::mem::size_of::<vm_fault>()];
const _: [(); 8] = [(); core::mem::align_of::<vm_fault>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_fault, vma)];
const _: [(); 24] = [(); core::mem::offset_of!(vm_fault, address)];

// kernel-abi | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct vm_operations_struct {
    pub open: Option<unsafe extern "C" fn(*mut vm_area_struct)>, // offset=0
    pub close: Option<unsafe extern "C" fn(*mut vm_area_struct)>, // offset=8
    _pad_0: [u8; 32],
    pub fault: Option<unsafe extern "C" fn(*mut vm_fault) -> u32>, // offset=48
    _pad_1: [u8; 64],
}
unsafe impl Sync for vm_operations_struct {}
const _: [(); 120] = [(); core::mem::size_of::<vm_operations_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<vm_operations_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(vm_operations_struct, open)];
const _: [(); 8] = [(); core::mem::offset_of!(vm_operations_struct, close)];
const _: [(); 48] = [(); core::mem::offset_of!(vm_operations_struct, fault)];

// kernel-abi | clang sizeof=8 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct vma_flags_t {
    _pad_0: [u8; 8],
}
unsafe impl Sync for vma_flags_t {}
const _: [(); 8] = [(); core::mem::size_of::<vma_flags_t>()];
const _: [(); 8] = [(); core::mem::align_of::<vma_flags_t>()];

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_entry {
    _pad_0: [u8; 40],
}
unsafe impl Sync for wait_queue_entry {}
const _: [(); 40] = [(); core::mem::size_of::<wait_queue_entry>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_entry>()];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct wait_queue_head {
    _pad_0: [u8; 24],
}
unsafe impl Sync for wait_queue_head {}
const _: [(); 24] = [(); core::mem::size_of::<wait_queue_head>()];
const _: [(); 8] = [(); core::mem::align_of::<wait_queue_head>()];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct work_struct {
    pub data: atomic64_t, // offset=0
    pub entry: list_head, // offset=8
    pub func: Option<unsafe extern "C" fn(*mut work_struct)>, // offset=24
}
unsafe impl Sync for work_struct {}
const _: [(); 32] = [(); core::mem::size_of::<work_struct>()];
const _: [(); 8] = [(); core::mem::align_of::<work_struct>()];
const _: [(); 0] = [(); core::mem::offset_of!(work_struct, data)];
const _: [(); 8] = [(); core::mem::offset_of!(work_struct, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(work_struct, func)];

// kernel-abi | clang sizeof=-1 align=-1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct workqueue_struct { _opaque: [u8; 0] }
unsafe impl Sync for workqueue_struct {}

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct xstats {
    pub ram_time: u64, // offset=0
    pub ram_wait: u64, // offset=8
    pub buslevel: i32, // offset=16
    _pad_0: [u8; 4],
    pub gpu_minfreq: u64, // offset=24
}
unsafe impl Sync for xstats {}
const _: [(); 32] = [(); core::mem::size_of::<xstats>()];
const _: [(); 8] = [(); core::mem::align_of::<xstats>()];
const _: [(); 0] = [(); core::mem::offset_of!(xstats, ram_time)];
const _: [(); 8] = [(); core::mem::offset_of!(xstats, ram_wait)];
const _: [(); 16] = [(); core::mem::offset_of!(xstats, buslevel)];
const _: [(); 24] = [(); core::mem::offset_of!(xstats, gpu_minfreq)];

pub type reg_read_fill_t = Option<unsafe extern "C" fn(*mut kgsl_device, i32, *mut u32, i32)>;
pub type reg_read_init_t = Option<unsafe extern "C" fn(*mut kgsl_device)>;
