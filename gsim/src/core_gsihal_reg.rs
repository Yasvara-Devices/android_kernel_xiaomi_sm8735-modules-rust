// ===========================================================================
// LAYER 1: Module Core Logic — gsihal_reg
// Source: qcom/opensource/dataipa/drivers/platform/msm/gsi/gsihal/gsihal_reg.c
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
    pub static mut gsireg_name_to_str: [*const u8; 150] = unsafe { { let mut __init: [*const u8; 150] = core::mem::zeroed();
__init[0] = ((b"GSI_EE_n_CNTXT_TYPE_IRQ_MSK\0".as_ptr()) as *const u8);
__init[1] = ((b"GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_MSK\0".as_ptr()) as *const u8);
__init[2] = ((b"GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_MSK\0".as_ptr()) as *const u8);
__init[3] = ((b"GSI_EE_n_CNTXT_SRC_IEOB_IRQ_MSK\0".as_ptr()) as *const u8);
__init[4] = ((b"GSI_EE_n_CNTXT_GLOB_IRQ_EN\0".as_ptr()) as *const u8);
__init[5] = ((b"GSI_EE_n_CNTXT_GSI_IRQ_EN\0".as_ptr()) as *const u8);
__init[6] = ((b"GSI_EE_n_CNTXT_TYPE_IRQ\0".as_ptr()) as *const u8);
__init[7] = ((b"GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ\0".as_ptr()) as *const u8);
__init[8] = ((b"GSI_EE_n_GSI_CH_k_CNTXT_0\0".as_ptr()) as *const u8);
__init[9] = ((b"GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_CLR\0".as_ptr()) as *const u8);
__init[10] = ((b"GSI_EE_n_CNTXT_SRC_EV_CH_IRQ\0".as_ptr()) as *const u8);
__init[11] = ((b"GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_CLR\0".as_ptr()) as *const u8);
__init[12] = ((b"GSI_EE_n_EV_CH_k_CNTXT_0\0".as_ptr()) as *const u8);
__init[13] = ((b"GSI_EE_n_CNTXT_GLOB_IRQ_STTS\0".as_ptr()) as *const u8);
__init[14] = ((b"GSI_EE_n_ERROR_LOG\0".as_ptr()) as *const u8);
__init[15] = ((b"GSI_EE_n_ERROR_LOG_CLR\0".as_ptr()) as *const u8);
__init[16] = ((b"GSI_EE_n_CNTXT_GLOB_IRQ_CLR\0".as_ptr()) as *const u8);
__init[17] = ((b"GSI_EE_n_EV_CH_k_DOORBELL_0\0".as_ptr()) as *const u8);
__init[18] = ((b"GSI_EE_n_GSI_CH_k_DOORBELL_0\0".as_ptr()) as *const u8);
__init[19] = ((b"GSI_EE_n_CNTXT_SRC_IEOB_IRQ\0".as_ptr()) as *const u8);
__init[20] = ((b"GSI_EE_n_CNTXT_SRC_IEOB_IRQ_CLR\0".as_ptr()) as *const u8);
__init[21] = ((b"GSI_INTER_EE_n_SRC_GSI_CH_IRQ\0".as_ptr()) as *const u8);
__init[22] = ((b"GSI_INTER_EE_n_SRC_GSI_CH_IRQ_CLR\0".as_ptr()) as *const u8);
__init[23] = ((b"GSI_INTER_EE_n_SRC_EV_CH_IRQ\0".as_ptr()) as *const u8);
__init[24] = ((b"GSI_INTER_EE_n_SRC_EV_CH_IRQ_CLR\0".as_ptr()) as *const u8);
__init[25] = ((b"GSI_EE_n_CNTXT_GSI_IRQ_STTS\0".as_ptr()) as *const u8);
__init[26] = ((b"GSI_EE_n_CNTXT_GSI_IRQ_CLR\0".as_ptr()) as *const u8);
__init[27] = ((b"GSI_EE_n_GSI_HW_PARAM\0".as_ptr()) as *const u8);
__init[28] = ((b"GSI_EE_n_GSI_HW_PARAM_0\0".as_ptr()) as *const u8);
__init[29] = ((b"GSI_EE_n_GSI_HW_PARAM_2\0".as_ptr()) as *const u8);
__init[30] = ((b"GSI_EE_n_GSI_HW_PARAM_4\0".as_ptr()) as *const u8);
__init[31] = ((b"GSI_EE_n_GSI_SW_VERSION\0".as_ptr()) as *const u8);
__init[32] = ((b"GSI_EE_n_CNTXT_INTSET\0".as_ptr()) as *const u8);
__init[33] = ((b"GSI_EE_n_CNTXT_MSI_BASE_LSB\0".as_ptr()) as *const u8);
__init[34] = ((b"GSI_EE_n_CNTXT_MSI_BASE_MSB\0".as_ptr()) as *const u8);
__init[35] = ((b"GSI_EE_n_GSI_STATUS\0".as_ptr()) as *const u8);
__init[36] = ((b"GSI_EE_n_CNTXT_SCRATCH_0\0".as_ptr()) as *const u8);
__init[37] = ((b"GSI_EE_n_EV_CH_k_CNTXT_1\0".as_ptr()) as *const u8);
__init[38] = ((b"GSI_EE_n_EV_CH_k_CNTXT_2\0".as_ptr()) as *const u8);
__init[39] = ((b"GSI_EE_n_EV_CH_k_CNTXT_3\0".as_ptr()) as *const u8);
__init[40] = ((b"GSI_EE_n_EV_CH_k_CNTXT_8\0".as_ptr()) as *const u8);
__init[41] = ((b"GSI_EE_n_EV_CH_k_CNTXT_9\0".as_ptr()) as *const u8);
__init[42] = ((b"GSI_EE_n_EV_CH_k_CNTXT_10\0".as_ptr()) as *const u8);
__init[43] = ((b"GSI_EE_n_EV_CH_k_CNTXT_11\0".as_ptr()) as *const u8);
__init[44] = ((b"GSI_EE_n_EV_CH_k_CNTXT_12\0".as_ptr()) as *const u8);
__init[45] = ((b"GSI_EE_n_EV_CH_k_CNTXT_13\0".as_ptr()) as *const u8);
__init[46] = ((b"GSI_EE_n_EV_CH_k_DOORBELL_1\0".as_ptr()) as *const u8);
__init[47] = ((b"GSI_EE_n_EV_CH_CMD\0".as_ptr()) as *const u8);
__init[48] = ((b"GSI_EE_n_EV_CH_k_SCRATCH_0\0".as_ptr()) as *const u8);
__init[49] = ((b"GSI_EE_n_EV_CH_k_SCRATCH_1\0".as_ptr()) as *const u8);
__init[50] = ((b"GSI_EE_n_GSI_CH_k_DOORBELL_1\0".as_ptr()) as *const u8);
__init[51] = ((b"GSI_EE_n_GSI_CH_k_QOS\0".as_ptr()) as *const u8);
__init[52] = ((b"GSI_EE_n_GSI_CH_k_CNTXT_1\0".as_ptr()) as *const u8);
__init[53] = ((b"GSI_EE_n_GSI_CH_k_CNTXT_2\0".as_ptr()) as *const u8);
__init[54] = ((b"GSI_EE_n_GSI_CH_k_CNTXT_3\0".as_ptr()) as *const u8);
__init[55] = ((b"GSI_EE_n_GSI_CH_CMD\0".as_ptr()) as *const u8);
__init[56] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_0\0".as_ptr()) as *const u8);
__init[57] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_1\0".as_ptr()) as *const u8);
__init[58] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_2\0".as_ptr()) as *const u8);
__init[59] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_3\0".as_ptr()) as *const u8);
__init[60] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_4\0".as_ptr()) as *const u8);
__init[61] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_5\0".as_ptr()) as *const u8);
__init[62] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_6\0".as_ptr()) as *const u8);
__init[63] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_7\0".as_ptr()) as *const u8);
__init[64] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_8\0".as_ptr()) as *const u8);
__init[65] = ((b"GSI_EE_n_GSI_CH_k_SCRATCH_9\0".as_ptr()) as *const u8);
__init[66] = ((b"GSI_EE_n_GSI_CH_k_CNTXT_4\0".as_ptr()) as *const u8);
__init[67] = ((b"GSI_EE_n_GSI_CH_k_CNTXT_5\0".as_ptr()) as *const u8);
__init[68] = ((b"GSI_EE_n_GSI_CH_k_CNTXT_6\0".as_ptr()) as *const u8);
__init[69] = ((b"GSI_EE_n_GSI_CH_k_CNTXT_7\0".as_ptr()) as *const u8);
__init[70] = ((b"GSI_EE_n_GSI_CH_k_CNTXT_8\0".as_ptr()) as *const u8);
__init[71] = ((b"GSI_EE_n_EV_CH_k_CNTXT_4\0".as_ptr()) as *const u8);
__init[72] = ((b"GSI_EE_n_EV_CH_k_CNTXT_5\0".as_ptr()) as *const u8);
__init[73] = ((b"GSI_EE_n_EV_CH_k_CNTXT_6\0".as_ptr()) as *const u8);
__init[74] = ((b"GSI_EE_n_EV_CH_k_CNTXT_7\0".as_ptr()) as *const u8);
__init[75] = ((b"GSI_GSI_IRAM_PTR_CH_CMD\0".as_ptr()) as *const u8);
__init[76] = ((b"GSI_GSI_IRAM_PTR_CH_DB\0".as_ptr()) as *const u8);
__init[77] = ((b"GSI_GSI_IRAM_PTR_CH_DIS_COMP\0".as_ptr()) as *const u8);
__init[78] = ((b"GSI_GSI_IRAM_PTR_CH_EMPTY\0".as_ptr()) as *const u8);
__init[79] = ((b"GSI_GSI_IRAM_PTR_EE_GENERIC_CMD\0".as_ptr()) as *const u8);
__init[80] = ((b"GSI_GSI_IRAM_PTR_EVENT_GEN_COMP\0".as_ptr()) as *const u8);
__init[81] = ((b"GSI_GSI_IRAM_PTR_INT_MOD_STOPPED\0".as_ptr()) as *const u8);
__init[82] = ((b"GSI_GSI_IRAM_PTR_PERIPH_IF_TLV_IN_0\0".as_ptr()) as *const u8);
__init[83] = ((b"GSI_GSI_IRAM_PTR_PERIPH_IF_TLV_IN_2\0".as_ptr()) as *const u8);
__init[84] = ((b"GSI_GSI_IRAM_PTR_PERIPH_IF_TLV_IN_1\0".as_ptr()) as *const u8);
__init[85] = ((b"GSI_GSI_IRAM_PTR_NEW_RE\0".as_ptr()) as *const u8);
__init[86] = ((b"GSI_GSI_IRAM_PTR_READ_ENG_COMP\0".as_ptr()) as *const u8);
__init[87] = ((b"GSI_GSI_IRAM_PTR_TIMER_EXPIRED\0".as_ptr()) as *const u8);
__init[88] = ((b"GSI_GSI_IRAM_PTR_EV_DB\0".as_ptr()) as *const u8);
__init[89] = ((b"GSI_GSI_IRAM_PTR_UC_GP_INT\0".as_ptr()) as *const u8);
__init[90] = ((b"GSI_GSI_IRAM_PTR_WRITE_ENG_COMP\0".as_ptr()) as *const u8);
__init[91] = ((b"GSI_GSI_IRAM_PTR_TLV_CH_NOT_FULL\0".as_ptr()) as *const u8);
__init[92] = ((b"GSI_IC_DISABLE_CHNL_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[93] = ((b"GSI_IC_DISABLE_CHNL_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[94] = ((b"GSI_IC_GEN_EVNT_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[95] = ((b"GSI_IC_GEN_EVNT_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[96] = ((b"GSI_IC_GEN_INT_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[97] = ((b"GSI_IC_GEN_INT_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[98] = ((b"GSI_IC_STOP_INT_MOD_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[99] = ((b"GSI_IC_STOP_INT_MOD_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[100] = ((b"GSI_IC_PROCESS_DESC_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[101] = ((b"GSI_IC_PROCESS_DESC_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[102] = ((b"GSI_IC_TLV_STOP_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[103] = ((b"GSI_IC_TLV_STOP_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[104] = ((b"GSI_IC_TLV_RESET_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[105] = ((b"GSI_IC_TLV_RESET_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[106] = ((b"GSI_IC_RGSTR_TIMER_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[107] = ((b"GSI_IC_RGSTR_TIMER_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[108] = ((b"GSI_IC_READ_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[109] = ((b"GSI_IC_READ_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[110] = ((b"GSI_IC_WRITE_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[111] = ((b"GSI_IC_WRITE_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[112] = ((b"GSI_IC_UCONTROLLER_GPR_BCK_PRS_LSB\0".as_ptr()) as *const u8);
__init[113] = ((b"GSI_IC_UCONTROLLER_GPR_BCK_PRS_MSB\0".as_ptr()) as *const u8);
__init[114] = ((b"GSI_GSI_PERIPH_BASE_ADDR_MSB\0".as_ptr()) as *const u8);
__init[115] = ((b"GSI_GSI_PERIPH_BASE_ADDR_LSB\0".as_ptr()) as *const u8);
__init[116] = ((b"GSI_GSI_MCS_CFG\0".as_ptr()) as *const u8);
__init[117] = ((b"GSI_GSI_CFG\0".as_ptr()) as *const u8);
__init[118] = ((b"GSI_EE_n_GSI_EE_GENERIC_CMD\0".as_ptr()) as *const u8);
__init[119] = ((b"GSI_MAP_EE_n_CH_k_VP_TABLE\0".as_ptr()) as *const u8);
__init[120] = ((b"GSI_EE_n_GSI_CH_k_RE_FETCH_READ_PTR\0".as_ptr()) as *const u8);
__init[121] = ((b"GSI_EE_n_GSI_CH_k_RE_FETCH_WRITE_PTR\0".as_ptr()) as *const u8);
__init[122] = ((b"GSI_GSI_INST_RAM_n\0".as_ptr()) as *const u8);
__init[123] = ((b"GSI_GSI_IRAM_PTR_MSI_DB\0".as_ptr()) as *const u8);
__init[124] = ((b"GSI_GSI_IRAM_PTR_INT_NOTIFY_MCS\0".as_ptr()) as *const u8);
__init[125] = ((b"GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_k\0".as_ptr()) as *const u8);
__init[126] = ((b"GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_k\0".as_ptr()) as *const u8);
__init[127] = ((b"GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_MSK_k\0".as_ptr()) as *const u8);
__init[128] = ((b"GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_MSK_k\0".as_ptr()) as *const u8);
__init[129] = ((b"GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_CLR_k\0".as_ptr()) as *const u8);
__init[130] = ((b"GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_CLR_k\0".as_ptr()) as *const u8);
__init[131] = ((b"GSI_EE_n_CNTXT_SRC_IEOB_IRQ_k\0".as_ptr()) as *const u8);
__init[132] = ((b"GSI_EE_n_CNTXT_SRC_IEOB_IRQ_MSK_k\0".as_ptr()) as *const u8);
__init[133] = ((b"GSI_EE_n_CNTXT_SRC_IEOB_IRQ_CLR_k\0".as_ptr()) as *const u8);
__init[134] = ((b"GSI_INTER_EE_n_SRC_GSI_CH_IRQ_k\0".as_ptr()) as *const u8);
__init[135] = ((b"GSI_INTER_EE_n_SRC_GSI_CH_IRQ_CLR_k\0".as_ptr()) as *const u8);
__init[136] = ((b"GSI_INTER_EE_n_SRC_EV_CH_IRQ_k\0".as_ptr()) as *const u8);
__init[137] = ((b"GSI_INTER_EE_n_SRC_EV_CH_IRQ_CLR_k\0".as_ptr()) as *const u8);
__init[138] = ((b"GSI_GSI_SHRAM_n\0".as_ptr()) as *const u8);
__init[139] = ((b"GSI_GSI_MCS_PROFILING_BP_CNT_LSB\0".as_ptr()) as *const u8);
__init[140] = ((b"GSI_GSI_MCS_PROFILING_BP_CNT_MSB\0".as_ptr()) as *const u8);
__init[141] = ((b"GSI_GSI_MCS_PROFILING_BP_AND_PENDING_CNT_LSB\0".as_ptr()) as *const u8);
__init[142] = ((b"GSI_GSI_MCS_PROFILING_BP_AND_PENDING_CNT_MSB\0".as_ptr()) as *const u8);
__init[143] = ((b"GSI_GSI_MCS_PROFILING_MCS_BUSY_CNT_LSB\0".as_ptr()) as *const u8);
__init[144] = ((b"GSI_GSI_MCS_PROFILING_MCS_BUSY_CNT_MSB\0".as_ptr()) as *const u8);
__init[145] = ((b"GSI_GSI_MCS_PROFILING_MCS_IDLE_CNT_LSB\0".as_ptr()) as *const u8);
__init[146] = ((b"GSI_GSI_MCS_PROFILING_MCS_IDLE_CNT_MSB\0".as_ptr()) as *const u8);
__init[147] = ((b"GSI_EE_n_CH_k_CH_ALMST_EMPTY_THRSHOLD\0".as_ptr()) as *const u8);
__init[148] = ((b"GSI_EE_n_GSI_DEBUG_PC_FOR_DEBUG\0".as_ptr()) as *const u8);
__init[149] = ((b"GSI_EE_n_GSI_DEBUG_BUSY_REG\0".as_ptr()) as *const u8);
__init } };
    pub static mut gsihal_reg_objs: [[gsihal_reg_obj; 150]; 14] = unsafe { { let mut __init: [[gsihal_reg_obj; 150]; 14] = core::mem::zeroed();
__init[1][0].construct = Some(gsireg_construct_dummy);
__init[1][0].parse = Some(gsireg_parse_dummy);
__init[1][0].offset = (((127112 as i32)) as u32);
__init[1][0].n_ofst = (((16384 as i32)) as u32);
__init[1][0].k_ofst = (0 as u32);
__init[1][1].construct = Some(gsireg_construct_dummy);
__init[1][1].parse = Some(gsireg_parse_dummy);
__init[1][1].offset = (((127128 as i32)) as u32);
__init[1][1].n_ofst = (((16384 as i32)) as u32);
__init[1][1].k_ofst = (0 as u32);
__init[1][2].construct = Some(gsireg_construct_dummy);
__init[1][2].parse = Some(gsireg_parse_dummy);
__init[1][2].offset = (((127132 as i32)) as u32);
__init[1][2].n_ofst = (((16384 as i32)) as u32);
__init[1][2].k_ofst = (0 as u32);
__init[1][3].construct = Some(gsireg_construct_dummy);
__init[1][3].parse = Some(gsireg_parse_dummy);
__init[1][3].offset = (((127160 as i32)) as u32);
__init[1][3].n_ofst = (((16384 as i32)) as u32);
__init[1][3].k_ofst = (0 as u32);
__init[1][4].construct = Some(gsireg_construct_dummy);
__init[1][4].parse = Some(gsireg_parse_dummy);
__init[1][4].offset = (((127240 as i32)) as u32);
__init[1][4].n_ofst = (((16384 as i32)) as u32);
__init[1][4].k_ofst = (0 as u32);
__init[1][5].construct = Some(gsireg_construct_cntxt_gsi_irq_en);
__init[1][5].parse = Some(gsireg_parse_dummy);
__init[1][5].offset = (((127264 as i32)) as u32);
__init[1][5].n_ofst = (((16384 as i32)) as u32);
__init[1][5].k_ofst = (0 as u32);
__init[1][6].construct = Some(gsireg_construct_dummy);
__init[1][6].parse = Some(gsireg_parse_ctx_type_irq);
__init[1][6].offset = (((127104 as i32)) as u32);
__init[1][6].n_ofst = (((16384 as i32)) as u32);
__init[1][6].k_ofst = (0 as u32);
__init[1][7].construct = Some(gsireg_construct_dummy);
__init[1][7].parse = Some(gsireg_parse_dummy);
__init[1][7].offset = (((127120 as i32)) as u32);
__init[1][7].n_ofst = (((16384 as i32)) as u32);
__init[1][7].k_ofst = (0 as u32);
__init[1][8].construct = Some(gsireg_construct_ch_k_cntxt_0);
__init[1][8].parse = Some(gsireg_parse_ch_k_cntxt_0);
__init[1][8].offset = (((114688 as i32)) as u32);
__init[1][8].n_ofst = (((16384 as i32)) as u32);
__init[1][8].k_ofst = (((128 as i32)) as u32);
__init[1][9].construct = Some(gsireg_construct_dummy);
__init[1][9].parse = Some(gsireg_parse_dummy);
__init[1][9].offset = (((127136 as i32)) as u32);
__init[1][9].n_ofst = (((16384 as i32)) as u32);
__init[1][9].k_ofst = (0 as u32);
__init[1][10].construct = Some(gsireg_construct_dummy);
__init[1][10].parse = Some(gsireg_parse_dummy);
__init[1][10].offset = (((127124 as i32)) as u32);
__init[1][10].n_ofst = (((16384 as i32)) as u32);
__init[1][10].k_ofst = (0 as u32);
__init[1][11].construct = Some(gsireg_construct_dummy);
__init[1][11].parse = Some(gsireg_parse_dummy);
__init[1][11].offset = (((127140 as i32)) as u32);
__init[1][11].n_ofst = (((16384 as i32)) as u32);
__init[1][11].k_ofst = (0 as u32);
__init[1][12].construct = Some(gsireg_construct_ev_ch_k_cntxt_0);
__init[1][12].parse = Some(gsireg_parse_ev_ch_k_cntxt_0);
__init[1][12].offset = (((118784 as i32)) as u32);
__init[1][12].n_ofst = (((16384 as i32)) as u32);
__init[1][12].k_ofst = (((128 as i32)) as u32);
__init[1][13].construct = Some(gsireg_construct_dummy);
__init[1][13].parse = Some(gsireg_parse_cntxt_glob_irq_stts);
__init[1][13].offset = (((127232 as i32)) as u32);
__init[1][13].n_ofst = (((16384 as i32)) as u32);
__init[1][13].k_ofst = (0 as u32);
__init[1][14].construct = Some(gsireg_construct_dummy);
__init[1][14].parse = Some(gsireg_parse_dummy);
__init[1][14].offset = (((127488 as i32)) as u32);
__init[1][14].n_ofst = (((16384 as i32)) as u32);
__init[1][14].k_ofst = (0 as u32);
__init[1][15].construct = Some(gsireg_construct_dummy);
__init[1][15].parse = Some(gsireg_parse_dummy);
__init[1][15].offset = (((127504 as i32)) as u32);
__init[1][15].n_ofst = (((16384 as i32)) as u32);
__init[1][15].k_ofst = (0 as u32);
__init[1][16].construct = Some(gsireg_construct_dummy);
__init[1][16].parse = Some(gsireg_parse_dummy);
__init[1][16].offset = (((127248 as i32)) as u32);
__init[1][16].n_ofst = (((16384 as i32)) as u32);
__init[1][16].k_ofst = (0 as u32);
__init[1][17].construct = Some(gsireg_construct_dummy);
__init[1][17].parse = Some(gsireg_parse_dummy);
__init[1][17].offset = (((123136 as i32)) as u32);
__init[1][17].n_ofst = (((16384 as i32)) as u32);
__init[1][17].k_ofst = (((8 as i32)) as u32);
__init[1][18].construct = Some(gsireg_construct_dummy);
__init[1][18].parse = Some(gsireg_parse_dummy);
__init[1][18].offset = (((122880 as i32)) as u32);
__init[1][18].n_ofst = (((16384 as i32)) as u32);
__init[1][18].k_ofst = (((8 as i32)) as u32);
__init[1][19].construct = Some(gsireg_construct_dummy);
__init[1][19].parse = Some(gsireg_parse_dummy);
__init[1][19].offset = (((127152 as i32)) as u32);
__init[1][19].n_ofst = (((16384 as i32)) as u32);
__init[1][19].k_ofst = (0 as u32);
__init[1][20].construct = Some(gsireg_construct_dummy);
__init[1][20].parse = Some(gsireg_parse_dummy);
__init[1][20].offset = (((127168 as i32)) as u32);
__init[1][20].n_ofst = (((16384 as i32)) as u32);
__init[1][20].k_ofst = (0 as u32);
__init[1][21].construct = Some(gsireg_construct_dummy);
__init[1][21].parse = Some(gsireg_parse_dummy);
__init[1][21].offset = (((49176 as i32)) as u32);
__init[1][21].n_ofst = (((4096 as i32)) as u32);
__init[1][21].k_ofst = (0 as u32);
__init[1][22].construct = Some(gsireg_construct_dummy);
__init[1][22].parse = Some(gsireg_parse_dummy);
__init[1][22].offset = (((49192 as i32)) as u32);
__init[1][22].n_ofst = (((4096 as i32)) as u32);
__init[1][22].k_ofst = (0 as u32);
__init[1][23].construct = Some(gsireg_construct_dummy);
__init[1][23].parse = Some(gsireg_parse_dummy);
__init[1][23].offset = (((49180 as i32)) as u32);
__init[1][23].n_ofst = (((4096 as i32)) as u32);
__init[1][23].k_ofst = (0 as u32);
__init[1][24].construct = Some(gsireg_construct_dummy);
__init[1][24].parse = Some(gsireg_parse_dummy);
__init[1][24].offset = (((49196 as i32)) as u32);
__init[1][24].n_ofst = (((4096 as i32)) as u32);
__init[1][24].k_ofst = (0 as u32);
__init[1][25].construct = Some(gsireg_construct_dummy);
__init[1][25].parse = Some(gsireg_parse_cntxt_gsi_irq_stts);
__init[1][25].offset = (((127256 as i32)) as u32);
__init[1][25].n_ofst = (((16384 as i32)) as u32);
__init[1][25].k_ofst = (0 as u32);
__init[1][26].construct = Some(gsireg_construct_dummy);
__init[1][26].parse = Some(gsireg_parse_dummy);
__init[1][26].offset = (((127272 as i32)) as u32);
__init[1][26].n_ofst = (((16384 as i32)) as u32);
__init[1][26].k_ofst = (0 as u32);
__init[1][27].construct = Some(gsireg_construct_dummy);
__init[1][27].parse = Some(gsireg_parse_hw_param);
__init[1][27].offset = (((127040 as i32)) as u32);
__init[1][27].n_ofst = (((16384 as i32)) as u32);
__init[1][27].k_ofst = (0 as u32);
__init[1][31].construct = Some(gsireg_construct_dummy);
__init[1][31].parse = Some(gsireg_parse_dummy);
__init[1][31].offset = (((127044 as i32)) as u32);
__init[1][31].n_ofst = (((16384 as i32)) as u32);
__init[1][31].k_ofst = (0 as u32);
__init[1][32].construct = Some(gsireg_construct_dummy);
__init[1][32].parse = Some(gsireg_parse_dummy);
__init[1][32].offset = (((127360 as i32)) as u32);
__init[1][32].n_ofst = (((16384 as i32)) as u32);
__init[1][32].k_ofst = (0 as u32);
__init[1][33].construct = Some(gsireg_construct_dummy);
__init[1][33].parse = Some(gsireg_parse_dummy);
__init[1][33].offset = (((127368 as i32)) as u32);
__init[1][33].n_ofst = (((16384 as i32)) as u32);
__init[1][33].k_ofst = (0 as u32);
__init[1][34].construct = Some(gsireg_construct_dummy);
__init[1][34].parse = Some(gsireg_parse_dummy);
__init[1][34].offset = (((127372 as i32)) as u32);
__init[1][34].n_ofst = (((16384 as i32)) as u32);
__init[1][34].k_ofst = (0 as u32);
__init[1][35].construct = Some(gsireg_construct_dummy);
__init[1][35].parse = Some(gsireg_parse_gsi_status);
__init[1][35].offset = (((126976 as i32)) as u32);
__init[1][35].n_ofst = (((16384 as i32)) as u32);
__init[1][35].k_ofst = (0 as u32);
__init[1][36].construct = Some(gsireg_construct_dummy);
__init[1][36].parse = Some(gsireg_parse_dummy);
__init[1][36].offset = (((128000 as i32)) as u32);
__init[1][36].n_ofst = (((16384 as i32)) as u32);
__init[1][36].k_ofst = (0 as u32);
__init[1][37].construct = Some(gsireg_construct_ev_ch_k_cntxt_1);
__init[1][37].parse = Some(gsireg_parse_dummy);
__init[1][37].offset = (((118788 as i32)) as u32);
__init[1][37].n_ofst = (((16384 as i32)) as u32);
__init[1][37].k_ofst = (((128 as i32)) as u32);
__init[1][38].construct = Some(gsireg_construct_ev_ch_k_cntxt_2);
__init[1][38].parse = Some(gsireg_parse_dummy);
__init[1][38].offset = (((118792 as i32)) as u32);
__init[1][38].n_ofst = (((16384 as i32)) as u32);
__init[1][38].k_ofst = (((128 as i32)) as u32);
__init[1][39].construct = Some(gsireg_construct_ev_ch_k_cntxt_3);
__init[1][39].parse = Some(gsireg_parse_dummy);
__init[1][39].offset = (((118796 as i32)) as u32);
__init[1][39].n_ofst = (((16384 as i32)) as u32);
__init[1][39].k_ofst = (((128 as i32)) as u32);
__init[1][40].construct = Some(gsireg_construct_ev_ch_k_cntxt_8);
__init[1][40].parse = Some(gsireg_parse_dummy);
__init[1][40].offset = (((118816 as i32)) as u32);
__init[1][40].n_ofst = (((16384 as i32)) as u32);
__init[1][40].k_ofst = (((128 as i32)) as u32);
__init[1][41].construct = Some(gsireg_construct_ev_ch_k_cntxt_9);
__init[1][41].parse = Some(gsireg_parse_dummy);
__init[1][41].offset = (((118820 as i32)) as u32);
__init[1][41].n_ofst = (((16384 as i32)) as u32);
__init[1][41].k_ofst = (((128 as i32)) as u32);
__init[1][42].construct = Some(gsireg_construct_ev_ch_k_cntxt_10);
__init[1][42].parse = Some(gsireg_parse_dummy);
__init[1][42].offset = (((118824 as i32)) as u32);
__init[1][42].n_ofst = (((16384 as i32)) as u32);
__init[1][42].k_ofst = (((128 as i32)) as u32);
__init[1][43].construct = Some(gsireg_construct_ev_ch_k_cntxt_11);
__init[1][43].parse = Some(gsireg_parse_dummy);
__init[1][43].offset = (((118828 as i32)) as u32);
__init[1][43].n_ofst = (((16384 as i32)) as u32);
__init[1][43].k_ofst = (((128 as i32)) as u32);
__init[1][44].construct = Some(gsireg_construct_ev_ch_k_cntxt_12);
__init[1][44].parse = Some(gsireg_parse_dummy);
__init[1][44].offset = (((118832 as i32)) as u32);
__init[1][44].n_ofst = (((16384 as i32)) as u32);
__init[1][44].k_ofst = (((128 as i32)) as u32);
__init[1][45].construct = Some(gsireg_construct_ev_ch_k_cntxt_13);
__init[1][45].parse = Some(gsireg_parse_dummy);
__init[1][45].offset = (((118836 as i32)) as u32);
__init[1][45].n_ofst = (((16384 as i32)) as u32);
__init[1][45].k_ofst = (((128 as i32)) as u32);
__init[1][46].construct = Some(gsireg_construct_ev_ch_k_doorbell_1);
__init[1][46].parse = Some(gsireg_parse_dummy);
__init[1][46].offset = (((123140 as i32)) as u32);
__init[1][46].n_ofst = (((16384 as i32)) as u32);
__init[1][46].k_ofst = (((8 as i32)) as u32);
__init[1][47].construct = Some(gsireg_construct_ee_n_ev_ch_cmd);
__init[1][47].parse = Some(gsireg_parse_dummy);
__init[1][47].offset = (((126992 as i32)) as u32);
__init[1][47].n_ofst = (((16384 as i32)) as u32);
__init[1][47].k_ofst = (0 as u32);
__init[1][48].construct = Some(gsireg_construct_dummy);
__init[1][48].parse = Some(gsireg_parse_dummy);
__init[1][48].offset = (((118856 as i32)) as u32);
__init[1][48].n_ofst = (((16384 as i32)) as u32);
__init[1][48].k_ofst = (((128 as i32)) as u32);
__init[1][49].construct = Some(gsireg_construct_dummy);
__init[1][49].parse = Some(gsireg_parse_dummy);
__init[1][49].offset = (((118860 as i32)) as u32);
__init[1][49].n_ofst = (((16384 as i32)) as u32);
__init[1][49].k_ofst = (((128 as i32)) as u32);
__init[1][50].construct = Some(gsireg_construct_dummy);
__init[1][50].parse = Some(gsireg_parse_dummy);
__init[1][50].offset = (((122884 as i32)) as u32);
__init[1][50].n_ofst = (((16384 as i32)) as u32);
__init[1][50].k_ofst = (((8 as i32)) as u32);
__init[1][51].construct = Some(gsireg_construct_ee_n_gsi_ch_k_qos);
__init[1][51].parse = Some(gsireg_parse_dummy);
__init[1][51].offset = (((114780 as i32)) as u32);
__init[1][51].n_ofst = (((16384 as i32)) as u32);
__init[1][51].k_ofst = (((128 as i32)) as u32);
__init[1][52].construct = Some(gsireg_construct_ch_k_cntxt_1);
__init[1][52].parse = Some(gsireg_parse_dummy);
__init[1][52].offset = (((114692 as i32)) as u32);
__init[1][52].n_ofst = (((16384 as i32)) as u32);
__init[1][52].k_ofst = (((128 as i32)) as u32);
__init[1][53].construct = Some(gsireg_construct_dummy);
__init[1][53].parse = Some(gsireg_parse_dummy);
__init[1][53].offset = (((114696 as i32)) as u32);
__init[1][53].n_ofst = (((16384 as i32)) as u32);
__init[1][53].k_ofst = (((128 as i32)) as u32);
__init[1][54].construct = Some(gsireg_construct_dummy);
__init[1][54].parse = Some(gsireg_parse_dummy);
__init[1][54].offset = (((114700 as i32)) as u32);
__init[1][54].n_ofst = (((16384 as i32)) as u32);
__init[1][54].k_ofst = (((128 as i32)) as u32);
__init[1][55].construct = Some(gsireg_construct_ee_n_gsi_ch_cmd);
__init[1][55].parse = Some(gsireg_parse_dummy);
__init[1][55].offset = (((126984 as i32)) as u32);
__init[1][55].n_ofst = (((16384 as i32)) as u32);
__init[1][55].k_ofst = (0 as u32);
__init[1][56].construct = Some(gsireg_construct_dummy);
__init[1][56].parse = Some(gsireg_parse_dummy);
__init[1][56].offset = (((114784 as i32)) as u32);
__init[1][56].n_ofst = (((16384 as i32)) as u32);
__init[1][56].k_ofst = (((128 as i32)) as u32);
__init[1][57].construct = Some(gsireg_construct_dummy);
__init[1][57].parse = Some(gsireg_parse_dummy);
__init[1][57].offset = (((114788 as i32)) as u32);
__init[1][57].n_ofst = (((16384 as i32)) as u32);
__init[1][57].k_ofst = (((128 as i32)) as u32);
__init[1][58].construct = Some(gsireg_construct_dummy);
__init[1][58].parse = Some(gsireg_parse_dummy);
__init[1][58].offset = (((114792 as i32)) as u32);
__init[1][58].n_ofst = (((16384 as i32)) as u32);
__init[1][58].k_ofst = (((128 as i32)) as u32);
__init[1][59].construct = Some(gsireg_construct_dummy);
__init[1][59].parse = Some(gsireg_parse_dummy);
__init[1][59].offset = (((114796 as i32)) as u32);
__init[1][59].n_ofst = (((16384 as i32)) as u32);
__init[1][59].k_ofst = (((128 as i32)) as u32);
__init[1][66].construct = Some(gsireg_construct_dummy);
__init[1][66].parse = Some(gsireg_parse_dummy);
__init[1][66].offset = (((114704 as i32)) as u32);
__init[1][66].n_ofst = (((16384 as i32)) as u32);
__init[1][66].k_ofst = (((128 as i32)) as u32);
__init[1][67].construct = Some(gsireg_construct_dummy);
__init[1][67].parse = Some(gsireg_parse_dummy);
__init[1][67].offset = (((114708 as i32)) as u32);
__init[1][67].n_ofst = (((16384 as i32)) as u32);
__init[1][67].k_ofst = (((128 as i32)) as u32);
__init[1][68].construct = Some(gsireg_construct_dummy);
__init[1][68].parse = Some(gsireg_parse_dummy);
__init[1][68].offset = (((114712 as i32)) as u32);
__init[1][68].n_ofst = (((16384 as i32)) as u32);
__init[1][68].k_ofst = (((128 as i32)) as u32);
__init[1][69].construct = Some(gsireg_construct_dummy);
__init[1][69].parse = Some(gsireg_parse_dummy);
__init[1][69].offset = (((114716 as i32)) as u32);
__init[1][69].n_ofst = (((16384 as i32)) as u32);
__init[1][69].k_ofst = (((128 as i32)) as u32);
__init[1][71].construct = Some(gsireg_construct_dummy);
__init[1][71].parse = Some(gsireg_parse_dummy);
__init[1][71].offset = (((118800 as i32)) as u32);
__init[1][71].n_ofst = (((16384 as i32)) as u32);
__init[1][71].k_ofst = (((128 as i32)) as u32);
__init[1][72].construct = Some(gsireg_construct_dummy);
__init[1][72].parse = Some(gsireg_parse_dummy);
__init[1][72].offset = (((118804 as i32)) as u32);
__init[1][72].n_ofst = (((16384 as i32)) as u32);
__init[1][72].k_ofst = (((128 as i32)) as u32);
__init[1][73].construct = Some(gsireg_construct_dummy);
__init[1][73].parse = Some(gsireg_parse_dummy);
__init[1][73].offset = (((118808 as i32)) as u32);
__init[1][73].n_ofst = (((16384 as i32)) as u32);
__init[1][73].k_ofst = (((128 as i32)) as u32);
__init[1][74].construct = Some(gsireg_construct_dummy);
__init[1][74].parse = Some(gsireg_parse_dummy);
__init[1][74].offset = (((118812 as i32)) as u32);
__init[1][74].n_ofst = (((16384 as i32)) as u32);
__init[1][74].k_ofst = (((128 as i32)) as u32);
__init[1][75].construct = Some(gsireg_construct_dummy);
__init[1][75].parse = Some(gsireg_parse_dummy);
__init[1][75].offset = (((1024 as i32)) as u32);
__init[1][75].n_ofst = (0 as u32);
__init[1][75].k_ofst = (0 as u32);
__init[1][76].construct = Some(gsireg_construct_dummy);
__init[1][76].parse = Some(gsireg_parse_dummy);
__init[1][76].offset = (((1048 as i32)) as u32);
__init[1][76].n_ofst = (0 as u32);
__init[1][76].k_ofst = (0 as u32);
__init[1][77].construct = Some(gsireg_construct_dummy);
__init[1][77].parse = Some(gsireg_parse_dummy);
__init[1][77].offset = (((1060 as i32)) as u32);
__init[1][77].n_ofst = (0 as u32);
__init[1][77].k_ofst = (0 as u32);
__init[1][78].construct = Some(gsireg_construct_dummy);
__init[1][78].parse = Some(gsireg_parse_dummy);
__init[1][78].offset = (((1064 as i32)) as u32);
__init[1][78].n_ofst = (0 as u32);
__init[1][78].k_ofst = (0 as u32);
__init[1][79].construct = Some(gsireg_construct_dummy);
__init[1][79].parse = Some(gsireg_parse_dummy);
__init[1][79].offset = (((1028 as i32)) as u32);
__init[1][79].n_ofst = (0 as u32);
__init[1][79].k_ofst = (0 as u32);
__init[1][80].construct = Some(gsireg_construct_dummy);
__init[1][80].parse = Some(gsireg_parse_dummy);
__init[1][80].offset = (((1068 as i32)) as u32);
__init[1][80].n_ofst = (0 as u32);
__init[1][80].k_ofst = (0 as u32);
__init[1][81].construct = Some(gsireg_construct_dummy);
__init[1][81].parse = Some(gsireg_parse_dummy);
__init[1][81].offset = (((1100 as i32)) as u32);
__init[1][81].n_ofst = (0 as u32);
__init[1][81].k_ofst = (0 as u32);
__init[1][82].construct = Some(gsireg_construct_dummy);
__init[1][82].parse = Some(gsireg_parse_dummy);
__init[1][82].offset = (((1072 as i32)) as u32);
__init[1][82].n_ofst = (0 as u32);
__init[1][82].k_ofst = (0 as u32);
__init[1][83].construct = Some(gsireg_construct_dummy);
__init[1][83].parse = Some(gsireg_parse_dummy);
__init[1][83].offset = (((1076 as i32)) as u32);
__init[1][83].n_ofst = (0 as u32);
__init[1][83].k_ofst = (0 as u32);
__init[1][84].construct = Some(gsireg_construct_dummy);
__init[1][84].parse = Some(gsireg_parse_dummy);
__init[1][84].offset = (((1080 as i32)) as u32);
__init[1][84].n_ofst = (0 as u32);
__init[1][84].k_ofst = (0 as u32);
__init[1][85].construct = Some(gsireg_construct_dummy);
__init[1][85].parse = Some(gsireg_parse_dummy);
__init[1][85].offset = (((1056 as i32)) as u32);
__init[1][85].n_ofst = (0 as u32);
__init[1][85].k_ofst = (0 as u32);
__init[1][86].construct = Some(gsireg_construct_dummy);
__init[1][86].parse = Some(gsireg_parse_dummy);
__init[1][86].offset = (((1092 as i32)) as u32);
__init[1][86].n_ofst = (0 as u32);
__init[1][86].k_ofst = (0 as u32);
__init[1][87].construct = Some(gsireg_construct_dummy);
__init[1][87].parse = Some(gsireg_parse_dummy);
__init[1][87].offset = (((1084 as i32)) as u32);
__init[1][87].n_ofst = (0 as u32);
__init[1][87].k_ofst = (0 as u32);
__init[1][88].construct = Some(gsireg_construct_dummy);
__init[1][88].parse = Some(gsireg_parse_dummy);
__init[1][88].offset = (((1052 as i32)) as u32);
__init[1][88].n_ofst = (0 as u32);
__init[1][88].k_ofst = (0 as u32);
__init[1][89].construct = Some(gsireg_construct_dummy);
__init[1][89].parse = Some(gsireg_parse_dummy);
__init[1][89].offset = (((1096 as i32)) as u32);
__init[1][89].n_ofst = (0 as u32);
__init[1][89].k_ofst = (0 as u32);
__init[1][90].construct = Some(gsireg_construct_dummy);
__init[1][90].parse = Some(gsireg_parse_dummy);
__init[1][90].offset = (((1088 as i32)) as u32);
__init[1][90].n_ofst = (0 as u32);
__init[1][90].k_ofst = (0 as u32);
__init[1][92].construct = Some(gsireg_construct_dummy);
__init[1][92].parse = Some(gsireg_parse_dummy);
__init[1][92].offset = (((160 as i32)) as u32);
__init[1][92].n_ofst = (0 as u32);
__init[1][92].k_ofst = (0 as u32);
__init[1][93].construct = Some(gsireg_construct_dummy);
__init[1][93].parse = Some(gsireg_parse_dummy);
__init[1][93].offset = (((164 as i32)) as u32);
__init[1][93].n_ofst = (0 as u32);
__init[1][93].k_ofst = (0 as u32);
__init[1][94].construct = Some(gsireg_construct_dummy);
__init[1][94].parse = Some(gsireg_parse_dummy);
__init[1][94].offset = (((168 as i32)) as u32);
__init[1][94].n_ofst = (0 as u32);
__init[1][94].k_ofst = (0 as u32);
__init[1][95].construct = Some(gsireg_construct_dummy);
__init[1][95].parse = Some(gsireg_parse_dummy);
__init[1][95].offset = (((172 as i32)) as u32);
__init[1][95].n_ofst = (0 as u32);
__init[1][95].k_ofst = (0 as u32);
__init[1][96].construct = Some(gsireg_construct_dummy);
__init[1][96].parse = Some(gsireg_parse_dummy);
__init[1][96].offset = (((176 as i32)) as u32);
__init[1][96].n_ofst = (0 as u32);
__init[1][96].k_ofst = (0 as u32);
__init[1][97].construct = Some(gsireg_construct_dummy);
__init[1][97].parse = Some(gsireg_parse_dummy);
__init[1][97].offset = (((180 as i32)) as u32);
__init[1][97].n_ofst = (0 as u32);
__init[1][97].k_ofst = (0 as u32);
__init[1][98].construct = Some(gsireg_construct_dummy);
__init[1][98].parse = Some(gsireg_parse_dummy);
__init[1][98].offset = (((184 as i32)) as u32);
__init[1][98].n_ofst = (0 as u32);
__init[1][98].k_ofst = (0 as u32);
__init[1][99].construct = Some(gsireg_construct_dummy);
__init[1][99].parse = Some(gsireg_parse_dummy);
__init[1][99].offset = (((188 as i32)) as u32);
__init[1][99].n_ofst = (0 as u32);
__init[1][99].k_ofst = (0 as u32);
__init[1][100].construct = Some(gsireg_construct_dummy);
__init[1][100].parse = Some(gsireg_parse_dummy);
__init[1][100].offset = (((192 as i32)) as u32);
__init[1][100].n_ofst = (0 as u32);
__init[1][100].k_ofst = (0 as u32);
__init[1][101].construct = Some(gsireg_construct_dummy);
__init[1][101].parse = Some(gsireg_parse_dummy);
__init[1][101].offset = (((196 as i32)) as u32);
__init[1][101].n_ofst = (0 as u32);
__init[1][101].k_ofst = (0 as u32);
__init[1][102].construct = Some(gsireg_construct_dummy);
__init[1][102].parse = Some(gsireg_parse_dummy);
__init[1][102].offset = (((200 as i32)) as u32);
__init[1][102].n_ofst = (0 as u32);
__init[1][102].k_ofst = (0 as u32);
__init[1][103].construct = Some(gsireg_construct_dummy);
__init[1][103].parse = Some(gsireg_parse_dummy);
__init[1][103].offset = (((204 as i32)) as u32);
__init[1][103].n_ofst = (0 as u32);
__init[1][103].k_ofst = (0 as u32);
__init[1][104].construct = Some(gsireg_construct_dummy);
__init[1][104].parse = Some(gsireg_parse_dummy);
__init[1][104].offset = (((208 as i32)) as u32);
__init[1][104].n_ofst = (0 as u32);
__init[1][104].k_ofst = (0 as u32);
__init[1][105].construct = Some(gsireg_construct_dummy);
__init[1][105].parse = Some(gsireg_parse_dummy);
__init[1][105].offset = (((212 as i32)) as u32);
__init[1][105].n_ofst = (0 as u32);
__init[1][105].k_ofst = (0 as u32);
__init[1][106].construct = Some(gsireg_construct_dummy);
__init[1][106].parse = Some(gsireg_parse_dummy);
__init[1][106].offset = (((216 as i32)) as u32);
__init[1][106].n_ofst = (0 as u32);
__init[1][106].k_ofst = (0 as u32);
__init[1][107].construct = Some(gsireg_construct_dummy);
__init[1][107].parse = Some(gsireg_parse_dummy);
__init[1][107].offset = (((220 as i32)) as u32);
__init[1][107].n_ofst = (0 as u32);
__init[1][107].k_ofst = (0 as u32);
__init[1][108].construct = Some(gsireg_construct_dummy);
__init[1][108].parse = Some(gsireg_parse_dummy);
__init[1][108].offset = (((224 as i32)) as u32);
__init[1][108].n_ofst = (0 as u32);
__init[1][108].k_ofst = (0 as u32);
__init[1][109].construct = Some(gsireg_construct_dummy);
__init[1][109].parse = Some(gsireg_parse_dummy);
__init[1][109].offset = (((228 as i32)) as u32);
__init[1][109].n_ofst = (0 as u32);
__init[1][109].k_ofst = (0 as u32);
__init[1][110].construct = Some(gsireg_construct_dummy);
__init[1][110].parse = Some(gsireg_parse_dummy);
__init[1][110].offset = (((232 as i32)) as u32);
__init[1][110].n_ofst = (0 as u32);
__init[1][110].k_ofst = (0 as u32);
__init[1][111].construct = Some(gsireg_construct_dummy);
__init[1][111].parse = Some(gsireg_parse_dummy);
__init[1][111].offset = (((236 as i32)) as u32);
__init[1][111].n_ofst = (0 as u32);
__init[1][111].k_ofst = (0 as u32);
__init[1][112].construct = Some(gsireg_construct_dummy);
__init[1][112].parse = Some(gsireg_parse_dummy);
__init[1][112].offset = (((240 as i32)) as u32);
__init[1][112].n_ofst = (0 as u32);
__init[1][112].k_ofst = (0 as u32);
__init[1][113].construct = Some(gsireg_construct_dummy);
__init[1][113].parse = Some(gsireg_parse_dummy);
__init[1][113].offset = (((244 as i32)) as u32);
__init[1][113].n_ofst = (0 as u32);
__init[1][113].k_ofst = (0 as u32);
__init[1][114].construct = Some(gsireg_construct_dummy);
__init[1][114].parse = Some(gsireg_parse_dummy);
__init[1][114].offset = (((28 as i32)) as u32);
__init[1][114].n_ofst = (0 as u32);
__init[1][114].k_ofst = (0 as u32);
__init[1][115].construct = Some(gsireg_construct_dummy);
__init[1][115].parse = Some(gsireg_parse_dummy);
__init[1][115].offset = (((24 as i32)) as u32);
__init[1][115].n_ofst = (0 as u32);
__init[1][115].k_ofst = (0 as u32);
__init[1][117].construct = Some(gsireg_construct_gsi_cfg);
__init[1][117].parse = Some(gsireg_parse_dummy);
__init[1][117].offset = (0 as u32);
__init[1][117].n_ofst = (0 as u32);
__init[1][117].k_ofst = (0 as u32);
__init[1][118].construct = Some(gsireg_construct_gsi_ee_generic_cmd);
__init[1][118].parse = Some(gsireg_parse_dummy);
__init[1][118].offset = (((127000 as i32)) as u32);
__init[1][118].n_ofst = (((16384 as i32)) as u32);
__init[1][118].k_ofst = (0 as u32);
__init[1][120].construct = Some(gsireg_construct_dummy);
__init[1][120].parse = Some(gsireg_parse_dummy);
__init[1][120].offset = (((114772 as i32)) as u32);
__init[1][120].n_ofst = (((16384 as i32)) as u32);
__init[1][120].k_ofst = (((128 as i32)) as u32);
__init[1][121].construct = Some(gsireg_construct_dummy);
__init[1][121].parse = Some(gsireg_parse_dummy);
__init[1][121].offset = (((114776 as i32)) as u32);
__init[1][121].n_ofst = (((16384 as i32)) as u32);
__init[1][121].k_ofst = (((128 as i32)) as u32);
__init[1][122].construct = Some(gsireg_construct_dummy);
__init[1][122].parse = Some(gsireg_parse_dummy);
__init[1][122].offset = (((16384 as i32)) as u32);
__init[1][122].n_ofst = (((4 as i32)) as u32);
__init[1][122].k_ofst = (0 as u32);
__init[1][149].construct = Some(gsireg_construct_dummy);
__init[1][149].parse = Some(gsireg_parse_dummy);
__init[1][149].offset = (((4112 as i32)) as u32);
__init[1][149].n_ofst = (0 as u32);
__init[1][149].k_ofst = (0 as u32);
__init[1][148].construct = Some(gsireg_construct_dummy);
__init[1][148].parse = Some(gsireg_parse_dummy);
__init[1][148].offset = (((4168 as i32)) as u32);
__init[1][148].n_ofst = (0 as u32);
__init[1][148].k_ofst = (0 as u32);
__init[2][27].construct = Some(gsireg_construct_dummy);
__init[2][27].parse = Some(gsireg_parse_dummy);
__init[2][27].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[2][27].n_ofst = (0 as u32);
__init[2][27].k_ofst = (0 as u32);
__init[2][28].construct = Some(gsireg_construct_dummy);
__init[2][28].parse = Some(gsireg_parse_hw_param0);
__init[2][28].offset = (((127032 as i32)) as u32);
__init[2][28].n_ofst = (((16384 as i32)) as u32);
__init[2][28].k_ofst = (0 as u32);
__init[2][51].construct = Some(gsireg_construct_ee_n_gsi_ch_k_qos_v1_2);
__init[2][51].parse = Some(gsireg_parse_dummy);
__init[2][51].offset = (((114780 as i32)) as u32);
__init[2][51].n_ofst = (((16384 as i32)) as u32);
__init[2][51].k_ofst = (((128 as i32)) as u32);
__init[2][116].construct = Some(gsireg_construct_dummy);
__init[2][116].parse = Some(gsireg_parse_dummy);
__init[2][116].offset = (((45056 as i32)) as u32);
__init[2][116].n_ofst = (0 as u32);
__init[2][116].k_ofst = (0 as u32);
__init[3][29].construct = Some(gsireg_construct_dummy);
__init[3][29].parse = Some(gsireg_parse_hw_param2);
__init[3][29].offset = (((127040 as i32)) as u32);
__init[3][29].n_ofst = (((16384 as i32)) as u32);
__init[3][29].k_ofst = (0 as u32);
__init[4][29].construct = Some(gsireg_construct_dummy);
__init[4][29].parse = Some(gsireg_parse_hw_param2_v2_0);
__init[4][29].offset = (((127040 as i32)) as u32);
__init[4][29].n_ofst = (((16384 as i32)) as u32);
__init[4][29].k_ofst = (0 as u32);
__init[5][29].construct = Some(gsireg_construct_dummy);
__init[5][29].parse = Some(gsireg_parse_hw_param2_v2_2);
__init[5][29].offset = (((127040 as i32)) as u32);
__init[5][29].n_ofst = (((16384 as i32)) as u32);
__init[5][29].k_ofst = (0 as u32);
__init[6][0].construct = Some(gsireg_construct_dummy);
__init[6][0].parse = Some(gsireg_parse_dummy);
__init[6][0].offset = (((73864 as i32)) as u32);
__init[6][0].n_ofst = (((16384 as i32)) as u32);
__init[6][0].k_ofst = (0 as u32);
__init[6][1].construct = Some(gsireg_construct_dummy);
__init[6][1].parse = Some(gsireg_parse_dummy);
__init[6][1].offset = (((73880 as i32)) as u32);
__init[6][1].n_ofst = (((16384 as i32)) as u32);
__init[6][1].k_ofst = (0 as u32);
__init[6][2].construct = Some(gsireg_construct_dummy);
__init[6][2].parse = Some(gsireg_parse_dummy);
__init[6][2].offset = (((73884 as i32)) as u32);
__init[6][2].n_ofst = (((16384 as i32)) as u32);
__init[6][2].k_ofst = (0 as u32);
__init[6][3].construct = Some(gsireg_construct_dummy);
__init[6][3].parse = Some(gsireg_parse_dummy);
__init[6][3].offset = (((73912 as i32)) as u32);
__init[6][3].n_ofst = (((16384 as i32)) as u32);
__init[6][3].k_ofst = (0 as u32);
__init[6][4].construct = Some(gsireg_construct_dummy);
__init[6][4].parse = Some(gsireg_parse_dummy);
__init[6][4].offset = (((73992 as i32)) as u32);
__init[6][4].n_ofst = (((16384 as i32)) as u32);
__init[6][4].k_ofst = (0 as u32);
__init[6][5].construct = Some(gsireg_construct_cntxt_gsi_irq_en);
__init[6][5].parse = Some(gsireg_parse_dummy);
__init[6][5].offset = (((74016 as i32)) as u32);
__init[6][5].n_ofst = (((16384 as i32)) as u32);
__init[6][5].k_ofst = (0 as u32);
__init[6][6].construct = Some(gsireg_construct_dummy);
__init[6][6].parse = Some(gsireg_parse_ctx_type_irq);
__init[6][6].offset = (((73856 as i32)) as u32);
__init[6][6].n_ofst = (((16384 as i32)) as u32);
__init[6][6].k_ofst = (0 as u32);
__init[6][7].construct = Some(gsireg_construct_dummy);
__init[6][7].parse = Some(gsireg_parse_dummy);
__init[6][7].offset = (((73872 as i32)) as u32);
__init[6][7].n_ofst = (((16384 as i32)) as u32);
__init[6][7].k_ofst = (0 as u32);
__init[6][8].construct = Some(gsireg_construct_ch_k_cntxt_0_v2_5);
__init[6][8].parse = Some(gsireg_parse_ch_k_cntxt_0_v2_5);
__init[6][8].offset = (((61440 as i32)) as u32);
__init[6][8].n_ofst = (((16384 as i32)) as u32);
__init[6][8].k_ofst = (((128 as i32)) as u32);
__init[6][9].construct = Some(gsireg_construct_dummy);
__init[6][9].parse = Some(gsireg_parse_dummy);
__init[6][9].offset = (((73888 as i32)) as u32);
__init[6][9].n_ofst = (((16384 as i32)) as u32);
__init[6][9].k_ofst = (0 as u32);
__init[6][10].construct = Some(gsireg_construct_dummy);
__init[6][10].parse = Some(gsireg_parse_dummy);
__init[6][10].offset = (((73876 as i32)) as u32);
__init[6][10].n_ofst = (((16384 as i32)) as u32);
__init[6][10].k_ofst = (0 as u32);
__init[6][11].construct = Some(gsireg_construct_dummy);
__init[6][11].parse = Some(gsireg_parse_dummy);
__init[6][11].offset = (((73892 as i32)) as u32);
__init[6][11].n_ofst = (((16384 as i32)) as u32);
__init[6][11].k_ofst = (0 as u32);
__init[6][12].construct = Some(gsireg_construct_ev_ch_k_cntxt_0);
__init[6][12].parse = Some(gsireg_parse_ev_ch_k_cntxt_0);
__init[6][12].offset = (((65536 as i32)) as u32);
__init[6][12].n_ofst = (((16384 as i32)) as u32);
__init[6][12].k_ofst = (((128 as i32)) as u32);
__init[6][13].construct = Some(gsireg_construct_dummy);
__init[6][13].parse = Some(gsireg_parse_cntxt_glob_irq_stts);
__init[6][13].offset = (((73984 as i32)) as u32);
__init[6][13].n_ofst = (((16384 as i32)) as u32);
__init[6][13].k_ofst = (0 as u32);
__init[6][14].construct = Some(gsireg_construct_dummy);
__init[6][14].parse = Some(gsireg_parse_dummy);
__init[6][14].offset = (((74240 as i32)) as u32);
__init[6][14].n_ofst = (((16384 as i32)) as u32);
__init[6][14].k_ofst = (0 as u32);
__init[6][15].construct = Some(gsireg_construct_dummy);
__init[6][15].parse = Some(gsireg_parse_dummy);
__init[6][15].offset = (((74256 as i32)) as u32);
__init[6][15].n_ofst = (((16384 as i32)) as u32);
__init[6][15].k_ofst = (0 as u32);
__init[6][16].construct = Some(gsireg_construct_dummy);
__init[6][16].parse = Some(gsireg_parse_dummy);
__init[6][16].offset = (((74000 as i32)) as u32);
__init[6][16].n_ofst = (((16384 as i32)) as u32);
__init[6][16].k_ofst = (0 as u32);
__init[6][17].construct = Some(gsireg_construct_dummy);
__init[6][17].parse = Some(gsireg_parse_dummy);
__init[6][17].offset = (((69888 as i32)) as u32);
__init[6][17].n_ofst = (((16384 as i32)) as u32);
__init[6][17].k_ofst = (((8 as i32)) as u32);
__init[6][18].construct = Some(gsireg_construct_dummy);
__init[6][18].parse = Some(gsireg_parse_dummy);
__init[6][18].offset = (((69632 as i32)) as u32);
__init[6][18].n_ofst = (((16384 as i32)) as u32);
__init[6][18].k_ofst = (((8 as i32)) as u32);
__init[6][19].construct = Some(gsireg_construct_dummy);
__init[6][19].parse = Some(gsireg_parse_dummy);
__init[6][19].offset = (((73904 as i32)) as u32);
__init[6][19].n_ofst = (((16384 as i32)) as u32);
__init[6][19].k_ofst = (0 as u32);
__init[6][20].construct = Some(gsireg_construct_dummy);
__init[6][20].parse = Some(gsireg_parse_dummy);
__init[6][20].offset = (((73920 as i32)) as u32);
__init[6][20].n_ofst = (((16384 as i32)) as u32);
__init[6][20].k_ofst = (0 as u32);
__init[6][25].construct = Some(gsireg_construct_dummy);
__init[6][25].parse = Some(gsireg_parse_dummy);
__init[6][25].offset = (((74008 as i32)) as u32);
__init[6][25].n_ofst = (((16384 as i32)) as u32);
__init[6][25].k_ofst = (0 as u32);
__init[6][26].construct = Some(gsireg_construct_dummy);
__init[6][26].parse = Some(gsireg_parse_dummy);
__init[6][26].offset = (((74024 as i32)) as u32);
__init[6][26].n_ofst = (((16384 as i32)) as u32);
__init[6][26].k_ofst = (0 as u32);
__init[6][29].construct = Some(gsireg_construct_dummy);
__init[6][29].parse = Some(gsireg_parse_hw_param2_v2_2);
__init[6][29].offset = (((73792 as i32)) as u32);
__init[6][29].n_ofst = (((16384 as i32)) as u32);
__init[6][29].k_ofst = (0 as u32);
__init[6][31].construct = Some(gsireg_construct_dummy);
__init[6][31].parse = Some(gsireg_parse_dummy);
__init[6][31].offset = (((73796 as i32)) as u32);
__init[6][31].n_ofst = (((16384 as i32)) as u32);
__init[6][31].k_ofst = (0 as u32);
__init[6][32].construct = Some(gsireg_construct_dummy);
__init[6][32].parse = Some(gsireg_parse_dummy);
__init[6][32].offset = (((74112 as i32)) as u32);
__init[6][32].n_ofst = (((16384 as i32)) as u32);
__init[6][32].k_ofst = (0 as u32);
__init[6][33].construct = Some(gsireg_construct_dummy);
__init[6][33].parse = Some(gsireg_parse_dummy);
__init[6][33].offset = (((74120 as i32)) as u32);
__init[6][33].n_ofst = (((16384 as i32)) as u32);
__init[6][33].k_ofst = (0 as u32);
__init[6][34].construct = Some(gsireg_construct_dummy);
__init[6][34].parse = Some(gsireg_parse_dummy);
__init[6][34].offset = (((74124 as i32)) as u32);
__init[6][34].n_ofst = (((16384 as i32)) as u32);
__init[6][34].k_ofst = (0 as u32);
__init[6][35].construct = Some(gsireg_construct_dummy);
__init[6][35].parse = Some(gsireg_parse_gsi_status);
__init[6][35].offset = (((73728 as i32)) as u32);
__init[6][35].n_ofst = (((16384 as i32)) as u32);
__init[6][35].k_ofst = (0 as u32);
__init[6][36].construct = Some(gsireg_construct_dummy);
__init[6][36].parse = Some(gsireg_parse_dummy);
__init[6][36].offset = (((74752 as i32)) as u32);
__init[6][36].n_ofst = (((16384 as i32)) as u32);
__init[6][36].k_ofst = (0 as u32);
__init[6][37].construct = Some(gsireg_construct_ev_ch_k_cntxt_1);
__init[6][37].parse = Some(gsireg_parse_dummy);
__init[6][37].offset = (((65540 as i32)) as u32);
__init[6][37].n_ofst = (((16384 as i32)) as u32);
__init[6][37].k_ofst = (((128 as i32)) as u32);
__init[6][38].construct = Some(gsireg_construct_ev_ch_k_cntxt_2);
__init[6][38].parse = Some(gsireg_parse_dummy);
__init[6][38].offset = (((65544 as i32)) as u32);
__init[6][38].n_ofst = (((16384 as i32)) as u32);
__init[6][38].k_ofst = (((128 as i32)) as u32);
__init[6][39].construct = Some(gsireg_construct_ev_ch_k_cntxt_3);
__init[6][39].parse = Some(gsireg_parse_dummy);
__init[6][39].offset = (((65548 as i32)) as u32);
__init[6][39].n_ofst = (((16384 as i32)) as u32);
__init[6][39].k_ofst = (((128 as i32)) as u32);
__init[6][40].construct = Some(gsireg_construct_ev_ch_k_cntxt_8);
__init[6][40].parse = Some(gsireg_parse_dummy);
__init[6][40].offset = (((65568 as i32)) as u32);
__init[6][40].n_ofst = (((16384 as i32)) as u32);
__init[6][40].k_ofst = (((128 as i32)) as u32);
__init[6][41].construct = Some(gsireg_construct_ev_ch_k_cntxt_9);
__init[6][41].parse = Some(gsireg_parse_dummy);
__init[6][41].offset = (((65572 as i32)) as u32);
__init[6][41].n_ofst = (((16384 as i32)) as u32);
__init[6][41].k_ofst = (((128 as i32)) as u32);
__init[6][42].construct = Some(gsireg_construct_ev_ch_k_cntxt_10);
__init[6][42].parse = Some(gsireg_parse_dummy);
__init[6][42].offset = (((65576 as i32)) as u32);
__init[6][42].n_ofst = (((16384 as i32)) as u32);
__init[6][42].k_ofst = (((128 as i32)) as u32);
__init[6][43].construct = Some(gsireg_construct_ev_ch_k_cntxt_11);
__init[6][43].parse = Some(gsireg_parse_dummy);
__init[6][43].offset = (((65580 as i32)) as u32);
__init[6][43].n_ofst = (((16384 as i32)) as u32);
__init[6][43].k_ofst = (((128 as i32)) as u32);
__init[6][44].construct = Some(gsireg_construct_ev_ch_k_cntxt_12);
__init[6][44].parse = Some(gsireg_parse_dummy);
__init[6][44].offset = (((65584 as i32)) as u32);
__init[6][44].n_ofst = (((16384 as i32)) as u32);
__init[6][44].k_ofst = (((128 as i32)) as u32);
__init[6][45].construct = Some(gsireg_construct_ev_ch_k_cntxt_13);
__init[6][45].parse = Some(gsireg_parse_dummy);
__init[6][45].offset = (((65588 as i32)) as u32);
__init[6][45].n_ofst = (((16384 as i32)) as u32);
__init[6][45].k_ofst = (((128 as i32)) as u32);
__init[6][46].construct = Some(gsireg_construct_ev_ch_k_doorbell_1);
__init[6][46].parse = Some(gsireg_parse_dummy);
__init[6][46].offset = (((69892 as i32)) as u32);
__init[6][46].n_ofst = (((16384 as i32)) as u32);
__init[6][46].k_ofst = (((8 as i32)) as u32);
__init[6][47].construct = Some(gsireg_construct_ee_n_ev_ch_cmd);
__init[6][47].parse = Some(gsireg_parse_dummy);
__init[6][47].offset = (((73744 as i32)) as u32);
__init[6][47].n_ofst = (((16384 as i32)) as u32);
__init[6][47].k_ofst = (0 as u32);
__init[6][48].construct = Some(gsireg_construct_dummy);
__init[6][48].parse = Some(gsireg_parse_dummy);
__init[6][48].offset = (((65608 as i32)) as u32);
__init[6][48].n_ofst = (((16384 as i32)) as u32);
__init[6][48].k_ofst = (((128 as i32)) as u32);
__init[6][49].construct = Some(gsireg_construct_dummy);
__init[6][49].parse = Some(gsireg_parse_dummy);
__init[6][49].offset = (((65612 as i32)) as u32);
__init[6][49].n_ofst = (((16384 as i32)) as u32);
__init[6][49].k_ofst = (((128 as i32)) as u32);
__init[6][50].construct = Some(gsireg_construct_dummy);
__init[6][50].parse = Some(gsireg_parse_dummy);
__init[6][50].offset = (((69636 as i32)) as u32);
__init[6][50].n_ofst = (((16384 as i32)) as u32);
__init[6][50].k_ofst = (((8 as i32)) as u32);
__init[6][51].construct = Some(gsireg_construct_ee_n_gsi_ch_k_qos_v2_5);
__init[6][51].parse = Some(gsireg_parse_dummy);
__init[6][51].offset = (((61532 as i32)) as u32);
__init[6][51].n_ofst = (((16384 as i32)) as u32);
__init[6][51].k_ofst = (((128 as i32)) as u32);
__init[6][52].construct = Some(gsireg_construct_ch_k_cntxt_1);
__init[6][52].parse = Some(gsireg_parse_dummy);
__init[6][52].offset = (((61444 as i32)) as u32);
__init[6][52].n_ofst = (((16384 as i32)) as u32);
__init[6][52].k_ofst = (((128 as i32)) as u32);
__init[6][53].construct = Some(gsireg_construct_dummy);
__init[6][53].parse = Some(gsireg_parse_dummy);
__init[6][53].offset = (((61448 as i32)) as u32);
__init[6][53].n_ofst = (((16384 as i32)) as u32);
__init[6][53].k_ofst = (((128 as i32)) as u32);
__init[6][54].construct = Some(gsireg_construct_dummy);
__init[6][54].parse = Some(gsireg_parse_dummy);
__init[6][54].offset = (((61452 as i32)) as u32);
__init[6][54].n_ofst = (((16384 as i32)) as u32);
__init[6][54].k_ofst = (((128 as i32)) as u32);
__init[6][55].construct = Some(gsireg_construct_ee_n_gsi_ch_cmd);
__init[6][55].parse = Some(gsireg_parse_dummy);
__init[6][55].offset = (((73736 as i32)) as u32);
__init[6][55].n_ofst = (((16384 as i32)) as u32);
__init[6][55].k_ofst = (0 as u32);
__init[6][56].construct = Some(gsireg_construct_dummy);
__init[6][56].parse = Some(gsireg_parse_dummy);
__init[6][56].offset = (((61536 as i32)) as u32);
__init[6][56].n_ofst = (((16384 as i32)) as u32);
__init[6][56].k_ofst = (((128 as i32)) as u32);
__init[6][57].construct = Some(gsireg_construct_dummy);
__init[6][57].parse = Some(gsireg_parse_dummy);
__init[6][57].offset = (((61540 as i32)) as u32);
__init[6][57].n_ofst = (((16384 as i32)) as u32);
__init[6][57].k_ofst = (((128 as i32)) as u32);
__init[6][58].construct = Some(gsireg_construct_dummy);
__init[6][58].parse = Some(gsireg_parse_dummy);
__init[6][58].offset = (((61544 as i32)) as u32);
__init[6][58].n_ofst = (((16384 as i32)) as u32);
__init[6][58].k_ofst = (((128 as i32)) as u32);
__init[6][59].construct = Some(gsireg_construct_dummy);
__init[6][59].parse = Some(gsireg_parse_dummy);
__init[6][59].offset = (((61548 as i32)) as u32);
__init[6][59].n_ofst = (((16384 as i32)) as u32);
__init[6][59].k_ofst = (((128 as i32)) as u32);
__init[6][66].construct = Some(gsireg_construct_dummy);
__init[6][66].parse = Some(gsireg_parse_dummy);
__init[6][66].offset = (((61456 as i32)) as u32);
__init[6][66].n_ofst = (((16384 as i32)) as u32);
__init[6][66].k_ofst = (((128 as i32)) as u32);
__init[6][67].construct = Some(gsireg_construct_dummy);
__init[6][67].parse = Some(gsireg_parse_dummy);
__init[6][67].offset = (((61460 as i32)) as u32);
__init[6][67].n_ofst = (((16384 as i32)) as u32);
__init[6][67].k_ofst = (((128 as i32)) as u32);
__init[6][68].construct = Some(gsireg_construct_dummy);
__init[6][68].parse = Some(gsireg_parse_dummy);
__init[6][68].offset = (((61464 as i32)) as u32);
__init[6][68].n_ofst = (((16384 as i32)) as u32);
__init[6][68].k_ofst = (((128 as i32)) as u32);
__init[6][69].construct = Some(gsireg_construct_dummy);
__init[6][69].parse = Some(gsireg_parse_dummy);
__init[6][69].offset = (((61468 as i32)) as u32);
__init[6][69].n_ofst = (((16384 as i32)) as u32);
__init[6][69].k_ofst = (((128 as i32)) as u32);
__init[6][71].construct = Some(gsireg_construct_dummy);
__init[6][71].parse = Some(gsireg_parse_dummy);
__init[6][71].offset = (((65552 as i32)) as u32);
__init[6][71].n_ofst = (((16384 as i32)) as u32);
__init[6][71].k_ofst = (((128 as i32)) as u32);
__init[6][72].construct = Some(gsireg_construct_dummy);
__init[6][72].parse = Some(gsireg_parse_dummy);
__init[6][72].offset = (((65556 as i32)) as u32);
__init[6][72].n_ofst = (((16384 as i32)) as u32);
__init[6][72].k_ofst = (((128 as i32)) as u32);
__init[6][73].construct = Some(gsireg_construct_dummy);
__init[6][73].parse = Some(gsireg_parse_dummy);
__init[6][73].offset = (((65560 as i32)) as u32);
__init[6][73].n_ofst = (((16384 as i32)) as u32);
__init[6][73].k_ofst = (((128 as i32)) as u32);
__init[6][74].construct = Some(gsireg_construct_dummy);
__init[6][74].parse = Some(gsireg_parse_dummy);
__init[6][74].offset = (((65564 as i32)) as u32);
__init[6][74].n_ofst = (((16384 as i32)) as u32);
__init[6][74].k_ofst = (((128 as i32)) as u32);
__init[6][91].construct = Some(gsireg_construct_dummy);
__init[6][91].parse = Some(gsireg_parse_dummy);
__init[6][91].offset = (((1032 as i32)) as u32);
__init[6][91].n_ofst = (0 as u32);
__init[6][91].k_ofst = (0 as u32);
__init[6][117].construct = Some(gsireg_construct_gsi_cfg_v2_5);
__init[6][117].parse = Some(gsireg_parse_dummy);
__init[6][117].offset = (0 as u32);
__init[6][117].n_ofst = (0 as u32);
__init[6][117].k_ofst = (0 as u32);
__init[6][118].construct = Some(gsireg_construct_gsi_ee_generic_cmd);
__init[6][118].parse = Some(gsireg_parse_dummy);
__init[6][118].offset = (((73752 as i32)) as u32);
__init[6][118].n_ofst = (((16384 as i32)) as u32);
__init[6][118].k_ofst = (0 as u32);
__init[6][119].construct = Some(gsireg_construct_dummy);
__init[6][119].parse = Some(gsireg_parse_dummy);
__init[6][119].offset = (((14336 as i32)) as u32);
__init[6][119].n_ofst = (((128 as i32)) as u32);
__init[6][119].k_ofst = (((4 as i32)) as u32);
__init[6][122].construct = Some(gsireg_construct_dummy);
__init[6][122].parse = Some(gsireg_parse_dummy);
__init[6][122].offset = (((110592 as i32)) as u32);
__init[6][122].n_ofst = (((4 as i32)) as u32);
__init[6][122].k_ofst = (0 as u32);
__init[6][138].construct = Some(gsireg_construct_dummy);
__init[6][138].parse = Some(gsireg_parse_dummy);
__init[6][138].offset = (((8192 as i32)) as u32);
__init[6][138].n_ofst = (((4 as i32)) as u32);
__init[6][138].k_ofst = (0 as u32);
__init[8][37].construct = Some(gsireg_construct_ev_ch_k_cntxt_1_v2_9);
__init[8][37].parse = Some(gsireg_parse_dummy);
__init[8][37].offset = (((65540 as i32)) as u32);
__init[8][37].n_ofst = (((16384 as i32)) as u32);
__init[8][37].k_ofst = (((128 as i32)) as u32);
__init[8][51].construct = Some(gsireg_construct_ee_n_gsi_ch_k_qos_v2_9);
__init[8][51].parse = Some(gsireg_parse_dummy);
__init[8][51].offset = (((61532 as i32)) as u32);
__init[8][51].n_ofst = (((16384 as i32)) as u32);
__init[8][51].k_ofst = (((128 as i32)) as u32);
__init[8][52].construct = Some(gsireg_construct_ch_k_cntxt_1_v2_9);
__init[8][52].parse = Some(gsireg_parse_dummy);
__init[8][52].offset = (((61444 as i32)) as u32);
__init[8][52].n_ofst = (((16384 as i32)) as u32);
__init[8][52].k_ofst = (((128 as i32)) as u32);
__init[8][139].construct = Some(gsireg_construct_dummy);
__init[8][139].parse = Some(gsireg_parse_dummy);
__init[8][139].offset = (((6236 as i32)) as u32);
__init[8][139].n_ofst = (0 as u32);
__init[8][139].k_ofst = (0 as u32);
__init[8][140].construct = Some(gsireg_construct_dummy);
__init[8][140].parse = Some(gsireg_parse_dummy);
__init[8][140].offset = (((6240 as i32)) as u32);
__init[8][140].n_ofst = (0 as u32);
__init[8][140].k_ofst = (0 as u32);
__init[8][141].construct = Some(gsireg_construct_dummy);
__init[8][141].parse = Some(gsireg_parse_dummy);
__init[8][141].offset = (((6244 as i32)) as u32);
__init[8][141].n_ofst = (0 as u32);
__init[8][141].k_ofst = (0 as u32);
__init[8][142].construct = Some(gsireg_construct_dummy);
__init[8][142].parse = Some(gsireg_parse_dummy);
__init[8][142].offset = (((6248 as i32)) as u32);
__init[8][142].n_ofst = (0 as u32);
__init[8][142].k_ofst = (0 as u32);
__init[8][143].construct = Some(gsireg_construct_dummy);
__init[8][143].parse = Some(gsireg_parse_dummy);
__init[8][143].offset = (((6252 as i32)) as u32);
__init[8][143].n_ofst = (0 as u32);
__init[8][143].k_ofst = (0 as u32);
__init[8][144].construct = Some(gsireg_construct_dummy);
__init[8][144].parse = Some(gsireg_parse_dummy);
__init[8][144].offset = (((6256 as i32)) as u32);
__init[8][144].n_ofst = (0 as u32);
__init[8][144].k_ofst = (0 as u32);
__init[8][145].construct = Some(gsireg_construct_dummy);
__init[8][145].parse = Some(gsireg_parse_dummy);
__init[8][145].offset = (((6260 as i32)) as u32);
__init[8][145].n_ofst = (0 as u32);
__init[8][145].k_ofst = (0 as u32);
__init[8][146].construct = Some(gsireg_construct_dummy);
__init[8][146].parse = Some(gsireg_parse_dummy);
__init[8][146].offset = (((6264 as i32)) as u32);
__init[8][146].n_ofst = (0 as u32);
__init[8][146].k_ofst = (0 as u32);
__init[8][60].construct = Some(gsireg_construct_dummy);
__init[8][60].parse = Some(gsireg_parse_dummy);
__init[8][60].offset = (((61504 as i32)) as u32);
__init[8][60].n_ofst = (((16384 as i32)) as u32);
__init[8][60].k_ofst = (((128 as i32)) as u32);
__init[9][123].construct = Some(gsireg_construct_dummy);
__init[9][123].parse = Some(gsireg_parse_dummy);
__init[9][123].offset = (((1044 as i32)) as u32);
__init[9][123].n_ofst = (0 as u32);
__init[9][123].k_ofst = (0 as u32);
__init[10][124].construct = Some(gsireg_construct_dummy);
__init[10][124].parse = Some(gsireg_parse_dummy);
__init[10][124].offset = (((1136 as i32)) as u32);
__init[10][124].n_ofst = (0 as u32);
__init[10][124].k_ofst = (0 as u32);
__init[10][122].construct = Some(gsireg_construct_dummy);
__init[10][122].parse = Some(gsireg_parse_dummy);
__init[10][122].offset = (((671744 as i32)) as u32);
__init[10][122].n_ofst = (((4 as i32)) as u32);
__init[10][122].k_ofst = (0 as u32);
__init[10][8].construct = Some(gsireg_construct_ch_k_cntxt_0_v3_0);
__init[10][8].parse = Some(gsireg_parse_ch_k_cntxt_0_v3_0);
__init[10][8].offset = (((81920 as i32)) as u32);
__init[10][8].n_ofst = (((73728 as i32)) as u32);
__init[10][8].k_ofst = (((128 as i32)) as u32);
__init[10][52].construct = Some(gsireg_construct_ch_k_cntxt_1_v3_0);
__init[10][52].parse = Some(gsireg_parse_ch_k_cntxt_1_v3_0);
__init[10][52].offset = (((81924 as i32)) as u32);
__init[10][52].n_ofst = (((73728 as i32)) as u32);
__init[10][52].k_ofst = (((128 as i32)) as u32);
__init[10][53].construct = Some(gsireg_construct_dummy);
__init[10][53].parse = Some(gsireg_parse_dummy);
__init[10][53].offset = (((81928 as i32)) as u32);
__init[10][53].n_ofst = (((73728 as i32)) as u32);
__init[10][53].k_ofst = (((128 as i32)) as u32);
__init[10][54].construct = Some(gsireg_construct_dummy);
__init[10][54].parse = Some(gsireg_parse_dummy);
__init[10][54].offset = (((81932 as i32)) as u32);
__init[10][54].n_ofst = (((73728 as i32)) as u32);
__init[10][54].k_ofst = (((128 as i32)) as u32);
__init[10][66].construct = Some(gsireg_construct_dummy);
__init[10][66].parse = Some(gsireg_parse_dummy);
__init[10][66].offset = (((81936 as i32)) as u32);
__init[10][66].n_ofst = (((73728 as i32)) as u32);
__init[10][66].k_ofst = (((128 as i32)) as u32);
__init[10][67].construct = Some(gsireg_construct_dummy);
__init[10][67].parse = Some(gsireg_parse_dummy);
__init[10][67].offset = (((81940 as i32)) as u32);
__init[10][67].n_ofst = (((73728 as i32)) as u32);
__init[10][67].k_ofst = (((128 as i32)) as u32);
__init[10][68].construct = Some(gsireg_construct_dummy);
__init[10][68].parse = Some(gsireg_parse_dummy);
__init[10][68].offset = (((81944 as i32)) as u32);
__init[10][68].n_ofst = (((73728 as i32)) as u32);
__init[10][68].k_ofst = (((128 as i32)) as u32);
__init[10][69].construct = Some(gsireg_construct_dummy);
__init[10][69].parse = Some(gsireg_parse_dummy);
__init[10][69].offset = (((81948 as i32)) as u32);
__init[10][69].n_ofst = (((73728 as i32)) as u32);
__init[10][69].k_ofst = (((128 as i32)) as u32);
__init[10][70].construct = Some(gsireg_construct_dummy);
__init[10][70].parse = Some(gsireg_parse_dummy);
__init[10][70].offset = (((81952 as i32)) as u32);
__init[10][70].n_ofst = (((73728 as i32)) as u32);
__init[10][70].k_ofst = (((128 as i32)) as u32);
__init[10][147].construct = Some(gsireg_construct_dummy);
__init[10][147].parse = Some(gsireg_parse_dummy);
__init[10][147].offset = (((81960 as i32)) as u32);
__init[10][147].n_ofst = (((73728 as i32)) as u32);
__init[10][147].k_ofst = (((128 as i32)) as u32);
__init[10][120].construct = Some(gsireg_construct_dummy);
__init[10][120].parse = Some(gsireg_parse_dummy);
__init[10][120].offset = (((81984 as i32)) as u32);
__init[10][120].n_ofst = (((73728 as i32)) as u32);
__init[10][120].k_ofst = (((128 as i32)) as u32);
__init[10][121].construct = Some(gsireg_construct_dummy);
__init[10][121].parse = Some(gsireg_parse_dummy);
__init[10][121].offset = (((81988 as i32)) as u32);
__init[10][121].n_ofst = (((73728 as i32)) as u32);
__init[10][121].k_ofst = (((128 as i32)) as u32);
__init[10][51].construct = Some(gsireg_construct_ee_n_gsi_ch_k_qos_v3_0);
__init[10][51].parse = Some(gsireg_parse_dummy);
__init[10][51].offset = (((81992 as i32)) as u32);
__init[10][51].n_ofst = (((73728 as i32)) as u32);
__init[10][51].k_ofst = (((128 as i32)) as u32);
__init[10][56].construct = Some(gsireg_construct_dummy);
__init[10][56].parse = Some(gsireg_parse_dummy);
__init[10][56].offset = (((81996 as i32)) as u32);
__init[10][56].n_ofst = (((73728 as i32)) as u32);
__init[10][56].k_ofst = (((128 as i32)) as u32);
__init[10][57].construct = Some(gsireg_construct_dummy);
__init[10][57].parse = Some(gsireg_parse_dummy);
__init[10][57].offset = (((82000 as i32)) as u32);
__init[10][57].n_ofst = (((73728 as i32)) as u32);
__init[10][57].k_ofst = (((128 as i32)) as u32);
__init[10][58].construct = Some(gsireg_construct_dummy);
__init[10][58].parse = Some(gsireg_parse_dummy);
__init[10][58].offset = (((82004 as i32)) as u32);
__init[10][58].n_ofst = (((73728 as i32)) as u32);
__init[10][58].k_ofst = (((128 as i32)) as u32);
__init[10][59].construct = Some(gsireg_construct_dummy);
__init[10][59].parse = Some(gsireg_parse_dummy);
__init[10][59].offset = (((82008 as i32)) as u32);
__init[10][59].n_ofst = (((73728 as i32)) as u32);
__init[10][59].k_ofst = (((128 as i32)) as u32);
__init[10][60].construct = Some(gsireg_construct_dummy);
__init[10][60].parse = Some(gsireg_parse_dummy);
__init[10][60].offset = (((82012 as i32)) as u32);
__init[10][60].n_ofst = (((73728 as i32)) as u32);
__init[10][60].k_ofst = (((128 as i32)) as u32);
__init[10][61].construct = Some(gsireg_construct_dummy);
__init[10][61].parse = Some(gsireg_parse_dummy);
__init[10][61].offset = (((82016 as i32)) as u32);
__init[10][61].n_ofst = (((73728 as i32)) as u32);
__init[10][61].k_ofst = (((128 as i32)) as u32);
__init[10][62].construct = Some(gsireg_construct_dummy);
__init[10][62].parse = Some(gsireg_parse_dummy);
__init[10][62].offset = (((82020 as i32)) as u32);
__init[10][62].n_ofst = (((73728 as i32)) as u32);
__init[10][62].k_ofst = (((128 as i32)) as u32);
__init[10][63].construct = Some(gsireg_construct_dummy);
__init[10][63].parse = Some(gsireg_parse_dummy);
__init[10][63].offset = (((82024 as i32)) as u32);
__init[10][63].n_ofst = (((73728 as i32)) as u32);
__init[10][63].k_ofst = (((128 as i32)) as u32);
__init[10][64].construct = Some(gsireg_construct_dummy);
__init[10][64].parse = Some(gsireg_parse_dummy);
__init[10][64].offset = (((82028 as i32)) as u32);
__init[10][64].n_ofst = (((73728 as i32)) as u32);
__init[10][64].k_ofst = (((128 as i32)) as u32);
__init[10][65].construct = Some(gsireg_construct_dummy);
__init[10][65].parse = Some(gsireg_parse_dummy);
__init[10][65].offset = (((82032 as i32)) as u32);
__init[10][65].n_ofst = (((73728 as i32)) as u32);
__init[10][65].k_ofst = (((128 as i32)) as u32);
__init[10][12].construct = Some(gsireg_construct_ev_ch_k_cntxt_0_v3_0);
__init[10][12].parse = Some(gsireg_parse_ev_ch_k_cntxt_0_v3_0);
__init[10][12].offset = (((114688 as i32)) as u32);
__init[10][12].n_ofst = (((73728 as i32)) as u32);
__init[10][12].k_ofst = (((128 as i32)) as u32);
__init[10][37].construct = Some(gsireg_construct_ev_ch_k_cntxt_1_v3_0);
__init[10][37].parse = Some(gsireg_parse_dummy);
__init[10][37].offset = (((114692 as i32)) as u32);
__init[10][37].n_ofst = (((73728 as i32)) as u32);
__init[10][37].k_ofst = (((128 as i32)) as u32);
__init[10][38].construct = Some(gsireg_construct_ev_ch_k_cntxt_2);
__init[10][38].parse = Some(gsireg_parse_dummy);
__init[10][38].offset = (((114696 as i32)) as u32);
__init[10][38].n_ofst = (((73728 as i32)) as u32);
__init[10][38].k_ofst = (((128 as i32)) as u32);
__init[10][39].construct = Some(gsireg_construct_ev_ch_k_cntxt_3);
__init[10][39].parse = Some(gsireg_parse_dummy);
__init[10][39].offset = (((114700 as i32)) as u32);
__init[10][39].n_ofst = (((73728 as i32)) as u32);
__init[10][39].k_ofst = (((128 as i32)) as u32);
__init[10][71].construct = Some(gsireg_construct_dummy);
__init[10][71].parse = Some(gsireg_parse_dummy);
__init[10][71].offset = (((114704 as i32)) as u32);
__init[10][71].n_ofst = (((73728 as i32)) as u32);
__init[10][71].k_ofst = (((128 as i32)) as u32);
__init[10][72].construct = Some(gsireg_construct_dummy);
__init[10][72].parse = Some(gsireg_parse_dummy);
__init[10][72].offset = (((114708 as i32)) as u32);
__init[10][72].n_ofst = (((73728 as i32)) as u32);
__init[10][72].k_ofst = (((128 as i32)) as u32);
__init[10][73].construct = Some(gsireg_construct_dummy);
__init[10][73].parse = Some(gsireg_parse_dummy);
__init[10][73].offset = (((114712 as i32)) as u32);
__init[10][73].n_ofst = (((73728 as i32)) as u32);
__init[10][73].k_ofst = (((128 as i32)) as u32);
__init[10][74].construct = Some(gsireg_construct_dummy);
__init[10][74].parse = Some(gsireg_parse_dummy);
__init[10][74].offset = (((114716 as i32)) as u32);
__init[10][74].n_ofst = (((73728 as i32)) as u32);
__init[10][74].k_ofst = (((128 as i32)) as u32);
__init[10][40].construct = Some(gsireg_construct_ev_ch_k_cntxt_8);
__init[10][40].parse = Some(gsireg_parse_dummy);
__init[10][40].offset = (((114720 as i32)) as u32);
__init[10][40].n_ofst = (((73728 as i32)) as u32);
__init[10][40].k_ofst = (((128 as i32)) as u32);
__init[10][41].construct = Some(gsireg_construct_ev_ch_k_cntxt_9);
__init[10][41].parse = Some(gsireg_parse_dummy);
__init[10][41].offset = (((114724 as i32)) as u32);
__init[10][41].n_ofst = (((73728 as i32)) as u32);
__init[10][41].k_ofst = (((128 as i32)) as u32);
__init[10][42].construct = Some(gsireg_construct_ev_ch_k_cntxt_10);
__init[10][42].parse = Some(gsireg_parse_dummy);
__init[10][42].offset = (((114728 as i32)) as u32);
__init[10][42].n_ofst = (((73728 as i32)) as u32);
__init[10][42].k_ofst = (((128 as i32)) as u32);
__init[10][43].construct = Some(gsireg_construct_ev_ch_k_cntxt_11);
__init[10][43].parse = Some(gsireg_parse_dummy);
__init[10][43].offset = (((114732 as i32)) as u32);
__init[10][43].n_ofst = (((73728 as i32)) as u32);
__init[10][43].k_ofst = (((128 as i32)) as u32);
__init[10][44].construct = Some(gsireg_construct_ev_ch_k_cntxt_12);
__init[10][44].parse = Some(gsireg_parse_dummy);
__init[10][44].offset = (((114736 as i32)) as u32);
__init[10][44].n_ofst = (((73728 as i32)) as u32);
__init[10][44].k_ofst = (((128 as i32)) as u32);
__init[10][45].construct = Some(gsireg_construct_ev_ch_k_cntxt_13);
__init[10][45].parse = Some(gsireg_parse_dummy);
__init[10][45].offset = (((114740 as i32)) as u32);
__init[10][45].n_ofst = (((73728 as i32)) as u32);
__init[10][45].k_ofst = (((128 as i32)) as u32);
__init[10][48].construct = Some(gsireg_construct_dummy);
__init[10][48].parse = Some(gsireg_parse_dummy);
__init[10][48].offset = (((114760 as i32)) as u32);
__init[10][48].n_ofst = (((73728 as i32)) as u32);
__init[10][48].k_ofst = (((128 as i32)) as u32);
__init[10][49].construct = Some(gsireg_construct_dummy);
__init[10][49].parse = Some(gsireg_parse_dummy);
__init[10][49].offset = (((114764 as i32)) as u32);
__init[10][49].n_ofst = (((73728 as i32)) as u32);
__init[10][49].k_ofst = (((128 as i32)) as u32);
__init[10][18].construct = Some(gsireg_construct_dummy);
__init[10][18].parse = Some(gsireg_parse_dummy);
__init[10][18].offset = (((147456 as i32)) as u32);
__init[10][18].n_ofst = (((73728 as i32)) as u32);
__init[10][18].k_ofst = (((8 as i32)) as u32);
__init[10][50].construct = Some(gsireg_construct_dummy);
__init[10][50].parse = Some(gsireg_parse_dummy);
__init[10][50].offset = (((147460 as i32)) as u32);
__init[10][50].n_ofst = (((73728 as i32)) as u32);
__init[10][50].k_ofst = (((8 as i32)) as u32);
__init[10][17].construct = Some(gsireg_construct_dummy);
__init[10][17].parse = Some(gsireg_parse_dummy);
__init[10][17].offset = (((149504 as i32)) as u32);
__init[10][17].n_ofst = (((73728 as i32)) as u32);
__init[10][17].k_ofst = (((8 as i32)) as u32);
__init[10][46].construct = Some(gsireg_construct_ev_ch_k_doorbell_1);
__init[10][46].parse = Some(gsireg_parse_dummy);
__init[10][46].offset = (((149508 as i32)) as u32);
__init[10][46].n_ofst = (((73728 as i32)) as u32);
__init[10][46].k_ofst = (((8 as i32)) as u32);
__init[10][35].construct = Some(gsireg_construct_dummy);
__init[10][35].parse = Some(gsireg_parse_gsi_status);
__init[10][35].offset = (((151552 as i32)) as u32);
__init[10][35].n_ofst = (((73728 as i32)) as u32);
__init[10][35].k_ofst = (0 as u32);
__init[10][55].construct = Some(gsireg_construct_ee_n_gsi_ch_cmd);
__init[10][55].parse = Some(gsireg_parse_dummy);
__init[10][55].offset = (((151560 as i32)) as u32);
__init[10][55].n_ofst = (((73728 as i32)) as u32);
__init[10][55].k_ofst = (0 as u32);
__init[10][47].construct = Some(gsireg_construct_ee_n_ev_ch_cmd);
__init[10][47].parse = Some(gsireg_parse_dummy);
__init[10][47].offset = (((151568 as i32)) as u32);
__init[10][47].n_ofst = (((73728 as i32)) as u32);
__init[10][47].k_ofst = (0 as u32);
__init[10][118].construct = Some(gsireg_construct_gsi_ee_generic_cmd_v3_0);
__init[10][118].parse = Some(gsireg_parse_dummy);
__init[10][118].offset = (((151576 as i32)) as u32);
__init[10][118].n_ofst = (((73728 as i32)) as u32);
__init[10][118].k_ofst = (0 as u32);
__init[10][29].construct = Some(gsireg_construct_dummy);
__init[10][29].parse = Some(gsireg_parse_hw_param2_v3_0);
__init[10][29].offset = (((151616 as i32)) as u32);
__init[10][29].n_ofst = (((73728 as i32)) as u32);
__init[10][29].k_ofst = (0 as u32);
__init[10][30].construct = Some(gsireg_construct_dummy);
__init[10][30].parse = Some(gsireg_parse_hw_param4_v3_0);
__init[10][30].offset = (((151632 as i32)) as u32);
__init[10][30].n_ofst = (((73728 as i32)) as u32);
__init[10][30].k_ofst = (0 as u32);
__init[10][31].construct = Some(gsireg_construct_dummy);
__init[10][31].parse = Some(gsireg_parse_dummy);
__init[10][31].offset = (((151620 as i32)) as u32);
__init[10][31].n_ofst = (((73728 as i32)) as u32);
__init[10][31].k_ofst = (0 as u32);
__init[10][6].construct = Some(gsireg_construct_dummy);
__init[10][6].parse = Some(gsireg_parse_ctx_type_irq);
__init[10][6].offset = (((151680 as i32)) as u32);
__init[10][6].n_ofst = (((73728 as i32)) as u32);
__init[10][6].k_ofst = (0 as u32);
__init[10][0].construct = Some(gsireg_construct_dummy);
__init[10][0].parse = Some(gsireg_parse_dummy);
__init[10][0].offset = (((151688 as i32)) as u32);
__init[10][0].n_ofst = (((73728 as i32)) as u32);
__init[10][0].k_ofst = (0 as u32);
__init[10][125].construct = Some(gsireg_construct_dummy);
__init[10][125].parse = Some(gsireg_parse_dummy);
__init[10][125].offset = (((151696 as i32)) as u32);
__init[10][125].n_ofst = (((73728 as i32)) as u32);
__init[10][125].k_ofst = (((36 as i32)) as u32);
__init[10][127].construct = Some(gsireg_construct_dummy);
__init[10][127].parse = Some(gsireg_parse_dummy);
__init[10][127].offset = (((151700 as i32)) as u32);
__init[10][127].n_ofst = (((73728 as i32)) as u32);
__init[10][127].k_ofst = (((36 as i32)) as u32);
__init[10][129].construct = Some(gsireg_construct_dummy);
__init[10][129].parse = Some(gsireg_parse_dummy);
__init[10][129].offset = (((151704 as i32)) as u32);
__init[10][129].n_ofst = (((73728 as i32)) as u32);
__init[10][129].k_ofst = (((36 as i32)) as u32);
__init[10][126].construct = Some(gsireg_construct_dummy);
__init[10][126].parse = Some(gsireg_parse_dummy);
__init[10][126].offset = (((151708 as i32)) as u32);
__init[10][126].n_ofst = (((73728 as i32)) as u32);
__init[10][126].k_ofst = (((36 as i32)) as u32);
__init[10][128].construct = Some(gsireg_construct_dummy);
__init[10][128].parse = Some(gsireg_parse_dummy);
__init[10][128].offset = (((151712 as i32)) as u32);
__init[10][128].n_ofst = (((73728 as i32)) as u32);
__init[10][128].k_ofst = (((36 as i32)) as u32);
__init[10][130].construct = Some(gsireg_construct_dummy);
__init[10][130].parse = Some(gsireg_parse_dummy);
__init[10][130].offset = (((151716 as i32)) as u32);
__init[10][130].n_ofst = (((73728 as i32)) as u32);
__init[10][130].k_ofst = (((36 as i32)) as u32);
__init[10][131].construct = Some(gsireg_construct_dummy);
__init[10][131].parse = Some(gsireg_parse_dummy);
__init[10][131].offset = (((151720 as i32)) as u32);
__init[10][131].n_ofst = (((73728 as i32)) as u32);
__init[10][131].k_ofst = (((36 as i32)) as u32);
__init[10][132].construct = Some(gsireg_construct_dummy);
__init[10][132].parse = Some(gsireg_parse_dummy);
__init[10][132].offset = (((151724 as i32)) as u32);
__init[10][132].n_ofst = (((73728 as i32)) as u32);
__init[10][132].k_ofst = (((36 as i32)) as u32);
__init[10][133].construct = Some(gsireg_construct_dummy);
__init[10][133].parse = Some(gsireg_parse_dummy);
__init[10][133].offset = (((151728 as i32)) as u32);
__init[10][133].n_ofst = (((73728 as i32)) as u32);
__init[10][133].k_ofst = (((36 as i32)) as u32);
__init[10][13].construct = Some(gsireg_construct_dummy);
__init[10][13].parse = Some(gsireg_parse_cntxt_glob_irq_stts);
__init[10][13].offset = (((152064 as i32)) as u32);
__init[10][13].n_ofst = (((73728 as i32)) as u32);
__init[10][13].k_ofst = (0 as u32);
__init[10][4].construct = Some(gsireg_construct_dummy);
__init[10][4].parse = Some(gsireg_parse_dummy);
__init[10][4].offset = (((152068 as i32)) as u32);
__init[10][4].n_ofst = (((73728 as i32)) as u32);
__init[10][4].k_ofst = (0 as u32);
__init[10][16].construct = Some(gsireg_construct_dummy);
__init[10][16].parse = Some(gsireg_parse_dummy);
__init[10][16].offset = (((152072 as i32)) as u32);
__init[10][16].n_ofst = (((73728 as i32)) as u32);
__init[10][16].k_ofst = (0 as u32);
__init[10][25].construct = Some(gsireg_construct_dummy);
__init[10][25].parse = Some(gsireg_parse_cntxt_gsi_irq_stts);
__init[10][25].offset = (((152076 as i32)) as u32);
__init[10][25].n_ofst = (((73728 as i32)) as u32);
__init[10][25].k_ofst = (0 as u32);
__init[10][5].construct = Some(gsireg_construct_cntxt_gsi_irq_en);
__init[10][5].parse = Some(gsireg_parse_dummy);
__init[10][5].offset = (((152080 as i32)) as u32);
__init[10][5].n_ofst = (((73728 as i32)) as u32);
__init[10][5].k_ofst = (0 as u32);
__init[10][26].construct = Some(gsireg_construct_dummy);
__init[10][26].parse = Some(gsireg_parse_dummy);
__init[10][26].offset = (((152084 as i32)) as u32);
__init[10][26].n_ofst = (((73728 as i32)) as u32);
__init[10][26].k_ofst = (0 as u32);
__init[10][33].construct = Some(gsireg_construct_dummy);
__init[10][33].parse = Some(gsireg_parse_dummy);
__init[10][33].offset = (((152112 as i32)) as u32);
__init[10][33].n_ofst = (((73728 as i32)) as u32);
__init[10][33].k_ofst = (0 as u32);
__init[10][34].construct = Some(gsireg_construct_dummy);
__init[10][34].parse = Some(gsireg_parse_dummy);
__init[10][34].offset = (((152116 as i32)) as u32);
__init[10][34].n_ofst = (((73728 as i32)) as u32);
__init[10][34].k_ofst = (0 as u32);
__init[10][32].construct = Some(gsireg_construct_dummy);
__init[10][32].parse = Some(gsireg_parse_dummy);
__init[10][32].offset = (((152096 as i32)) as u32);
__init[10][32].n_ofst = (((73728 as i32)) as u32);
__init[10][32].k_ofst = (0 as u32);
__init[10][14].construct = Some(gsireg_construct_dummy);
__init[10][14].parse = Some(gsireg_parse_dummy);
__init[10][14].offset = (((152128 as i32)) as u32);
__init[10][14].n_ofst = (((73728 as i32)) as u32);
__init[10][14].k_ofst = (0 as u32);
__init[10][15].construct = Some(gsireg_construct_dummy);
__init[10][15].parse = Some(gsireg_parse_dummy);
__init[10][15].offset = (((152132 as i32)) as u32);
__init[10][15].n_ofst = (((73728 as i32)) as u32);
__init[10][15].k_ofst = (0 as u32);
__init[10][36].construct = Some(gsireg_construct_dummy);
__init[10][36].parse = Some(gsireg_parse_dummy);
__init[10][36].offset = (((152576 as i32)) as u32);
__init[10][36].n_ofst = (((73728 as i32)) as u32);
__init[10][36].k_ofst = (0 as u32);
__init[10][134].construct = Some(gsireg_construct_dummy);
__init[10][134].parse = Some(gsireg_parse_dummy);
__init[10][134].offset = (((49176 as i32)) as u32);
__init[10][134].n_ofst = (((4096 as i32)) as u32);
__init[10][134].k_ofst = (((24 as i32)) as u32);
__init[10][135].construct = Some(gsireg_construct_dummy);
__init[10][135].parse = Some(gsireg_parse_dummy);
__init[10][135].offset = (((49184 as i32)) as u32);
__init[10][135].n_ofst = (((4096 as i32)) as u32);
__init[10][135].k_ofst = (((24 as i32)) as u32);
__init[10][136].construct = Some(gsireg_construct_dummy);
__init[10][136].parse = Some(gsireg_parse_dummy);
__init[10][136].offset = (((49188 as i32)) as u32);
__init[10][136].n_ofst = (((4096 as i32)) as u32);
__init[10][136].k_ofst = (((24 as i32)) as u32);
__init[10][137].construct = Some(gsireg_construct_dummy);
__init[10][137].parse = Some(gsireg_parse_dummy);
__init[10][137].offset = (((49196 as i32)) as u32);
__init[10][137].n_ofst = (((4096 as i32)) as u32);
__init[10][137].k_ofst = (((24 as i32)) as u32);
__init[10][119].construct = Some(gsireg_construct_dummy);
__init[10][119].parse = Some(gsireg_parse_dummy);
__init[10][119].offset = (((36864 as i32)) as u32);
__init[10][119].n_ofst = (((1024 as i32)) as u32);
__init[10][119].k_ofst = (((4 as i32)) as u32);
__init[10][139].construct = Some(gsireg_construct_dummy);
__init[10][139].parse = Some(gsireg_parse_dummy);
__init[10][139].offset = (((6748 as i32)) as u32);
__init[10][139].n_ofst = (0 as u32);
__init[10][139].k_ofst = (0 as u32);
__init[10][140].construct = Some(gsireg_construct_dummy);
__init[10][140].parse = Some(gsireg_parse_dummy);
__init[10][140].offset = (((6752 as i32)) as u32);
__init[10][140].n_ofst = (0 as u32);
__init[10][140].k_ofst = (0 as u32);
__init[10][141].construct = Some(gsireg_construct_dummy);
__init[10][141].parse = Some(gsireg_parse_dummy);
__init[10][141].offset = (((6756 as i32)) as u32);
__init[10][141].n_ofst = (0 as u32);
__init[10][141].k_ofst = (0 as u32);
__init[10][142].construct = Some(gsireg_construct_dummy);
__init[10][142].parse = Some(gsireg_parse_dummy);
__init[10][142].offset = (((6760 as i32)) as u32);
__init[10][142].n_ofst = (0 as u32);
__init[10][142].k_ofst = (0 as u32);
__init[10][143].construct = Some(gsireg_construct_dummy);
__init[10][143].parse = Some(gsireg_parse_dummy);
__init[10][143].offset = (((6764 as i32)) as u32);
__init[10][143].n_ofst = (0 as u32);
__init[10][143].k_ofst = (0 as u32);
__init[10][144].construct = Some(gsireg_construct_dummy);
__init[10][144].parse = Some(gsireg_parse_dummy);
__init[10][144].offset = (((6768 as i32)) as u32);
__init[10][144].n_ofst = (0 as u32);
__init[10][144].k_ofst = (0 as u32);
__init[10][145].construct = Some(gsireg_construct_dummy);
__init[10][145].parse = Some(gsireg_parse_dummy);
__init[10][145].offset = (((6772 as i32)) as u32);
__init[10][145].n_ofst = (0 as u32);
__init[10][145].k_ofst = (0 as u32);
__init[10][146].construct = Some(gsireg_construct_dummy);
__init[10][146].parse = Some(gsireg_parse_dummy);
__init[10][146].offset = (((6776 as i32)) as u32);
__init[10][146].n_ofst = (0 as u32);
__init[10][146].k_ofst = (0 as u32);
__init } };
}
use __globals::gsireg_name_to_str;
use __globals::gsihal_reg_objs;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsihal_write_reg_nk: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsihal_write_reg_nk ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_gsihal_get_reg_nk_ofst: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad gsihal_get_reg_nk_ofst ; .previous");

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_reg_name_str(mut reg_name: u32) -> *const u8 {
    if ((((reg_name) < ((0 as u32)))) || (((reg_name) >= ((((150 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d requested name of invalid reg=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_name_str\0".as_ptr()) as *const u8), (186 as i32), reg_name);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d requested name of invalid reg=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_name_str\0".as_ptr()) as *const u8), (186 as i32), reg_name);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d requested name of invalid reg=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_name_str\0".as_ptr()) as *const u8), (186 as i32), reg_name);
                    }
                }
            }
        }
        return ((b"Invalid Register\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (gsireg_name_to_str))) as *mut *const u8)).wrapping_offset((reg_name) as isize));
}

// source line 193
unsafe extern "C" fn gsireg_construct_dummy(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d No construct function for %s\n\0".as_ptr()) as *const u8), ((b"gsireg_construct_dummy\0".as_ptr()) as *const u8), (197 as i32), gsihal_reg_name_str(reg));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d No construct function for %s\n\0".as_ptr()) as *const u8), ((b"gsireg_construct_dummy\0".as_ptr()) as *const u8), (197 as i32), gsihal_reg_name_str(reg));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d No construct function for %s\n\0".as_ptr()) as *const u8), ((b"gsireg_construct_dummy\0".as_ptr()) as *const u8), (197 as i32), gsihal_reg_name_str(reg));
                }
            }
        }
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"invalid register operation\0".as_ptr()) as *const u8));
    __kabi_asm_gsim_gsihal_reg_47();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 201
unsafe extern "C" fn gsireg_parse_dummy(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    {
        { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d No parse function for %s\n\0".as_ptr()) as *const u8), ((b"gsireg_parse_dummy\0".as_ptr()) as *const u8), (205 as i32), gsihal_reg_name_str(reg));
 };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d No parse function for %s\n\0".as_ptr()) as *const u8), ((b"gsireg_parse_dummy\0".as_ptr()) as *const u8), (205 as i32), gsihal_reg_name_str(reg));
                }
            }
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d No parse function for %s\n\0".as_ptr()) as *const u8), ((b"gsireg_parse_dummy\0".as_ptr()) as *const u8), (205 as i32), gsihal_reg_name_str(reg));
                }
            }
        }
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"invalid register operation\0".as_ptr()) as *const u8));
    __kabi_asm_gsim_gsihal_reg_48();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 228
unsafe extern "C" fn gsireg_parse_ctx_type_irq(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ctx: *mut gsihal_reg_ctx_type_irq = ((fields) as *mut gsihal_reg_ctx_type_irq);
    (*(ctx)).ch_ctrl = ((val) & ((((1 as i32)) as u32)));
    (*(ctx)).ev_ctrl = ((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32));
    (*(ctx)).glob_ee = ((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32));
    (*(ctx)).ieob = ((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32));
    (*(ctx)).inter_ee_ch_ctrl = ((((val) & ((((16 as i32)) as u32)))) >> (((4 as i32)) as u32));
    (*(ctx)).inter_ee_ev_ctrl = ((((val) & ((((32 as i32)) as u32)))) >> (((5 as i32)) as u32));
    (*(ctx)).general = ((((val) & ((((64 as i32)) as u32)))) >> (((6 as i32)) as u32));
}

// source line 256
unsafe extern "C" fn gsireg_parse_ch_k_cntxt_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ch_k_ctxt: *mut gsihal_reg_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ch_k_cntxt_0);
    (*(ch_k_ctxt)).element_size = ((((val) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
    (*(ch_k_ctxt)).chstate = ((((val) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32));
    (*(ch_k_ctxt)).erindex = ((((val) & ((((507904 as i32)) as u32)))) >> (((14 as i32)) as u32));
    (*(ch_k_ctxt)).chid = ((((val) & ((((7936 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(ch_k_ctxt)).ee = ((((val) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32));
    (*(ch_k_ctxt)).chtype_dir = ((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32));
    (*(ch_k_ctxt)).chtype_protocol = ((val) & ((((7 as i32)) as u32)));
}

// source line 285
unsafe extern "C" fn gsireg_parse_ch_k_cntxt_0_v2_5(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ch_k_ctxt: *mut gsihal_reg_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ch_k_cntxt_0);
    gsireg_parse_ch_k_cntxt_0(reg, fields, val);
    (*(ch_k_ctxt)).chtype_protocol_msb = ((((val) & ((((8192 as i32)) as u32)))) >> (((13 as i32)) as u32));
}

// source line 297
unsafe extern "C" fn gsireg_parse_ch_k_cntxt_0_v3_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ch_k_ctxt: *mut gsihal_reg_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ch_k_cntxt_0);
    (*(ch_k_ctxt)).element_size = ((((val) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
    (*(ch_k_ctxt)).chstate = ((((val) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32));
    (*(ch_k_ctxt)).chid = ((((val) & ((((1044480 as i32)) as u32)))) >> (((12 as i32)) as u32));
    (*(ch_k_ctxt)).ee = ((((val) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(ch_k_ctxt)).chtype_dir = ((((val) & ((((128 as i32)) as u32)))) >> (((7 as i32)) as u32));
    (*(ch_k_ctxt)).chtype_protocol = ((val) & ((((127 as i32)) as u32)));
}

// source line 323
unsafe extern "C" fn gsireg_parse_ch_k_cntxt_1_v3_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ch_k_ctxt: *mut gsihal_reg_ch_k_cntxt_1 = ((fields) as *mut gsihal_reg_ch_k_cntxt_1);
    (*(ch_k_ctxt)).r_length = ((val) & ((((16777215 as i32)) as u32)));
    (*(ch_k_ctxt)).erindex = ((((val) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
}

// source line 337
unsafe extern "C" fn gsireg_parse_ev_ch_k_cntxt_0_common(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ev_ch_k_ctxt: *mut gsihal_reg_ev_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_0);
    (*(ev_ch_k_ctxt)).element_size = ((((val) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
    (*(ev_ch_k_ctxt)).chstate = ((((val) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32));
    (*(ev_ch_k_ctxt)).evchid = ((((val) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
}

// source line 354
unsafe extern "C" fn gsireg_parse_ev_ch_k_cntxt_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ev_ch_k_ctxt: *mut gsihal_reg_ev_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_0);
    gsireg_parse_ev_ch_k_cntxt_0_common(reg, fields, val);
    (*(ev_ch_k_ctxt)).intype = ((((val) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(ev_ch_k_ctxt)).ee = ((((val) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32));
    (*(ev_ch_k_ctxt)).chtype = ((val) & ((((15 as i32)) as u32)));
}

// source line 373
unsafe extern "C" fn gsireg_parse_ev_ch_k_cntxt_0_v3_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ev_ch_k_ctxt: *mut gsihal_reg_ev_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_0);
    gsireg_parse_ev_ch_k_cntxt_0_common(reg, fields, val);
    (*(ev_ch_k_ctxt)).ee = ((((val) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(ev_ch_k_ctxt)).intype = ((((val) & ((((128 as i32)) as u32)))) >> (((7 as i32)) as u32));
    (*(ev_ch_k_ctxt)).chtype = ((val) & ((((127 as i32)) as u32)));
}

// source line 392
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_0_common(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_0);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ctxt)).element_size) << (((24 as i32)) as u32))) & ((4278190080 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ctxt)).chstate) << (((20 as i32)) as u32))) & ((((15728640 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ctxt)).evchid) << (((8 as i32)) as u32))) & ((((65280 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 409
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_0);
    gsireg_construct_ev_ch_k_cntxt_0_common(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ctxt)).intype) << (((16 as i32)) as u32))) & ((((65536 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ctxt)).ee) << (((4 as i32)) as u32))) & ((((240 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).chtype) & ((((15 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 428
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_0_v3_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_0);
    gsireg_construct_ev_ch_k_cntxt_0_common(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ctxt)).ee) << (((16 as i32)) as u32))) & ((((983040 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ctxt)).intype) << (((7 as i32)) as u32))) & ((((128 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).chtype) & ((((127 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 447
unsafe extern "C" fn gsireg_parse_cntxt_glob_irq_stts(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut glob_irq_stts: *mut gsihal_reg_cntxt_glob_irq_stts = ((fields) as *mut gsihal_reg_cntxt_glob_irq_stts);
    (*(glob_irq_stts)).gp_int3 = ((((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))) as u8);
    (*(glob_irq_stts)).gp_int2 = ((((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) as u8);
    (*(glob_irq_stts)).gp_int1 = ((((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) as u8);
    (*(glob_irq_stts)).error_int = ((((val) & ((((1 as i32)) as u32)))) as u8);
}

// source line 467
unsafe extern "C" fn gsireg_parse_cntxt_gsi_irq_stts(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut gsi_irq_stts: *mut gsihal_reg_cntxt_gsi_irq_stts = ((fields) as *mut gsihal_reg_cntxt_gsi_irq_stts);
    (*(gsi_irq_stts)).gsi_mcs_stack_ovrflow = ((((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))) as u8);
    (*(gsi_irq_stts)).gsi_cmd_fifo_ovrflow = ((((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) as u8);
    (*(gsi_irq_stts)).gsi_bus_error = ((((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) as u8);
    (*(gsi_irq_stts)).gsi_break_point = ((((val) & ((((1 as i32)) as u32)))) as u8);
}

// source line 487
unsafe extern "C" fn gsireg_parse_hw_param(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut hw_param: *mut gsihal_reg_hw_param = ((fields) as *mut gsihal_reg_hw_param);
    (*(hw_param)).periph_sec_grp = ((((val) & ((((2080374784 as i32)) as u32)))) >> (((26 as i32)) as u32));
    (*(hw_param)).use_axi_m = ((((val) & ((((33554432 as i32)) as u32)))) >> (((25 as i32)) as u32));
    (*(hw_param)).periph_conf_addr_bus_w = ((((val) & ((((32505856 as i32)) as u32)))) >> (((20 as i32)) as u32));
    (*(hw_param)).num_ees = ((((val) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(hw_param)).gsi_ch_num = ((((val) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(hw_param)).gsi_ev_ch_num = ((val) & ((((255 as i32)) as u32)));
}

// source line 513
unsafe extern "C" fn gsireg_parse_hw_param0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut hw_param: *mut gsihal_reg_hw_param = ((fields) as *mut gsihal_reg_hw_param);
    (*(hw_param)).periph_sec_grp = ((((val) & ((((2080374784 as i32)) as u32)))) >> (((26 as i32)) as u32));
    (*(hw_param)).use_axi_m = ((((val) & ((2147483648 as u32)))) >> (((31 as i32)) as u32));
    (*(hw_param)).periph_conf_addr_bus_w = ((((val) & ((((65011712 as i32)) as u32)))) >> (((21 as i32)) as u32));
    (*(hw_param)).num_ees = ((((val) & ((((2031616 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(hw_param)).gsi_ch_num = ((((val) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(hw_param)).gsi_ev_ch_num = ((val) & ((((255 as i32)) as u32)));
}

// source line 539
unsafe extern "C" fn gsireg_parse_hw_param2(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut hw_param: *mut gsihal_reg_hw_param2 = ((fields) as *mut gsihal_reg_hw_param2);
    (*(hw_param)).gsi_ch_full_logic = ((((val) & ((((16384 as i32)) as u32)))) >> (((14 as i32)) as u32));
    (*(hw_param)).gsi_ch_pend_translate = ((((val) & ((((8192 as i32)) as u32)))) >> (((13 as i32)) as u32));
    (*(hw_param)).gsi_num_ev_per_ee = ((((val) & ((((7936 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(hw_param)).gsi_num_ch_per_ee = ((((val) & ((((248 as i32)) as u32)))) >> (((3 as i32)) as u32));
    (*(hw_param)).gsi_iram_size = ((val) & ((((7 as i32)) as u32)));
}

// source line 562
unsafe extern "C" fn gsireg_parse_hw_param2_v2_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut hw_param: *mut gsihal_reg_hw_param2 = ((fields) as *mut gsihal_reg_hw_param2);
    gsireg_parse_hw_param2(reg, fields, val);
    (*(hw_param)).gsi_sdma_n_iovec = ((((val) & ((((939524096 as i32)) as u32)))) >> (((27 as i32)) as u32));
    (*(hw_param)).gsi_sdma_max_burst = ((((val) & ((((133693440 as i32)) as u32)))) >> (((19 as i32)) as u32));
    (*(hw_param)).gsi_sdma_n_int = ((((val) & ((((458752 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(hw_param)).gsi_use_sdma = ((((val) & ((((32768 as i32)) as u32)))) >> (((15 as i32)) as u32));
}

// source line 585
unsafe extern "C" fn gsireg_parse_hw_param2_v2_2(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut hw_param: *mut gsihal_reg_hw_param2 = ((fields) as *mut gsihal_reg_hw_param2);
    gsireg_parse_hw_param2_v2_0(reg, fields, val);
    (*(hw_param)).gsi_use_inter_ee = ((((val) & ((2147483648 as u32)))) >> (((31 as i32)) as u32));
    (*(hw_param)).gsi_use_rd_wr_eng = ((((val) & ((((1073741824 as i32)) as u32)))) >> (((30 as i32)) as u32));
}

// source line 601
unsafe extern "C" fn gsireg_parse_hw_param2_v3_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut hw_param: *mut gsihal_reg_hw_param2 = ((fields) as *mut gsihal_reg_hw_param2);
    (*(hw_param)).gsi_ch_full_logic = ((((val) & ((((16384 as i32)) as u32)))) >> (((14 as i32)) as u32));
    (*(hw_param)).gsi_ch_pend_translate = ((((val) & ((((8192 as i32)) as u32)))) >> (((13 as i32)) as u32));
    (*(hw_param)).gsi_num_ch_per_ee = ((val) & ((((255 as i32)) as u32)));
    (*(hw_param)).gsi_iram_size = ((((val) & ((((7936 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(hw_param)).gsi_sdma_n_iovec = ((((val) & ((((939524096 as i32)) as u32)))) >> (((27 as i32)) as u32));
    (*(hw_param)).gsi_sdma_max_burst = ((((val) & ((((133693440 as i32)) as u32)))) >> (((19 as i32)) as u32));
    (*(hw_param)).gsi_sdma_n_int = ((((val) & ((((458752 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(hw_param)).gsi_use_sdma = ((((val) & ((((32768 as i32)) as u32)))) >> (((15 as i32)) as u32));
    (*(hw_param)).gsi_use_inter_ee = ((((val) & ((2147483648 as u32)))) >> (((31 as i32)) as u32));
    (*(hw_param)).gsi_use_rd_wr_eng = ((((val) & ((((1073741824 as i32)) as u32)))) >> (((30 as i32)) as u32));
}

// source line 639
unsafe extern "C" fn gsireg_parse_hw_param4_v3_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut hw_param: *mut gsihal_reg_hw_param4 = ((fields) as *mut gsihal_reg_hw_param4);
    (*(hw_param)).gsi_iram_protcol_cnt = ((((val) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(hw_param)).gsi_num_ev_per_ee = ((val) & ((((255 as i32)) as u32)));
}

// source line 653
unsafe extern "C" fn gsireg_parse_gsi_status(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut gsi_status: *mut gsihal_reg_gsi_status = ((fields) as *mut gsihal_reg_gsi_status);
    (*(gsi_status)).enabled = ((((val) & ((((1 as i32)) as u32)))) as u8);
}

// source line 664
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_1(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_1 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_1);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).r_length) & ((((65535 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 675
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_1_v2_9(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_1 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_1);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).r_length) & ((((1048575 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 686
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_1_v3_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_1 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_1);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).r_length) & ((((16777215 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 697
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_2(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_2 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_2);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).r_base_addr_lsbs) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 708
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_3(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_3 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_3);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).r_base_addr_msbs) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 719
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_8(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_8 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_8);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ctxt)).int_mod_cnt) << (((24 as i32)) as u32))) & ((4278190080 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ctxt)).int_modc) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).int_modt) & ((((65535 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 736
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_9(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_9 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_9);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).intvec) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 747
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_10(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_10 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_10);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).msi_addr_lsb) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 758
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_11(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_11 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_11);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).msi_addr_msb) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 769
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_12(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_12 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_12);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).rp_update_addr_lsb) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 780
unsafe extern "C" fn gsireg_construct_ev_ch_k_cntxt_13(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ctxt: *mut gsihal_reg_ev_ch_k_cntxt_13 = ((fields) as *mut gsihal_reg_ev_ch_k_cntxt_13);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ctxt)).rp_update_addr_msb) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 791
unsafe extern "C" fn gsireg_construct_ev_ch_k_doorbell_1(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut db: *mut gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1 = ((fields) as *mut gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(db)).write_ptr_msb) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 802
unsafe extern "C" fn gsireg_construct_ee_n_ev_ch_cmd(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ev_ch_cmd: *mut gsihal_reg_ee_n_ev_ch_cmd = ((fields) as *mut gsihal_reg_ee_n_ev_ch_cmd);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ev_ch_cmd)).opcode) << (((24 as i32)) as u32))) & ((4278190080 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ev_ch_cmd)).chid) & ((((255 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 816
unsafe extern "C" fn gsireg_construct_ee_n_gsi_ch_k_qos(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_qos: *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos = ((fields) as *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(ch_qos)).use_db_eng) != 0))))) as i32)) << (((9 as i32)) as u32))) & ((512 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(ch_qos)).max_prefetch) != 0))))) as i32)) << (((8 as i32)) as u32))) & ((256 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ch_qos)).wrr_weight) & ((((15 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 833
unsafe extern "C" fn gsireg_construct_ee_n_gsi_ch_k_qos_v1_2(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_qos: *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos = ((fields) as *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos);
    gsireg_construct_ee_n_gsi_ch_k_qos(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(ch_qos)).use_escape_buf_only) != 0))))) as i32)) << (((10 as i32)) as u32))) & ((1024 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 846
unsafe extern "C" fn gsireg_construct_ee_n_gsi_ch_k_qos_v2_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_qos: *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos = ((fields) as *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos);
    gsireg_construct_ee_n_gsi_ch_k_qos(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_qos)).empty_lvl_thrshold) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_qos)).prefetch_mode) << (((10 as i32)) as u32))) & ((((15360 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 863
unsafe extern "C" fn gsireg_construct_ee_n_gsi_ch_k_qos_v2_9(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_qos: *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos = ((fields) as *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos);
    gsireg_construct_ee_n_gsi_ch_k_qos_v2_5(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(ch_qos)).db_in_bytes) != 0))))) as i32)) << (((24 as i32)) as u32))) & ((16777216 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 876
unsafe extern "C" fn gsireg_construct_ee_n_gsi_ch_k_qos_v3_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_qos: *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos = ((fields) as *mut gsihal_reg_gsi_ee_n_gsi_ch_k_qos);
    gsireg_construct_ee_n_gsi_ch_k_qos_v2_9(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(ch_qos)).low_latency_en) != 0))))) as i32)) << (((25 as i32)) as u32))) & ((33554432 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 889
unsafe extern "C" fn gsireg_construct_ch_k_cntxt_0_common(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_cntxt: *mut gsihal_reg_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ch_k_cntxt_0);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_cntxt)).element_size) << (((24 as i32)) as u32))) & ((4278190080 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_cntxt)).chstate) << (((20 as i32)) as u32))) & ((((15728640 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 903
unsafe extern "C" fn gsireg_construct_ch_k_cntxt_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_cntxt: *mut gsihal_reg_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ch_k_cntxt_0);
    gsireg_construct_ch_k_cntxt_0_common(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_cntxt)).erindex) << (((14 as i32)) as u32))) & ((((507904 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_cntxt)).chid) << (((8 as i32)) as u32))) & ((((7936 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_cntxt)).ee) << (((4 as i32)) as u32))) & ((((240 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(ch_cntxt)).chtype_dir) != 0))))) as i32)) << (((3 as i32)) as u32))) & ((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ch_cntxt)).chtype_protocol) & ((((7 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 928
unsafe extern "C" fn gsireg_construct_ch_k_cntxt_0_v2_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_cntxt: *mut gsihal_reg_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ch_k_cntxt_0);
    gsireg_construct_ch_k_cntxt_0(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(ch_cntxt)).chtype_protocol_msb) != 0))))) as i32)) << (((13 as i32)) as u32))) & ((8192 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 941
unsafe extern "C" fn gsireg_construct_ch_k_cntxt_0_v3_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_cntxt: *mut gsihal_reg_ch_k_cntxt_0 = ((fields) as *mut gsihal_reg_ch_k_cntxt_0);
    gsireg_construct_ch_k_cntxt_0_common(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_cntxt)).chid) << (((12 as i32)) as u32))) & ((((1044480 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_cntxt)).ee) << (((8 as i32)) as u32))) & ((((3840 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(ch_cntxt)).chtype_dir) != 0))))) as i32)) << (((7 as i32)) as u32))) & ((128 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ch_cntxt)).chtype_protocol) & ((((127 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 963
unsafe extern "C" fn gsireg_construct_ch_k_cntxt_1(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_cntxt: *mut gsihal_reg_ch_k_cntxt_1 = ((fields) as *mut gsihal_reg_ch_k_cntxt_1);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ch_cntxt)).r_length) & ((((65535 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 974
unsafe extern "C" fn gsireg_construct_ch_k_cntxt_1_v2_9(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_cntxt: *mut gsihal_reg_ch_k_cntxt_1 = ((fields) as *mut gsihal_reg_ch_k_cntxt_1);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ch_cntxt)).r_length) & ((((1048575 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 985
unsafe extern "C" fn gsireg_construct_ch_k_cntxt_1_v3_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ch_cntxt: *mut gsihal_reg_ch_k_cntxt_1 = ((fields) as *mut gsihal_reg_ch_k_cntxt_1);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ch_cntxt)).r_length) & ((((16777215 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ch_cntxt)).erindex) << (((24 as i32)) as u32))) & ((4278190080 as u32))))); *__lp = __nv; __nv };
}

// source line 999
unsafe extern "C" fn gsireg_construct_ee_n_gsi_ch_cmd(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ev_ch_cmd: *mut gsihal_reg_ee_n_gsi_ch_cmd = ((fields) as *mut gsihal_reg_ee_n_gsi_ch_cmd);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ev_ch_cmd)).opcode) << (((24 as i32)) as u32))) & ((4278190080 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ev_ch_cmd)).chid) & ((((255 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1013
unsafe extern "C" fn gsireg_construct_gsi_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut gsi_cfg: *mut gsihal_reg_gsi_cfg = ((fields) as *mut gsihal_reg_gsi_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(gsi_cfg)).bp_mtrix_disable) != 0))))) as i32)) << (((5 as i32)) as u32))) & ((32 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(gsi_cfg)).gsi_pwr_clps) != 0))))) as i32)) << (((4 as i32)) as u32))) & ((16 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(gsi_cfg)).uc_is_mcs) != 0))))) as i32)) << (((3 as i32)) as u32))) & ((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(gsi_cfg)).double_mcs_clk_freq) != 0))))) as i32)) << (((2 as i32)) as u32))) & ((4 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(gsi_cfg)).mcs_enable) != 0))))) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!(((*(gsi_cfg)).gsi_enable) != 0))))) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 1039
unsafe extern "C" fn gsireg_construct_gsi_cfg_v2_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut gsi_cfg: *mut gsihal_reg_gsi_cfg = ((fields) as *mut gsihal_reg_gsi_cfg);
    gsireg_construct_gsi_cfg(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(gsi_cfg)).sleep_clk_div) << (((8 as i32)) as u32))) & ((((3840 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1051
unsafe extern "C" fn gsireg_construct_gsi_ee_generic_cmd(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut cmd: *mut gsihal_reg_gsi_ee_generic_cmd = ((fields) as *mut gsihal_reg_gsi_ee_generic_cmd);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(cmd)).opcode) & ((((31 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(cmd)).virt_chan_idx) << (((5 as i32)) as u32))) & ((((992 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(cmd)).ee) << (((10 as i32)) as u32))) & ((((15360 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1068
unsafe extern "C" fn gsireg_construct_gsi_ee_generic_cmd_v3_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut cmd: *mut gsihal_reg_gsi_ee_generic_cmd = ((fields) as *mut gsihal_reg_gsi_ee_generic_cmd);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(cmd)).opcode) & ((((31 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(cmd)).virt_chan_idx) << (((5 as i32)) as u32))) & ((((8160 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(cmd)).ee) << (((13 as i32)) as u32))) & ((((122880 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cmd)).prmy_scnd_fc) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32))))); *__lp = __nv; __nv };
}

// source line 1088
unsafe extern "C" fn gsireg_construct_cntxt_gsi_irq_en(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut irq: *mut gsihal_reg_gsi_ee_n_cntxt_gsi_irq = ((fields) as *mut gsihal_reg_gsi_ee_n_cntxt_gsi_irq);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(irq)).gsi_mcs_stack_ovrflow) != 0))))) as i32)) << (((3 as i32)) as u32))) & ((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(irq)).gsi_cmd_fifo_ovrflow) != 0))))) as i32)) << (((2 as i32)) as u32))) & ((4 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(irq)).gsi_bus_error) != 0))))) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!(((*(irq)).gsi_break_point) != 0))))) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 2003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_read_reg_nk(mut reg: u32, mut n: u32, mut k: u32) -> u32 {
    let mut offset: u32 = 0 as u32;
    if (!(!(gsihal_ctx).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d gsihal_ctx mpt initialized\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2008 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d gsihal_ctx mpt initialized\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2008 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d gsihal_ctx mpt initialized\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2008 as i32));
                    }
                }
            }
        }
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    if ((reg) >= ((((150 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2013 as i32), reg);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2013 as i32), reg);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2013 as i32), reg);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_49();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d read %s k=%u n=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2019 as i32), gsihal_reg_name_str(reg), k, n);
                }
            }
        }
    }
    offset = ((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2023 as i32), gsihal_reg_name_str(reg));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2023 as i32), gsihal_reg_name_str(reg));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk\0".as_ptr()) as *const u8), (2023 as i32), gsihal_reg_name_str(reg));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_50();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).k_ofst).wrapping_mul(k))); offset = __nv; __nv };
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    return readl_relaxed(((((((*(gsihal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 2036
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_write_reg_nk(mut reg: u32, mut n: u32, mut k: u32, mut val: u32) {
    let mut offset: u32 = 0 as u32;
    if ((reg) >= ((((150 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk\0".as_ptr()) as *const u8), (2041 as i32), reg);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk\0".as_ptr()) as *const u8), (2041 as i32), reg);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk\0".as_ptr()) as *const u8), (2041 as i32), reg);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_51();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d write to %s k=%u n=%u val=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk\0".as_ptr()) as *const u8), (2047 as i32), gsihal_reg_name_str(reg), k, n, val);
                }
            }
        }
    }
    offset = ((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk\0".as_ptr()) as *const u8), (2051 as i32), gsihal_reg_name_str(reg));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk\0".as_ptr()) as *const u8), (2051 as i32), gsihal_reg_name_str(reg));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk\0".as_ptr()) as *const u8), (2051 as i32), gsihal_reg_name_str(reg));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_52();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).k_ofst).wrapping_mul(k))); offset = __nv; __nv };
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    { {
    {
    }
    core::arch::asm!("dmb oshst", options(nostack));
}
writel_relaxed(val, ((((((*(gsihal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 2065
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_write_reg_fields(mut reg: u32, mut fields: *const core::ffi::c_void) {
    let mut val: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    if (!(!(fields).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2071 as i32), fields);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2071 as i32), fields);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2071 as i32), fields);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_53();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    if ((reg) >= ((((150 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2077 as i32), reg);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2077 as i32), reg);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2077 as i32), reg);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_54();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d write to %s after constructing it\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2083 as i32), gsihal_reg_name_str(reg));
                }
            }
        }
    }
    offset = ((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2087 as i32), gsihal_reg_name_str(reg));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2087 as i32), gsihal_reg_name_str(reg));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_fields\0".as_ptr()) as *const u8), (2087 as i32), gsihal_reg_name_str(reg));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_55();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    ((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).construct).unwrap_unchecked())(reg, fields, (((&raw mut (val))) as *mut u32));
    { {
    {
    }
    core::arch::asm!("dmb oshst", options(nostack));
}
writel_relaxed(val, ((((((*(gsihal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 2099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_read_reg_fields(mut reg: u32, mut fields: *mut core::ffi::c_void) -> u32 {
    let mut val: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    if (!(!(fields).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2105 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2105 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2105 as i32));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_56();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if ((reg) >= ((((150 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2111 as i32), reg);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2111 as i32), reg);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2111 as i32), reg);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_57();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d read from %s and parse it\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2117 as i32), gsihal_reg_name_str(reg));
                }
            }
        }
    }
    offset = ((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2121 as i32), gsihal_reg_name_str(reg));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2121 as i32), gsihal_reg_name_str(reg));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_fields\0".as_ptr()) as *const u8), (2121 as i32), gsihal_reg_name_str(reg));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_58();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    val = readl_relaxed(((((((*(gsihal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    ((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).parse).unwrap_unchecked())(reg, fields, val);
    return val;
}

// source line 2134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_write_reg_n_fields(mut reg: u32, mut n: u32, mut fields: *const core::ffi::c_void) {
    let mut val: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    if (!(!(fields).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2141 as i32), fields);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2141 as i32), fields);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2141 as i32), fields);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_59();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    if ((reg) >= ((((150 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2147 as i32), reg);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2147 as i32), reg);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2147 as i32), reg);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_60();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d write to %s n=%u after constructing it\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2153 as i32), gsihal_reg_name_str(reg), n);
                }
            }
        }
    }
    offset = ((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2157 as i32), gsihal_reg_name_str(reg));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2157 as i32), gsihal_reg_name_str(reg));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_n_fields\0".as_ptr()) as *const u8), (2157 as i32), gsihal_reg_name_str(reg));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_61();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    ((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).construct).unwrap_unchecked())(reg, fields, (((&raw mut (val))) as *mut u32));
    { {
    {
    }
    core::arch::asm!("dmb oshst", options(nostack));
}
writel_relaxed(val, ((((((*(gsihal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 2170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_read_reg_n_fields(mut reg: u32, mut n: u32, mut fields: *mut core::ffi::c_void) -> u32 {
    let mut val: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    if (!(!(fields).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2176 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2176 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2176 as i32));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_62();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if ((reg) >= ((((150 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2182 as i32), reg);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2182 as i32), reg);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2182 as i32), reg);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_63();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d read from %s n=%u and parse it\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2188 as i32), gsihal_reg_name_str(reg), n);
                }
            }
        }
    }
    offset = ((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2192 as i32), gsihal_reg_name_str(reg));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2192 as i32), gsihal_reg_name_str(reg));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_n_fields\0".as_ptr()) as *const u8), (2192 as i32), gsihal_reg_name_str(reg));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_64();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    val = readl_relaxed(((((((*(gsihal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    ((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).parse).unwrap_unchecked())(reg, fields, val);
    return val;
}

// source line 2206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_read_reg_nk_fields(mut reg: u32, mut n: u32, mut k: u32, mut fields: *mut core::ffi::c_void) -> u32 {
    let mut val: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    if (!(!(fields).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2213 as i32));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2213 as i32));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2213 as i32));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_65();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if ((reg) >= ((((150 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2219 as i32), reg);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2219 as i32), reg);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2219 as i32), reg);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_66();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d read from %s n=%u k= %u and parse it\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2225 as i32), gsihal_reg_name_str(reg), n, k);
                }
            }
        }
    }
    offset = ((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2229 as i32), gsihal_reg_name_str(reg));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2229 as i32), gsihal_reg_name_str(reg));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_read_reg_nk_fields\0".as_ptr()) as *const u8), (2229 as i32), gsihal_reg_name_str(reg));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_67();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).k_ofst).wrapping_mul(k))); offset = __nv; __nv };
    val = readl_relaxed(((((((*(gsihal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    ((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).parse).unwrap_unchecked())(reg, fields, val);
    return val;
}

// source line 2244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_write_reg_nk_fields(mut reg: u32, mut n: u32, mut k: u32, mut fields: *const core::ffi::c_void) {
    let mut val: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    if (!(!(fields).is_null())) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2251 as i32), fields);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2251 as i32), fields);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2251 as i32), fields);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_68();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    if ((reg) >= ((((150 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2257 as i32), reg);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2257 as i32), reg);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2257 as i32), reg);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_69();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d write to %s n=%u after constructing it\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2263 as i32), gsihal_reg_name_str(reg), n);
                }
            }
        }
    }
    offset = ((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2267 as i32), gsihal_reg_name_str(reg));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2267 as i32), gsihal_reg_name_str(reg));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_write_reg_nk_fields\0".as_ptr()) as *const u8), (2267 as i32), gsihal_reg_name_str(reg));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_70();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).k_ofst).wrapping_mul(k))); offset = __nv; __nv };
    ((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).construct).unwrap_unchecked())(reg, fields, (((&raw mut (val))) as *mut u32));
    { {
    {
    }
    core::arch::asm!("dmb oshst", options(nostack));
}
writel_relaxed(val, ((((((*(gsihal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
 };
}

// source line 2281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_get_reg_nk_ofst(mut reg: u32, mut n: u32, mut k: u32) -> u32 {
    let mut offset: u32 = 0 as u32;
    if ((reg) >= ((((150 as i32)) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_get_reg_nk_ofst\0".as_ptr()) as *const u8), (2286 as i32), reg);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_get_reg_nk_ofst\0".as_ptr()) as *const u8), (2286 as i32), reg);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_get_reg_nk_ofst\0".as_ptr()) as *const u8), (2286 as i32), reg);
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_71();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d get offset of %s k=%u n=%u\n\0".as_ptr()) as *const u8), ((b"gsihal_get_reg_nk_ofst\0".as_ptr()) as *const u8), (2292 as i32), gsihal_reg_name_str(reg), k, n);
                }
            }
        }
    }
    offset = ((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d Access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_get_reg_nk_ofst\0".as_ptr()) as *const u8), (2296 as i32), gsihal_reg_name_str(reg));
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d Access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_get_reg_nk_ofst\0".as_ptr()) as *const u8), (2296 as i32), gsihal_reg_name_str(reg));
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"gsihal_get_reg_nk_ofst\0".as_ptr()) as *const u8), (2296 as i32), gsihal_reg_name_str(reg));
                    }
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_72();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset(((*(gsihal_ctx)).gsi_ver) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((reg) as isize))).k_ofst).wrapping_mul(k))); offset = __nv; __nv };
    return offset;
}

// source line 2313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_get_bit_map_array_size() -> u32 {
    return (((1 as i32)) as u32);
}

// source line 2321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_read_ch_reg(mut reg: u32, mut ch_num: u32) -> u32 {
    return gsihal_read_reg_n(reg, ((ch_num) >> (((5 as i32)) as u32)));
}

// source line 2329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_test_ch_bit(mut reg_val: u32, mut ch_num: u32) -> bool {
    return (!((!((((reg_val) & ((((((1 as i32)) << ((((ch_num).wrapping_sub(((((ch_num) >> (((5 as i32)) as u32))) << (((5 as i32)) as u32))))) as u32))) as u32)))) != 0))));
}

// source line 2337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_get_ch_bit(mut ch_num: u32) -> u32 {
    return (((((1 as i32)) << ((((ch_num).wrapping_sub(((((ch_num) >> (((5 as i32)) as u32))) << (((5 as i32)) as u32))))) as u32))) as u32);
}

// source line 2345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_get_ch_reg_idx(mut ch_num: u32) -> u32 {
    return ((ch_num) >> (((5 as i32)) as u32));
}

// source line 2353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_get_ch_reg_mask(mut ch_num: u32) -> u32 {
    return (((((1 as i32)) << ((((ch_num).wrapping_sub(((((ch_num) >> (((5 as i32)) as u32))) << (((5 as i32)) as u32))))) as u32))) as u32);
}

// source line 2361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_get_ch_reg_offset(mut reg: u32, mut ch_num: u32) -> u32 {
    return gsihal_get_reg_nk_ofst(reg, (0 as u32), ((ch_num) >> (((5 as i32)) as u32)));
}

// source line 2369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_get_ch_reg_n_offset(mut reg: u32, mut n: u32, mut ch_num: u32) -> u32 {
    return gsihal_get_reg_nk_ofst(reg, ((ch_num) >> (((5 as i32)) as u32)), n);
}

// source line 2377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_write_ch_bit_map_reg_n(mut reg: u32, mut n: u32, mut ch_num: u32, mut mask: u32) {
    gsihal_write_reg_nk(reg, n, ((ch_num) >> (((5 as i32)) as u32)), mask);
}

// source line 2386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_write_set_ch_bit_map_reg_n(mut reg: u32, mut n: u32, mut ch_num: u32) {
    gsihal_write_reg_nk(reg, n, ((ch_num) >> (((5 as i32)) as u32)), (((((1 as i32)) << ((((ch_num).wrapping_sub(((((ch_num) >> (((5 as i32)) as u32))) << (((5 as i32)) as u32))))) as u32))) as u32));
}

// source line 2396
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_get_inst_ram_size() -> u64 {
    let mut maxn: u64 = 0 as u64;
    let mut size: u64 = 0 as u64;
    match (((*(gsihal_ctx)).gsi_ver) as i128) {
        1 | 2 | 3 => '__kf_sw_1: {
            maxn = (((4095 as i32)) as u64);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            maxn = (((6143 as i32)) as u64);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            maxn = (((4095 as i32)) as u64);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            maxn = (((8191 as i32)) as u64);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            maxn = (((5119 as i32)) as u64);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            maxn = (((6143 as i32)) as u64);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            maxn = (((8255 as i32)) as u64);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            maxn = (((6207 as i32)) as u64);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d GSI version is not supported %d\n\0".as_ptr()) as *const u8), ((b"gsihal_get_inst_ram_size\0".as_ptr()) as *const u8), (2432 as i32), (*(gsihal_ctx)).gsi_ver);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d GSI version is not supported %d\n\0".as_ptr()) as *const u8), ((b"gsihal_get_inst_ram_size\0".as_ptr()) as *const u8), (2432 as i32), (*(gsihal_ctx)).gsi_ver);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d GSI version is not supported %d\n\0".as_ptr()) as *const u8), ((b"gsihal_get_inst_ram_size\0".as_ptr()) as *const u8), (2432 as i32), (*(gsihal_ctx)).gsi_ver);
                        }
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_73();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return (0 as u64);
        },
    }
    size = (((((4 as i32)) as u64)).wrapping_mul(((maxn).wrapping_add((((1 as i32)) as u64)))));
    return size;
}

// source line 2441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_reg_init(mut gsi_ver: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut zero_obj: gsihal_reg_obj = core::mem::zeroed::<gsihal_reg_obj>();
    {
        {  };
        if !(gsi_ctx).is_null() {
            {
                if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                    ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d Entry - GSI ver = %d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2447 as i32), gsi_ver);
                }
            }
        }
    }
    if ((((gsi_ver) < ((((1 as i32)) as u32)))) || (((gsi_ver) >= ((((14 as i32)) as u32))))) {
        {
            { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d invalid GSI HW type (%d)\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2450 as i32), gsi_ver);
 };
            if !(gsi_ctx).is_null() {
                {
                    if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d invalid GSI HW type (%d)\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2450 as i32), gsi_ver);
                    }
                }
                {
                    if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                        ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d invalid GSI HW type (%d)\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2450 as i32), gsi_ver);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (zero_obj))) as *mut gsihal_reg_obj)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (gsi_ver))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((150 as i32)))) { break '__kf_loop_2; }
                    if (!((memcmp((((((((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((j) as isize))) as *mut gsihal_reg_obj)) as *const core::ffi::c_void), (((((&raw mut (zero_obj))) as *mut gsihal_reg_obj)) as *const core::ffi::c_void), (32u64))) != 0)) {
                        memcpy((((((((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((j) as isize))) as *mut gsihal_reg_obj)) as *mut core::ffi::c_void), (((((((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset((i) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((j) as isize))) as *mut gsihal_reg_obj)) as *const core::ffi::c_void), (32u64));
                    } else {
                        if ((((j) != ((117 as i32)))) && ((!((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((j) as isize))).offset) != 0)))) {
                            {
                                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d reg=%s with zero offset gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2470 as i32), gsihal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
 };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d reg=%s with zero offset gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2470 as i32), gsihal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d reg=%s with zero offset gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2470 as i32), gsihal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                        }
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_74();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                        if (!((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((j) as isize))).construct).is_some())) {
                            {
                                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d reg=%s with NULL construct func gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2476 as i32), gsihal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
 };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d reg=%s with NULL construct func gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2476 as i32), gsihal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d reg=%s with NULL construct func gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2476 as i32), gsihal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                        }
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_75();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                        if (!((((*((((((((&raw mut (gsihal_reg_objs))) as *mut [gsihal_reg_obj; 150])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut gsihal_reg_obj)).wrapping_offset((j) as isize))).parse).is_some())) {
                            {
                                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d reg=%s with NULL parse func gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2482 as i32), gsihal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
 };
                                if !(gsi_ctx).is_null() {
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d reg=%s with NULL parse func gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2482 as i32), gsihal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                        }
                                    }
                                    {
                                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d reg=%s with NULL parse func gsi_ver=%d\n\0".as_ptr()) as *const u8), ((b"gsihal_reg_init\0".as_ptr()) as *const u8), (2482 as i32), gsihal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                        }
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_gsim_gsihal_reg_76();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_check_ring_length_valid(mut r_len: u32, mut elem_size: u32) -> bool {
    if (((*(gsihal_ctx)).gsi_ver) >= ((((10 as i32)) as u32))) {
        if (((r_len) & ((((!((16777215 as i32)))) as u32)))) != 0 {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params ring_len %u is out of bounds\n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2498 as i32), r_len);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params ring_len %u is out of bounds\n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2498 as i32), r_len);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params ring_len %u is out of bounds\n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2498 as i32), r_len);
                        }
                    }
                }
            }
            return ((0 as i32)) != 0;
        }
        if (({ let __a: u32 = r_len; let __b: u32 = elem_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) >= ((((65536 as i32)) as u32))) {
            {
                { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params ring_len %u / re_size %u > 64k elements \n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2503 as i32), r_len, elem_size);
 };
                if !(gsi_ctx).is_null() {
                    {
                        if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params ring_len %u / re_size %u > 64k elements \n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2503 as i32), r_len, elem_size);
                        }
                    }
                    {
                        if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                            ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params ring_len %u / re_size %u > 64k elements \n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2503 as i32), r_len, elem_size);
                        }
                    }
                }
            }
            return ((0 as i32)) != 0;
        }
    } else {
        if (((*(gsihal_ctx)).gsi_ver) >= ((((8 as i32)) as u32))) {
            if (((r_len) & ((((!((1048575 as i32)))) as u32)))) != 0 {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params ring_len %u is out of bounds\n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2508 as i32), r_len);
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params ring_len %u is out of bounds\n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2508 as i32), r_len);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params ring_len %u is out of bounds\n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2508 as i32), r_len);
                            }
                        }
                    }
                }
                return ((0 as i32)) != 0;
            }
        } else {
            if (((r_len) & ((((!((65535 as i32)))) as u32)))) != 0 {
                {
                    { {
}
_dev_err((((*(gsi_ctx)).dev) as *const device), ((b"%s:%d bad params ring_len %u is out of bounds\n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2513 as i32), r_len);
 };
                    if !(gsi_ctx).is_null() {
                        {
                            if !((*(gsi_ctx)).ipc_logbuf).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf, ((b"%s:%d bad params ring_len %u is out of bounds\n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2513 as i32), r_len);
                            }
                        }
                        {
                            if !((*(gsi_ctx)).ipc_logbuf_low).is_null() {
                                ipc_log_string((*(gsi_ctx)).ipc_logbuf_low, ((b"%s:%d bad params ring_len %u is out of bounds\n\0".as_ptr()) as *const u8), ((b"gsihal_check_ring_length_valid\0".as_ptr()) as *const u8), (2513 as i32), r_len);
                            }
                        }
                    }
                }
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 2524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsihal_get_glob_irq_en_gp_int1_mask() -> u32 {
    return (((2 as i32)) as u32);
}

