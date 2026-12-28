// ===========================================================================
// LAYER 1: Module Core Logic — ipahal_reg
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipahal/ipahal_reg.c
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
    pub static mut ipareg_name_to_str: [*const u8; 166] = unsafe { { let mut __init: [*const u8; 166] = core::mem::zeroed();
__init[0] = ((b"IPA_ROUTE\0".as_ptr()) as *const u8);
__init[1] = ((b"IPA_IRQ_STTS_EE_n\0".as_ptr()) as *const u8);
__init[2] = ((b"IPA_IRQ_EN_EE_n\0".as_ptr()) as *const u8);
__init[3] = ((b"IPA_IRQ_CLR_EE_n\0".as_ptr()) as *const u8);
__init[4] = ((b"IPA_SUSPEND_IRQ_INFO_EE_n\0".as_ptr()) as *const u8);
__init[5] = ((b"IPA_SUSPEND_IRQ_EN_EE_n\0".as_ptr()) as *const u8);
__init[6] = ((b"IPA_SUSPEND_IRQ_CLR_EE_n\0".as_ptr()) as *const u8);
__init[7] = ((b"IPA_HOLB_DROP_IRQ_INFO_EE_n\0".as_ptr()) as *const u8);
__init[8] = ((b"IPA_HOLB_DROP_IRQ_EN_EE_n\0".as_ptr()) as *const u8);
__init[9] = ((b"IPA_HOLB_DROP_IRQ_CLR_EE_n\0".as_ptr()) as *const u8);
__init[10] = ((b"IPA_BCR\0".as_ptr()) as *const u8);
__init[11] = ((b"IPA_ENABLED_PIPES\0".as_ptr()) as *const u8);
__init[12] = ((b"IPA_VERSION\0".as_ptr()) as *const u8);
__init[13] = ((b"IPA_TAG_TIMER\0".as_ptr()) as *const u8);
__init[14] = ((b"IPA_NAT_TIMER\0".as_ptr()) as *const u8);
__init[15] = ((b"IPA_COMP_HW_VERSION\0".as_ptr()) as *const u8);
__init[16] = ((b"IPA_COMP_CFG\0".as_ptr()) as *const u8);
__init[17] = ((b"IPA_STATE_TX_WRAPPER\0".as_ptr()) as *const u8);
__init[18] = ((b"IPA_STATE_TX1\0".as_ptr()) as *const u8);
__init[19] = ((b"IPA_STATE_FETCHER\0".as_ptr()) as *const u8);
__init[20] = ((b"IPA_STATE_FETCHER_MASK\0".as_ptr()) as *const u8);
__init[21] = ((b"IPA_STATE_FETCHER_MASK_0\0".as_ptr()) as *const u8);
__init[22] = ((b"IPA_STATE_FETCHER_MASK_1\0".as_ptr()) as *const u8);
__init[23] = ((b"IPA_STATE_DFETCHER\0".as_ptr()) as *const u8);
__init[24] = ((b"IPA_STATE_ACL\0".as_ptr()) as *const u8);
__init[25] = ((b"IPA_STATE\0".as_ptr()) as *const u8);
__init[26] = ((b"IPA_STATE_RX_ACTIVE\0".as_ptr()) as *const u8);
__init[27] = ((b"IPA_STATE_TX0\0".as_ptr()) as *const u8);
__init[28] = ((b"IPA_STATE_TSP\0".as_ptr()) as *const u8);
__init[29] = ((b"IPA_STATE_AGGR_ACTIVE\0".as_ptr()) as *const u8);
__init[30] = ((b"IPA_COUNTER_CFG\0".as_ptr()) as *const u8);
__init[31] = ((b"IPA_STATE_GSI_TLV\0".as_ptr()) as *const u8);
__init[32] = ((b"IPA_STATE_GSI_AOS\0".as_ptr()) as *const u8);
__init[33] = ((b"IPA_STATE_GSI_IF\0".as_ptr()) as *const u8);
__init[34] = ((b"IPA_STATE_GSI_SKIP\0".as_ptr()) as *const u8);
__init[35] = ((b"IPA_STATE_GSI_IF_CONS\0".as_ptr()) as *const u8);
__init[36] = ((b"IPA_STATE_DPL_FIFO\0".as_ptr()) as *const u8);
__init[37] = ((b"IPA_STATE_COAL_MASTER\0".as_ptr()) as *const u8);
__init[38] = ((b"IPA_GENERIC_RAM_ARBITER_PRIORITY\0".as_ptr()) as *const u8);
__init[39] = ((b"IPA_STATE_NLO_AGGR\0".as_ptr()) as *const u8);
__init[40] = ((b"IPA_STATE_COAL_MASTER_1\0".as_ptr()) as *const u8);
__init[41] = ((b"IPA_ENDP_INIT_HDR_n\0".as_ptr()) as *const u8);
__init[42] = ((b"IPA_ENDP_INIT_HDR_EXT_n\0".as_ptr()) as *const u8);
__init[43] = ((b"IPA_ENDP_INIT_AGGR_n\0".as_ptr()) as *const u8);
__init[44] = ((b"IPA_AGGR_FORCE_CLOSE\0".as_ptr()) as *const u8);
__init[45] = ((b"IPA_ENDP_INIT_ROUTE_n\0".as_ptr()) as *const u8);
__init[46] = ((b"IPA_ENDP_INIT_MODE_n\0".as_ptr()) as *const u8);
__init[47] = ((b"IPA_ENDP_INIT_NAT_n\0".as_ptr()) as *const u8);
__init[48] = ((b"IPA_ENDP_INIT_CONN_TRACK_n\0".as_ptr()) as *const u8);
__init[49] = ((b"IPA_ENDP_INIT_CTRL_n\0".as_ptr()) as *const u8);
__init[50] = ((b"IPA_ENDP_INIT_CTRL_SCND_n\0".as_ptr()) as *const u8);
__init[51] = ((b"IPA_ENDP_INIT_CTRL_STATUS_n\0".as_ptr()) as *const u8);
__init[52] = ((b"IPA_ENDP_INIT_HOL_BLOCK_EN_n\0".as_ptr()) as *const u8);
__init[53] = ((b"IPA_ENDP_INIT_HOL_BLOCK_TIMER_n\0".as_ptr()) as *const u8);
__init[54] = ((b"IPA_ENDP_INIT_DEAGGR_n\0".as_ptr()) as *const u8);
__init[55] = ((b"IPA_ENDP_INIT_SEQ_n\0".as_ptr()) as *const u8);
__init[56] = ((b"IPA_DEBUG_CNT_REG_n\0".as_ptr()) as *const u8);
__init[57] = ((b"IPA_ENDP_INIT_CFG_n\0".as_ptr()) as *const u8);
__init[58] = ((b"IPA_IRQ_EE_UC_n\0".as_ptr()) as *const u8);
__init[59] = ((b"IPA_ENDP_INIT_HDR_METADATA_MASK_n\0".as_ptr()) as *const u8);
__init[60] = ((b"IPA_ENDP_INIT_HDR_METADATA_n\0".as_ptr()) as *const u8);
__init[61] = ((b"IPA_ENDP_INIT_PROD_CFG_n\0".as_ptr()) as *const u8);
__init[62] = ((b"IPA_ENDP_INIT_RSRC_GRP_n\0".as_ptr()) as *const u8);
__init[63] = ((b"IPA_SHARED_MEM_SIZE\0".as_ptr()) as *const u8);
__init[64] = ((b"IPA_SW_AREA_RAM_DIRECT_ACCESS_n\0".as_ptr()) as *const u8);
__init[65] = ((b"IPA_DEBUG_CNT_CTRL_n\0".as_ptr()) as *const u8);
__init[66] = ((b"IPA_UC_MAILBOX_m_n\0".as_ptr()) as *const u8);
__init[67] = ((b"IPA_FILT_ROUT_HASH_FLUSH\0".as_ptr()) as *const u8);
__init[68] = ((b"IPA_FILT_ROUT_HASH_EN\0".as_ptr()) as *const u8);
__init[69] = ((b"IPA_SINGLE_NDP_MODE\0".as_ptr()) as *const u8);
__init[70] = ((b"IPA_QCNCM\0".as_ptr()) as *const u8);
__init[71] = ((b"IPA_SYS_PKT_PROC_CNTXT_BASE\0".as_ptr()) as *const u8);
__init[72] = ((b"IPA_LOCAL_PKT_PROC_CNTXT_BASE\0".as_ptr()) as *const u8);
__init[73] = ((b"IPA_ENDP_STATUS_n\0".as_ptr()) as *const u8);
__init[74] = ((b"IPA_ENDP_YELLOW_RED_MARKER_CFG_n\0".as_ptr()) as *const u8);
__init[75] = ((b"IPA_ENDP_FILTER_ROUTER_HSH_CFG_n\0".as_ptr()) as *const u8);
__init[76] = ((b"IPA_SRC_RSRC_GRP_01_RSRC_TYPE_n\0".as_ptr()) as *const u8);
__init[77] = ((b"IPA_SRC_RSRC_GRP_23_RSRC_TYPE_n\0".as_ptr()) as *const u8);
__init[78] = ((b"IPA_SRC_RSRC_GRP_45_RSRC_TYPE_n\0".as_ptr()) as *const u8);
__init[79] = ((b"IPA_SRC_RSRC_GRP_67_RSRC_TYPE_n\0".as_ptr()) as *const u8);
__init[80] = ((b"IPA_DST_RSRC_GRP_01_RSRC_TYPE_n\0".as_ptr()) as *const u8);
__init[81] = ((b"IPA_DST_RSRC_GRP_23_RSRC_TYPE_n\0".as_ptr()) as *const u8);
__init[82] = ((b"IPA_DST_RSRC_GRP_45_RSRC_TYPE_n\0".as_ptr()) as *const u8);
__init[83] = ((b"IPA_DST_RSRC_GRP_67_RSRC_TYPE_n\0".as_ptr()) as *const u8);
__init[84] = ((b"IPA_RSRC_GRP_CFG\0".as_ptr()) as *const u8);
__init[85] = ((b"IPA_RSRC_GRP_CFG_EXT\0".as_ptr()) as *const u8);
__init[86] = ((b"IPA_RX_HPS_CLIENTS_MIN_DEPTH_0\0".as_ptr()) as *const u8);
__init[87] = ((b"IPA_RX_HPS_CLIENTS_MIN_DEPTH_1\0".as_ptr()) as *const u8);
__init[88] = ((b"IPA_RX_HPS_CLIENTS_MAX_DEPTH_0\0".as_ptr()) as *const u8);
__init[89] = ((b"IPA_RX_HPS_CLIENTS_MAX_DEPTH_1\0".as_ptr()) as *const u8);
__init[90] = ((b"IPA_HPS_FTCH_ARB_QUEUE_WEIGHT\0".as_ptr()) as *const u8);
__init[91] = ((b"IPA_QSB_MAX_WRITES\0".as_ptr()) as *const u8);
__init[92] = ((b"IPA_QSB_MAX_READS\0".as_ptr()) as *const u8);
__init[93] = ((b"IPA_TX_CFG\0".as_ptr()) as *const u8);
__init[94] = ((b"IPA_IDLE_INDICATION_CFG\0".as_ptr()) as *const u8);
__init[95] = ((b"IPA_DPS_SEQUENCER_FIRST\0".as_ptr()) as *const u8);
__init[96] = ((b"IPA_DPS_SEQUENCER_LAST\0".as_ptr()) as *const u8);
__init[97] = ((b"IPA_HPS_SEQUENCER_FIRST\0".as_ptr()) as *const u8);
__init[98] = ((b"IPA_HPS_SEQUENCER_LAST\0".as_ptr()) as *const u8);
__init[99] = ((b"IPA_CLKON_CFG\0".as_ptr()) as *const u8);
__init[100] = ((b"IPA_QTIME_TIMESTAMP_CFG\0".as_ptr()) as *const u8);
__init[101] = ((b"IPA_TIMERS_PULSE_GRAN_CFG\0".as_ptr()) as *const u8);
__init[102] = ((b"IPA_TIMERS_XO_CLK_DIV_CFG\0".as_ptr()) as *const u8);
__init[103] = ((b"IPA_STAT_QUOTA_BASE_n\0".as_ptr()) as *const u8);
__init[104] = ((b"IPA_STAT_QUOTA_MASK_n\0".as_ptr()) as *const u8);
__init[105] = ((b"IPA_STAT_TETHERING_BASE_n\0".as_ptr()) as *const u8);
__init[106] = ((b"IPA_STAT_TETHERING_MASK_n\0".as_ptr()) as *const u8);
__init[107] = ((b"IPA_STAT_FILTER_IPV4_BASE\0".as_ptr()) as *const u8);
__init[108] = ((b"IPA_STAT_FILTER_IPV6_BASE\0".as_ptr()) as *const u8);
__init[109] = ((b"IPA_STAT_ROUTER_IPV4_BASE\0".as_ptr()) as *const u8);
__init[110] = ((b"IPA_STAT_ROUTER_IPV6_BASE\0".as_ptr()) as *const u8);
__init[111] = ((b"IPA_STAT_FILTER_IPV4_START_ID\0".as_ptr()) as *const u8);
__init[112] = ((b"IPA_STAT_FILTER_IPV6_START_ID\0".as_ptr()) as *const u8);
__init[113] = ((b"IPA_STAT_ROUTER_IPV4_START_ID\0".as_ptr()) as *const u8);
__init[114] = ((b"IPA_STAT_ROUTER_IPV6_START_ID\0".as_ptr()) as *const u8);
__init[115] = ((b"IPA_STAT_FILTER_IPV4_END_ID\0".as_ptr()) as *const u8);
__init[116] = ((b"IPA_STAT_FILTER_IPV6_END_ID\0".as_ptr()) as *const u8);
__init[117] = ((b"IPA_STAT_ROUTER_IPV4_END_ID\0".as_ptr()) as *const u8);
__init[118] = ((b"IPA_STAT_ROUTER_IPV6_END_ID\0".as_ptr()) as *const u8);
__init[119] = ((b"IPA_STAT_DROP_CNT_BASE_n\0".as_ptr()) as *const u8);
__init[120] = ((b"IPA_STAT_DROP_CNT_MASK_n\0".as_ptr()) as *const u8);
__init[121] = ((b"IPA_SNOC_FEC_EE_n\0".as_ptr()) as *const u8);
__init[122] = ((b"IPA_FEC_ADDR_EE_n\0".as_ptr()) as *const u8);
__init[123] = ((b"IPA_FEC_ADDR_MSB_EE_n\0".as_ptr()) as *const u8);
__init[124] = ((b"IPA_FEC_ATTR_EE_n\0".as_ptr()) as *const u8);
__init[125] = ((b"IPA_ENDP_GSI_CFG1_n\0".as_ptr()) as *const u8);
__init[126] = ((b"IPA_ENDP_GSI_CFG_AOS_n\0".as_ptr()) as *const u8);
__init[127] = ((b"IPA_ENDP_GSI_CFG_TLV_n\0".as_ptr()) as *const u8);
__init[128] = ((b"IPA_COAL_EVICT_LRU\0".as_ptr()) as *const u8);
__init[129] = ((b"IPA_COAL_QMAP_CFG\0".as_ptr()) as *const u8);
__init[130] = ((b"IPA_FLAVOR_0\0".as_ptr()) as *const u8);
__init[131] = ((b"IPA_FLAVOR_9\0".as_ptr()) as *const u8);
__init[132] = ((b"IPA_STATE_AGGR_ACTIVE_n\0".as_ptr()) as *const u8);
__init[133] = ((b"IPA_AGGR_FORCE_CLOSE_n\0".as_ptr()) as *const u8);
__init[134] = ((b"IPA_STAT_QUOTA_MASK_EE_n_REG_k\0".as_ptr()) as *const u8);
__init[135] = ((b"IPA_SUSPEND_IRQ_INFO_EE_n_REG_k\0".as_ptr()) as *const u8);
__init[136] = ((b"IPA_SUSPEND_IRQ_CLR_EE_n_REG_k\0".as_ptr()) as *const u8);
__init[137] = ((b"IPA_SUSPEND_IRQ_EN_EE_n_REG_k\0".as_ptr()) as *const u8);
__init[138] = ((b"IPA_STAT_TETHERING_MASK_EE_n_REG_k\0".as_ptr()) as *const u8);
__init[139] = ((b"IPA_STAT_DROP_CNT_MASK_EE_n_REG_k\0".as_ptr()) as *const u8);
__init[140] = ((b"IPA_FILT_ROUT_CACHE_FLUSH\0".as_ptr()) as *const u8);
__init[141] = ((b"IPA_FILTER_CACHE_CFG_n\0".as_ptr()) as *const u8);
__init[142] = ((b"IPA_ROUTER_CACHE_CFG_n\0".as_ptr()) as *const u8);
__init[143] = ((b"IPA_NAT_UC_EXTERNAL_CFG\0".as_ptr()) as *const u8);
__init[144] = ((b"IPA_NAT_UC_LOCAL_CFG\0".as_ptr()) as *const u8);
__init[145] = ((b"IPA_NAT_UC_SHARED_CFG\0".as_ptr()) as *const u8);
__init[146] = ((b"IPA_CONN_TRACK_UC_EXTERNAL_CFG\0".as_ptr()) as *const u8);
__init[147] = ((b"IPA_CONN_TRACK_UC_LOCAL_CFG\0".as_ptr()) as *const u8);
__init[148] = ((b"IPA_CONN_TRACK_UC_SHARED_CFG\0".as_ptr()) as *const u8);
__init[149] = ((b"IPA_ULSO_CFG_IP_ID_MIN_VALUE_n\0".as_ptr()) as *const u8);
__init[150] = ((b"IPA_ULSO_CFG_IP_ID_MAX_VALUE_n\0".as_ptr()) as *const u8);
__init[151] = ((b"IPA_ENDP_INIT_ULSO_CFG_n\0".as_ptr()) as *const u8);
__init[152] = ((b"IPA_TSP_QM_EXTERNAL_BADDR_LSB\0".as_ptr()) as *const u8);
__init[153] = ((b"IPA_TSP_QM_EXTERNAL_BADDR_MSB\0".as_ptr()) as *const u8);
__init[154] = ((b"IPA_TSP_QM_EXTERNAL_SIZE\0".as_ptr()) as *const u8);
__init[155] = ((b"IPA_TSP_INGRESS_POLICING_CFG\0".as_ptr()) as *const u8);
__init[156] = ((b"IPA_TSP_EGRESS_POLICING_CFG\0".as_ptr()) as *const u8);
__init[157] = ((b"IPA_STAT_TSP_DROP_BASE\0".as_ptr()) as *const u8);
__init[158] = ((b"IPA_STATE_QMNGR_QUEUE_NONEMPTY\0".as_ptr()) as *const u8);
__init[159] = ((b"IPA_RAM_INGRESS_POLICER_DB_BASE_ADDR\0".as_ptr()) as *const u8);
__init[160] = ((b"IPA_RAM_EGRESS_SHAPING_PROD_DB_BASE_ADDR\0".as_ptr()) as *const u8);
__init[161] = ((b"IPA_RAM_EGRESS_SHAPING_TC_DB_BASE_ADDR\0".as_ptr()) as *const u8);
__init[162] = ((b"IPA_COAL_MASTER_CFG\0".as_ptr()) as *const u8);
__init[163] = ((b"IPA_IPV4_NAT_EXC_SUPPRESS_ROUT_TABLE_INDX\0".as_ptr()) as *const u8);
__init[164] = ((b"IPA_IPV6_CONN_TRACK_EXC_SUPPRESS_ROUT_TABLE_INDX\0".as_ptr()) as *const u8);
__init } };
    pub static mut ipahal_reg_objs: [[ipahal_reg_obj; 166]; 26] = unsafe { { let mut __init: [[ipahal_reg_obj; 166]; 26] = core::mem::zeroed();
__init[10][0].construct = Some(ipareg_construct_route);
__init[10][0].parse = Some(ipareg_parse_dummy);
__init[10][0].offset = (((72 as i32)) as u32);
__init[10][0].n_ofst = (0 as u32);
__init[10][0].n_start = (0 as i32);
__init[10][0].n_end = (0 as i32);
__init[10][0].en_print = ((0 as i32)) != 0;
__init[10][0].m_ofst = (0 as u32);
__init[10][1].construct = Some(ipareg_construct_dummy);
__init[10][1].parse = Some(ipareg_parse_dummy);
__init[10][1].offset = (((12296 as i32)) as u32);
__init[10][1].n_ofst = (((4096 as i32)) as u32);
__init[10][1].n_start = (0 as i32);
__init[10][1].n_end = (0 as i32);
__init[10][1].en_print = ((0 as i32)) != 0;
__init[10][1].m_ofst = (0 as u32);
__init[10][2].construct = Some(ipareg_construct_dummy);
__init[10][2].parse = Some(ipareg_parse_dummy);
__init[10][2].offset = (((12300 as i32)) as u32);
__init[10][2].n_ofst = (((4096 as i32)) as u32);
__init[10][2].n_start = (0 as i32);
__init[10][2].n_end = (0 as i32);
__init[10][2].en_print = ((0 as i32)) != 0;
__init[10][2].m_ofst = (0 as u32);
__init[10][3].construct = Some(ipareg_construct_dummy);
__init[10][3].parse = Some(ipareg_parse_dummy);
__init[10][3].offset = (((12304 as i32)) as u32);
__init[10][3].n_ofst = (((4096 as i32)) as u32);
__init[10][3].n_start = (0 as i32);
__init[10][3].n_end = (0 as i32);
__init[10][3].en_print = ((0 as i32)) != 0;
__init[10][3].m_ofst = (0 as u32);
__init[10][4].construct = Some(ipareg_construct_dummy);
__init[10][4].parse = Some(ipareg_parse_dummy);
__init[10][4].offset = (((12440 as i32)) as u32);
__init[10][4].n_ofst = (((4096 as i32)) as u32);
__init[10][4].n_start = (0 as i32);
__init[10][4].n_end = (0 as i32);
__init[10][4].en_print = ((0 as i32)) != 0;
__init[10][4].m_ofst = (0 as u32);
__init[10][10].construct = Some(ipareg_construct_dummy);
__init[10][10].parse = Some(ipareg_parse_dummy);
__init[10][10].offset = (((464 as i32)) as u32);
__init[10][10].n_ofst = (0 as u32);
__init[10][10].n_start = (0 as i32);
__init[10][10].n_end = (0 as i32);
__init[10][10].en_print = ((0 as i32)) != 0;
__init[10][10].m_ofst = (0 as u32);
__init[10][11].construct = Some(ipareg_construct_dummy);
__init[10][11].parse = Some(ipareg_parse_dummy);
__init[10][11].offset = (((56 as i32)) as u32);
__init[10][11].n_ofst = (0 as u32);
__init[10][11].n_start = (0 as i32);
__init[10][11].n_end = (0 as i32);
__init[10][11].en_print = ((0 as i32)) != 0;
__init[10][11].m_ofst = (0 as u32);
__init[10][12].construct = Some(ipareg_construct_dummy);
__init[10][12].parse = Some(ipareg_parse_dummy);
__init[10][12].offset = (((52 as i32)) as u32);
__init[10][12].n_ofst = (0 as u32);
__init[10][12].n_start = (0 as i32);
__init[10][12].n_end = (0 as i32);
__init[10][12].en_print = ((0 as i32)) != 0;
__init[10][12].m_ofst = (0 as u32);
__init[10][13].construct = Some(ipareg_construct_dummy);
__init[10][13].parse = Some(ipareg_parse_dummy);
__init[10][13].offset = (((96 as i32)) as u32);
__init[10][13].n_ofst = (0 as u32);
__init[10][13].n_start = (0 as i32);
__init[10][13].n_end = (0 as i32);
__init[10][13].en_print = ((0 as i32)) != 0;
__init[10][13].m_ofst = (0 as u32);
__init[10][15].construct = Some(ipareg_construct_dummy);
__init[10][15].parse = Some(ipareg_parse_dummy);
__init[10][15].offset = (((48 as i32)) as u32);
__init[10][15].n_ofst = (0 as u32);
__init[10][15].n_start = (0 as i32);
__init[10][15].n_end = (0 as i32);
__init[10][15].en_print = ((0 as i32)) != 0;
__init[10][15].m_ofst = (0 as u32);
__init[10][16].construct = Some(ipareg_construct_comp_cfg);
__init[10][16].parse = Some(ipareg_parse_comp_cfg);
__init[10][16].offset = (((60 as i32)) as u32);
__init[10][16].n_ofst = (0 as u32);
__init[10][16].n_start = (0 as i32);
__init[10][16].n_end = (0 as i32);
__init[10][16].en_print = ((0 as i32)) != 0;
__init[10][16].m_ofst = (0 as u32);
__init[10][29].construct = Some(ipareg_construct_dummy);
__init[10][29].parse = Some(ipareg_parse_dummy);
__init[10][29].offset = (((268 as i32)) as u32);
__init[10][29].n_ofst = (0 as u32);
__init[10][29].n_start = (0 as i32);
__init[10][29].n_end = (0 as i32);
__init[10][29].en_print = ((0 as i32)) != 0;
__init[10][29].m_ofst = (0 as u32);
__init[10][41].construct = Some(ipareg_construct_endp_init_hdr_n);
__init[10][41].parse = Some(ipareg_parse_dummy);
__init[10][41].offset = (((2064 as i32)) as u32);
__init[10][41].n_ofst = (((112 as i32)) as u32);
__init[10][41].n_start = (0 as i32);
__init[10][41].n_end = (0 as i32);
__init[10][41].en_print = ((0 as i32)) != 0;
__init[10][41].m_ofst = (0 as u32);
__init[10][42].construct = Some(ipareg_construct_endp_init_hdr_ext_n);
__init[10][42].parse = Some(ipareg_parse_dummy);
__init[10][42].offset = (((2068 as i32)) as u32);
__init[10][42].n_ofst = (((112 as i32)) as u32);
__init[10][42].n_start = (0 as i32);
__init[10][42].n_end = (0 as i32);
__init[10][42].en_print = ((0 as i32)) != 0;
__init[10][42].m_ofst = (0 as u32);
__init[10][43].construct = Some(ipareg_construct_endp_init_aggr_n);
__init[10][43].parse = Some(ipareg_parse_endp_init_aggr_n);
__init[10][43].offset = (((2084 as i32)) as u32);
__init[10][43].n_ofst = (((112 as i32)) as u32);
__init[10][43].n_start = (0 as i32);
__init[10][43].n_end = (0 as i32);
__init[10][43].en_print = ((0 as i32)) != 0;
__init[10][43].m_ofst = (0 as u32);
__init[10][44].construct = Some(ipareg_construct_dummy);
__init[10][44].parse = Some(ipareg_parse_dummy);
__init[10][44].offset = (((492 as i32)) as u32);
__init[10][44].n_ofst = (0 as u32);
__init[10][44].n_start = (0 as i32);
__init[10][44].n_end = (0 as i32);
__init[10][44].en_print = ((0 as i32)) != 0;
__init[10][44].m_ofst = (0 as u32);
__init[10][45].construct = Some(ipareg_construct_endp_init_route_n);
__init[10][45].parse = Some(ipareg_parse_dummy);
__init[10][45].offset = (((2088 as i32)) as u32);
__init[10][45].n_ofst = (((112 as i32)) as u32);
__init[10][45].n_start = (0 as i32);
__init[10][45].n_end = (0 as i32);
__init[10][45].en_print = ((0 as i32)) != 0;
__init[10][45].m_ofst = (0 as u32);
__init[10][46].construct = Some(ipareg_construct_endp_init_mode_n);
__init[10][46].parse = Some(ipareg_parse_dummy);
__init[10][46].offset = (((2080 as i32)) as u32);
__init[10][46].n_ofst = (((112 as i32)) as u32);
__init[10][46].n_start = (0 as i32);
__init[10][46].n_end = (0 as i32);
__init[10][46].en_print = ((0 as i32)) != 0;
__init[10][46].m_ofst = (0 as u32);
__init[10][47].construct = Some(ipareg_construct_endp_init_nat_n);
__init[10][47].parse = Some(ipareg_parse_dummy);
__init[10][47].offset = (((2060 as i32)) as u32);
__init[10][47].n_ofst = (((112 as i32)) as u32);
__init[10][47].n_start = (0 as i32);
__init[10][47].n_end = (0 as i32);
__init[10][47].en_print = ((0 as i32)) != 0;
__init[10][47].m_ofst = (0 as u32);
__init[10][49].construct = Some(ipareg_construct_endp_init_ctrl_n);
__init[10][49].parse = Some(ipareg_parse_endp_init_ctrl_n);
__init[10][49].offset = (((2048 as i32)) as u32);
__init[10][49].n_ofst = (((112 as i32)) as u32);
__init[10][49].n_start = (0 as i32);
__init[10][49].n_end = (0 as i32);
__init[10][49].en_print = ((0 as i32)) != 0;
__init[10][49].m_ofst = (0 as u32);
__init[10][50].construct = Some(ipareg_construct_endp_init_ctrl_scnd_n);
__init[10][50].parse = Some(ipareg_parse_dummy);
__init[10][50].offset = (((2052 as i32)) as u32);
__init[10][50].n_ofst = (((112 as i32)) as u32);
__init[10][50].n_start = (0 as i32);
__init[10][50].n_end = (0 as i32);
__init[10][50].en_print = ((0 as i32)) != 0;
__init[10][50].m_ofst = (0 as u32);
__init[10][52].construct = Some(ipareg_construct_endp_init_hol_block_en_n);
__init[10][52].parse = Some(ipareg_parse_dummy);
__init[10][52].offset = (((2092 as i32)) as u32);
__init[10][52].n_ofst = (((112 as i32)) as u32);
__init[10][52].n_start = (0 as i32);
__init[10][52].n_end = (0 as i32);
__init[10][52].en_print = ((0 as i32)) != 0;
__init[10][52].m_ofst = (0 as u32);
__init[10][53].construct = Some(ipareg_construct_endp_init_hol_block_timer_n);
__init[10][53].parse = Some(ipareg_parse_dummy);
__init[10][53].offset = (((2096 as i32)) as u32);
__init[10][53].n_ofst = (((112 as i32)) as u32);
__init[10][53].n_start = (0 as i32);
__init[10][53].n_end = (0 as i32);
__init[10][53].en_print = ((0 as i32)) != 0;
__init[10][53].m_ofst = (0 as u32);
__init[10][54].construct = Some(ipareg_construct_endp_init_deaggr_n);
__init[10][54].parse = Some(ipareg_parse_dummy);
__init[10][54].offset = (((2100 as i32)) as u32);
__init[10][54].n_ofst = (((112 as i32)) as u32);
__init[10][54].n_start = (0 as i32);
__init[10][54].n_end = (0 as i32);
__init[10][54].en_print = ((0 as i32)) != 0;
__init[10][54].m_ofst = (0 as u32);
__init[10][55].construct = Some(ipareg_construct_dummy);
__init[10][55].parse = Some(ipareg_parse_dummy);
__init[10][55].offset = (((2108 as i32)) as u32);
__init[10][55].n_ofst = (((112 as i32)) as u32);
__init[10][55].n_start = (0 as i32);
__init[10][55].n_end = (0 as i32);
__init[10][55].en_print = ((0 as i32)) != 0;
__init[10][55].m_ofst = (0 as u32);
__init[10][56].construct = Some(ipareg_construct_dummy);
__init[10][56].parse = Some(ipareg_parse_dummy);
__init[10][56].offset = (((1536 as i32)) as u32);
__init[10][56].n_ofst = (((4 as i32)) as u32);
__init[10][56].n_start = (0 as i32);
__init[10][56].n_end = (0 as i32);
__init[10][56].en_print = ((0 as i32)) != 0;
__init[10][56].m_ofst = (0 as u32);
__init[10][57].construct = Some(ipareg_construct_endp_init_cfg_n);
__init[10][57].parse = Some(ipareg_parse_dummy);
__init[10][57].offset = (((2056 as i32)) as u32);
__init[10][57].n_ofst = (((112 as i32)) as u32);
__init[10][57].n_start = (0 as i32);
__init[10][57].n_end = (0 as i32);
__init[10][57].en_print = ((0 as i32)) != 0;
__init[10][57].m_ofst = (0 as u32);
__init[10][58].construct = Some(ipareg_construct_dummy);
__init[10][58].parse = Some(ipareg_parse_dummy);
__init[10][58].offset = (((12316 as i32)) as u32);
__init[10][58].n_ofst = (((4096 as i32)) as u32);
__init[10][58].n_start = (0 as i32);
__init[10][58].n_end = (0 as i32);
__init[10][58].en_print = ((0 as i32)) != 0;
__init[10][58].m_ofst = (0 as u32);
__init[10][59].construct = Some(ipareg_construct_endp_init_hdr_metadata_mask_n);
__init[10][59].parse = Some(ipareg_parse_dummy);
__init[10][59].offset = (((2072 as i32)) as u32);
__init[10][59].n_ofst = (((112 as i32)) as u32);
__init[10][59].n_start = (0 as i32);
__init[10][59].n_end = (0 as i32);
__init[10][59].en_print = ((0 as i32)) != 0;
__init[10][59].m_ofst = (0 as u32);
__init[10][60].construct = Some(ipareg_construct_endp_init_hdr_metadata_n);
__init[10][60].parse = Some(ipareg_parse_dummy);
__init[10][60].offset = (((2076 as i32)) as u32);
__init[10][60].n_ofst = (((112 as i32)) as u32);
__init[10][60].n_start = (0 as i32);
__init[10][60].n_end = (0 as i32);
__init[10][60].en_print = ((0 as i32)) != 0;
__init[10][60].m_ofst = (0 as u32);
__init[10][62].construct = Some(ipareg_construct_endp_init_rsrc_grp_n);
__init[10][62].parse = Some(ipareg_parse_dummy);
__init[10][62].offset = (((2104 as i32)) as u32);
__init[10][62].n_ofst = (((112 as i32)) as u32);
__init[10][62].n_start = (0 as i32);
__init[10][62].n_end = (0 as i32);
__init[10][62].en_print = ((0 as i32)) != 0;
__init[10][62].m_ofst = (0 as u32);
__init[10][63].construct = Some(ipareg_construct_dummy);
__init[10][63].parse = Some(ipareg_parse_shared_mem_size);
__init[10][63].offset = (((84 as i32)) as u32);
__init[10][63].n_ofst = (0 as u32);
__init[10][63].n_start = (0 as i32);
__init[10][63].n_end = (0 as i32);
__init[10][63].en_print = ((0 as i32)) != 0;
__init[10][63].m_ofst = (0 as u32);
__init[10][64].construct = Some(ipareg_construct_dummy);
__init[10][64].parse = Some(ipareg_parse_dummy);
__init[10][64].offset = (((28672 as i32)) as u32);
__init[10][64].n_ofst = (((4 as i32)) as u32);
__init[10][64].n_start = (0 as i32);
__init[10][64].n_end = (0 as i32);
__init[10][64].en_print = ((0 as i32)) != 0;
__init[10][64].m_ofst = (0 as u32);
__init[10][65].construct = Some(ipareg_construct_debug_cnt_ctrl_n);
__init[10][65].parse = Some(ipareg_parse_dummy);
__init[10][65].offset = (((1600 as i32)) as u32);
__init[10][65].n_ofst = (((4 as i32)) as u32);
__init[10][65].n_start = (0 as i32);
__init[10][65].n_end = (0 as i32);
__init[10][65].en_print = ((0 as i32)) != 0;
__init[10][65].m_ofst = (0 as u32);
__init[10][66].construct = Some(ipareg_construct_dummy);
__init[10][66].parse = Some(ipareg_parse_dummy);
__init[10][66].offset = (((204800 as i32)) as u32);
__init[10][66].n_ofst = (((4 as i32)) as u32);
__init[10][66].n_start = (0 as i32);
__init[10][66].n_end = (0 as i32);
__init[10][66].en_print = ((0 as i32)) != 0;
__init[10][66].m_ofst = (((128 as i32)) as u32);
__init[10][67].construct = Some(ipareg_construct_dummy);
__init[10][67].parse = Some(ipareg_parse_dummy);
__init[10][67].offset = (((144 as i32)) as u32);
__init[10][67].n_ofst = (0 as u32);
__init[10][67].n_start = (0 as i32);
__init[10][67].n_end = (0 as i32);
__init[10][67].en_print = ((0 as i32)) != 0;
__init[10][67].m_ofst = (0 as u32);
__init[10][69].construct = Some(ipareg_construct_single_ndp_mode);
__init[10][69].parse = Some(ipareg_parse_single_ndp_mode);
__init[10][69].offset = (((104 as i32)) as u32);
__init[10][69].n_ofst = (0 as u32);
__init[10][69].n_start = (0 as i32);
__init[10][69].n_end = (0 as i32);
__init[10][69].en_print = ((0 as i32)) != 0;
__init[10][69].m_ofst = (0 as u32);
__init[10][70].construct = Some(ipareg_construct_qcncm);
__init[10][70].parse = Some(ipareg_parse_qcncm);
__init[10][70].offset = (((100 as i32)) as u32);
__init[10][70].n_ofst = (0 as u32);
__init[10][70].n_start = (0 as i32);
__init[10][70].n_end = (0 as i32);
__init[10][70].en_print = ((0 as i32)) != 0;
__init[10][70].m_ofst = (0 as u32);
__init[10][71].construct = Some(ipareg_construct_dummy);
__init[10][71].parse = Some(ipareg_parse_dummy);
__init[10][71].offset = (((480 as i32)) as u32);
__init[10][71].n_ofst = (0 as u32);
__init[10][71].n_start = (0 as i32);
__init[10][71].n_end = (0 as i32);
__init[10][71].en_print = ((0 as i32)) != 0;
__init[10][71].m_ofst = (0 as u32);
__init[10][72].construct = Some(ipareg_construct_dummy);
__init[10][72].parse = Some(ipareg_parse_dummy);
__init[10][72].offset = (((488 as i32)) as u32);
__init[10][72].n_ofst = (0 as u32);
__init[10][72].n_start = (0 as i32);
__init[10][72].n_end = (0 as i32);
__init[10][72].en_print = ((0 as i32)) != 0;
__init[10][72].m_ofst = (0 as u32);
__init[10][73].construct = Some(ipareg_construct_endp_status_n);
__init[10][73].parse = Some(ipareg_parse_dummy);
__init[10][73].offset = (((2112 as i32)) as u32);
__init[10][73].n_ofst = (((112 as i32)) as u32);
__init[10][73].n_start = (0 as i32);
__init[10][73].n_end = (0 as i32);
__init[10][73].en_print = ((0 as i32)) != 0;
__init[10][73].m_ofst = (0 as u32);
__init[10][75].construct = Some(ipareg_construct_hash_cfg_n);
__init[10][75].parse = Some(ipareg_parse_hash_cfg_n);
__init[10][75].offset = (((2140 as i32)) as u32);
__init[10][75].n_ofst = (((112 as i32)) as u32);
__init[10][75].n_start = (0 as i32);
__init[10][75].n_end = (0 as i32);
__init[10][75].en_print = ((0 as i32)) != 0;
__init[10][75].m_ofst = (0 as u32);
__init[10][76].construct = Some(ipareg_construct_rsrg_grp_xy);
__init[10][76].parse = Some(ipareg_parse_dummy);
__init[10][76].offset = (((1024 as i32)) as u32);
__init[10][76].n_ofst = (((32 as i32)) as u32);
__init[10][76].n_start = (0 as i32);
__init[10][76].n_end = (0 as i32);
__init[10][76].en_print = ((0 as i32)) != 0;
__init[10][76].m_ofst = (0 as u32);
__init[10][77].construct = Some(ipareg_construct_rsrg_grp_xy);
__init[10][77].parse = Some(ipareg_parse_dummy);
__init[10][77].offset = (((1028 as i32)) as u32);
__init[10][77].n_ofst = (((32 as i32)) as u32);
__init[10][77].n_start = (0 as i32);
__init[10][77].n_end = (0 as i32);
__init[10][77].en_print = ((0 as i32)) != 0;
__init[10][77].m_ofst = (0 as u32);
__init[10][78].construct = Some(ipareg_construct_rsrg_grp_xy);
__init[10][78].parse = Some(ipareg_parse_dummy);
__init[10][78].offset = (((1032 as i32)) as u32);
__init[10][78].n_ofst = (((32 as i32)) as u32);
__init[10][78].n_start = (0 as i32);
__init[10][78].n_end = (0 as i32);
__init[10][78].en_print = ((0 as i32)) != 0;
__init[10][78].m_ofst = (0 as u32);
__init[10][79].construct = Some(ipareg_construct_rsrg_grp_xy);
__init[10][79].parse = Some(ipareg_parse_dummy);
__init[10][79].offset = (((1036 as i32)) as u32);
__init[10][79].n_ofst = (((32 as i32)) as u32);
__init[10][79].n_start = (0 as i32);
__init[10][79].n_end = (0 as i32);
__init[10][79].en_print = ((0 as i32)) != 0;
__init[10][79].m_ofst = (0 as u32);
__init[10][80].construct = Some(ipareg_construct_rsrg_grp_xy);
__init[10][80].parse = Some(ipareg_parse_dummy);
__init[10][80].offset = (((1280 as i32)) as u32);
__init[10][80].n_ofst = (((32 as i32)) as u32);
__init[10][80].n_start = (0 as i32);
__init[10][80].n_end = (0 as i32);
__init[10][80].en_print = ((0 as i32)) != 0;
__init[10][80].m_ofst = (0 as u32);
__init[10][81].construct = Some(ipareg_construct_rsrg_grp_xy);
__init[10][81].parse = Some(ipareg_parse_dummy);
__init[10][81].offset = (((1284 as i32)) as u32);
__init[10][81].n_ofst = (((32 as i32)) as u32);
__init[10][81].n_start = (0 as i32);
__init[10][81].n_end = (0 as i32);
__init[10][81].en_print = ((0 as i32)) != 0;
__init[10][81].m_ofst = (0 as u32);
__init[10][82].construct = Some(ipareg_construct_rsrg_grp_xy);
__init[10][82].parse = Some(ipareg_parse_dummy);
__init[10][82].offset = (((1288 as i32)) as u32);
__init[10][82].n_ofst = (((32 as i32)) as u32);
__init[10][82].n_start = (0 as i32);
__init[10][82].n_end = (0 as i32);
__init[10][82].en_print = ((0 as i32)) != 0;
__init[10][82].m_ofst = (0 as u32);
__init[10][83].construct = Some(ipareg_construct_rsrg_grp_xy);
__init[10][83].parse = Some(ipareg_parse_dummy);
__init[10][83].offset = (((1292 as i32)) as u32);
__init[10][83].n_ofst = (((32 as i32)) as u32);
__init[10][83].n_start = (0 as i32);
__init[10][83].n_end = (0 as i32);
__init[10][83].en_print = ((0 as i32)) != 0;
__init[10][83].m_ofst = (0 as u32);
__init[10][86].construct = Some(ipareg_construct_rx_hps_clients_depth0);
__init[10][86].parse = Some(ipareg_parse_dummy);
__init[10][86].offset = (((9156 as i32)) as u32);
__init[10][86].n_ofst = (0 as u32);
__init[10][86].n_start = (0 as i32);
__init[10][86].n_end = (0 as i32);
__init[10][86].en_print = ((0 as i32)) != 0;
__init[10][86].m_ofst = (0 as u32);
__init[10][87].construct = Some(ipareg_construct_rx_hps_clients_depth1);
__init[10][87].parse = Some(ipareg_parse_dummy);
__init[10][87].offset = (((9160 as i32)) as u32);
__init[10][87].n_ofst = (0 as u32);
__init[10][87].n_start = (0 as i32);
__init[10][87].n_end = (0 as i32);
__init[10][87].en_print = ((0 as i32)) != 0;
__init[10][87].m_ofst = (0 as u32);
__init[10][88].construct = Some(ipareg_construct_rx_hps_clients_depth0);
__init[10][88].parse = Some(ipareg_parse_dummy);
__init[10][88].offset = (((9164 as i32)) as u32);
__init[10][88].n_ofst = (0 as u32);
__init[10][88].n_start = (0 as i32);
__init[10][88].n_end = (0 as i32);
__init[10][88].en_print = ((0 as i32)) != 0;
__init[10][88].m_ofst = (0 as u32);
__init[10][89].construct = Some(ipareg_construct_rx_hps_clients_depth1);
__init[10][89].parse = Some(ipareg_parse_dummy);
__init[10][89].offset = (((9168 as i32)) as u32);
__init[10][89].n_ofst = (0 as u32);
__init[10][89].n_start = (0 as i32);
__init[10][89].n_end = (0 as i32);
__init[10][89].en_print = ((0 as i32)) != 0;
__init[10][89].m_ofst = (0 as u32);
__init[10][91].construct = Some(ipareg_construct_qsb_max_writes);
__init[10][91].parse = Some(ipareg_parse_qsb_max_writes);
__init[10][91].offset = (((116 as i32)) as u32);
__init[10][91].n_ofst = (0 as u32);
__init[10][91].n_start = (0 as i32);
__init[10][91].n_end = (0 as i32);
__init[10][91].en_print = ((0 as i32)) != 0;
__init[10][91].m_ofst = (0 as u32);
__init[10][92].construct = Some(ipareg_construct_qsb_max_reads);
__init[10][92].parse = Some(ipareg_parse_qsb_max_reads);
__init[10][92].offset = (((120 as i32)) as u32);
__init[10][92].n_ofst = (0 as u32);
__init[10][92].n_start = (0 as i32);
__init[10][92].n_end = (0 as i32);
__init[10][92].en_print = ((0 as i32)) != 0;
__init[10][92].m_ofst = (0 as u32);
__init[10][95].construct = Some(ipareg_construct_dummy);
__init[10][95].parse = Some(ipareg_parse_dummy);
__init[10][95].offset = (((122880 as i32)) as u32);
__init[10][95].n_ofst = (0 as u32);
__init[10][95].n_start = (0 as i32);
__init[10][95].n_end = (0 as i32);
__init[10][95].en_print = ((0 as i32)) != 0;
__init[10][95].m_ofst = (0 as u32);
__init[10][96].construct = Some(ipareg_construct_dummy);
__init[10][96].parse = Some(ipareg_parse_dummy);
__init[10][96].offset = (((123004 as i32)) as u32);
__init[10][96].n_ofst = (0 as u32);
__init[10][96].n_start = (0 as i32);
__init[10][96].n_end = (0 as i32);
__init[10][96].en_print = ((0 as i32)) != 0;
__init[10][96].m_ofst = (0 as u32);
__init[10][97].construct = Some(ipareg_construct_dummy);
__init[10][97].parse = Some(ipareg_parse_dummy);
__init[10][97].offset = (((123008 as i32)) as u32);
__init[10][97].n_ofst = (0 as u32);
__init[10][97].n_start = (0 as i32);
__init[10][97].n_end = (0 as i32);
__init[10][97].en_print = ((0 as i32)) != 0;
__init[10][97].m_ofst = (0 as u32);
__init[10][98].construct = Some(ipareg_construct_dummy);
__init[10][98].parse = Some(ipareg_parse_dummy);
__init[10][98].offset = (((123500 as i32)) as u32);
__init[10][98].n_ofst = (0 as u32);
__init[10][98].n_start = (0 as i32);
__init[10][98].n_end = (0 as i32);
__init[10][98].en_print = ((0 as i32)) != 0;
__init[10][98].m_ofst = (0 as u32);
__init[11][4].construct = Some(ipareg_construct_dummy);
__init[11][4].parse = Some(ipareg_parse_dummy);
__init[11][4].offset = (((12336 as i32)) as u32);
__init[11][4].n_ofst = (((4096 as i32)) as u32);
__init[11][4].n_start = (0 as i32);
__init[11][4].n_end = (0 as i32);
__init[11][4].en_print = ((0 as i32)) != 0;
__init[11][4].m_ofst = (0 as u32);
__init[11][5].construct = Some(ipareg_construct_dummy);
__init[11][5].parse = Some(ipareg_parse_dummy);
__init[11][5].offset = (((12340 as i32)) as u32);
__init[11][5].n_ofst = (((4096 as i32)) as u32);
__init[11][5].n_start = (0 as i32);
__init[11][5].n_end = (0 as i32);
__init[11][5].en_print = ((0 as i32)) != 0;
__init[11][5].m_ofst = (0 as u32);
__init[11][6].construct = Some(ipareg_construct_dummy);
__init[11][6].parse = Some(ipareg_parse_dummy);
__init[11][6].offset = (((12344 as i32)) as u32);
__init[11][6].n_ofst = (((4096 as i32)) as u32);
__init[11][6].n_start = (0 as i32);
__init[11][6].n_end = (0 as i32);
__init[11][6].en_print = ((0 as i32)) != 0;
__init[11][6].m_ofst = (0 as u32);
__init[12][93].construct = Some(ipareg_construct_tx_cfg);
__init[12][93].parse = Some(ipareg_parse_tx_cfg);
__init[12][93].offset = (((508 as i32)) as u32);
__init[12][93].n_ofst = (0 as u32);
__init[12][93].n_start = (0 as i32);
__init[12][93].n_end = (0 as i32);
__init[12][93].en_print = ((0 as i32)) != 0;
__init[12][93].m_ofst = (0 as u32);
__init[12][76].construct = Some(ipareg_construct_rsrg_grp_xy_v3_5);
__init[12][76].parse = Some(ipareg_parse_dummy);
__init[12][76].offset = (((1024 as i32)) as u32);
__init[12][76].n_ofst = (((32 as i32)) as u32);
__init[12][76].n_start = (0 as i32);
__init[12][76].n_end = (0 as i32);
__init[12][76].en_print = ((0 as i32)) != 0;
__init[12][76].m_ofst = (0 as u32);
__init[12][77].construct = Some(ipareg_construct_rsrg_grp_xy_v3_5);
__init[12][77].parse = Some(ipareg_parse_dummy);
__init[12][77].offset = (((1028 as i32)) as u32);
__init[12][77].n_ofst = (((32 as i32)) as u32);
__init[12][77].n_start = (0 as i32);
__init[12][77].n_end = (0 as i32);
__init[12][77].en_print = ((0 as i32)) != 0;
__init[12][77].m_ofst = (0 as u32);
__init[12][78].construct = Some(ipareg_construct_dummy);
__init[12][78].parse = Some(ipareg_parse_dummy);
__init[12][78].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[12][78].n_ofst = (0 as u32);
__init[12][78].n_start = (0 as i32);
__init[12][78].n_end = (0 as i32);
__init[12][78].en_print = ((0 as i32)) != 0;
__init[12][78].m_ofst = (0 as u32);
__init[12][79].construct = Some(ipareg_construct_dummy);
__init[12][79].parse = Some(ipareg_parse_dummy);
__init[12][79].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[12][79].n_ofst = (0 as u32);
__init[12][79].n_start = (0 as i32);
__init[12][79].n_end = (0 as i32);
__init[12][79].en_print = ((0 as i32)) != 0;
__init[12][79].m_ofst = (0 as u32);
__init[12][80].construct = Some(ipareg_construct_rsrg_grp_xy_v3_5);
__init[12][80].parse = Some(ipareg_parse_dummy);
__init[12][80].offset = (((1280 as i32)) as u32);
__init[12][80].n_ofst = (((32 as i32)) as u32);
__init[12][80].n_start = (0 as i32);
__init[12][80].n_end = (0 as i32);
__init[12][80].en_print = ((0 as i32)) != 0;
__init[12][80].m_ofst = (0 as u32);
__init[12][81].construct = Some(ipareg_construct_rsrg_grp_xy_v3_5);
__init[12][81].parse = Some(ipareg_parse_dummy);
__init[12][81].offset = (((1284 as i32)) as u32);
__init[12][81].n_ofst = (((32 as i32)) as u32);
__init[12][81].n_start = (0 as i32);
__init[12][81].n_end = (0 as i32);
__init[12][81].en_print = ((0 as i32)) != 0;
__init[12][81].m_ofst = (0 as u32);
__init[12][82].construct = Some(ipareg_construct_dummy);
__init[12][82].parse = Some(ipareg_parse_dummy);
__init[12][82].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[12][82].n_ofst = (0 as u32);
__init[12][82].n_start = (0 as i32);
__init[12][82].n_end = (0 as i32);
__init[12][82].en_print = ((0 as i32)) != 0;
__init[12][82].m_ofst = (0 as u32);
__init[12][83].construct = Some(ipareg_construct_dummy);
__init[12][83].parse = Some(ipareg_parse_dummy);
__init[12][83].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[12][83].n_ofst = (0 as u32);
__init[12][83].n_start = (0 as i32);
__init[12][83].n_end = (0 as i32);
__init[12][83].en_print = ((0 as i32)) != 0;
__init[12][83].m_ofst = (0 as u32);
__init[12][62].construct = Some(ipareg_construct_endp_init_rsrc_grp_n_v3_5);
__init[12][62].parse = Some(ipareg_parse_dummy);
__init[12][62].offset = (((2104 as i32)) as u32);
__init[12][62].n_ofst = (((112 as i32)) as u32);
__init[12][62].n_start = (0 as i32);
__init[12][62].n_end = (0 as i32);
__init[12][62].en_print = ((0 as i32)) != 0;
__init[12][62].m_ofst = (0 as u32);
__init[12][86].construct = Some(ipareg_construct_rx_hps_clients_depth0_v3_5);
__init[12][86].parse = Some(ipareg_parse_dummy);
__init[12][86].offset = (((9156 as i32)) as u32);
__init[12][86].n_ofst = (0 as u32);
__init[12][86].n_start = (0 as i32);
__init[12][86].n_end = (0 as i32);
__init[12][86].en_print = ((0 as i32)) != 0;
__init[12][86].m_ofst = (0 as u32);
__init[12][87].construct = Some(ipareg_construct_dummy);
__init[12][87].parse = Some(ipareg_parse_dummy);
__init[12][87].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[12][87].n_ofst = (0 as u32);
__init[12][87].n_start = (0 as i32);
__init[12][87].n_end = (0 as i32);
__init[12][87].en_print = ((0 as i32)) != 0;
__init[12][87].m_ofst = (0 as u32);
__init[12][88].construct = Some(ipareg_construct_rx_hps_clients_depth0_v3_5);
__init[12][88].parse = Some(ipareg_parse_dummy);
__init[12][88].offset = (((9164 as i32)) as u32);
__init[12][88].n_ofst = (0 as u32);
__init[12][88].n_start = (0 as i32);
__init[12][88].n_end = (0 as i32);
__init[12][88].en_print = ((0 as i32)) != 0;
__init[12][88].m_ofst = (0 as u32);
__init[12][89].construct = Some(ipareg_construct_dummy);
__init[12][89].parse = Some(ipareg_parse_dummy);
__init[12][89].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[12][89].n_ofst = (0 as u32);
__init[12][89].n_start = (0 as i32);
__init[12][89].n_end = (0 as i32);
__init[12][89].en_print = ((0 as i32)) != 0;
__init[12][89].m_ofst = (0 as u32);
__init[12][94].construct = Some(ipareg_construct_idle_indication_cfg);
__init[12][94].parse = Some(ipareg_parse_dummy);
__init[12][94].offset = (((544 as i32)) as u32);
__init[12][94].n_ofst = (0 as u32);
__init[12][94].n_start = (0 as i32);
__init[12][94].n_end = (0 as i32);
__init[12][94].en_print = ((0 as i32)) != 0;
__init[12][94].m_ofst = (0 as u32);
__init[12][90].construct = Some(ipareg_construct_hps_queue_weights);
__init[12][90].parse = Some(ipareg_parse_hps_queue_weights);
__init[12][90].offset = (((1444 as i32)) as u32);
__init[12][90].n_ofst = (0 as u32);
__init[12][90].n_start = (0 as i32);
__init[12][90].n_end = (0 as i32);
__init[12][90].en_print = ((0 as i32)) != 0;
__init[12][90].m_ofst = (0 as u32);
__init[12][30].construct = Some(ipareg_construct_counter_cfg);
__init[12][30].parse = Some(ipareg_parse_counter_cfg);
__init[12][30].offset = (((496 as i32)) as u32);
__init[12][30].n_ofst = (0 as u32);
__init[12][30].n_start = (0 as i32);
__init[12][30].n_end = (0 as i32);
__init[12][30].en_print = ((0 as i32)) != 0;
__init[12][30].m_ofst = (0 as u32);
__init[12][125].construct = Some(ipareg_construct_dummy);
__init[12][125].parse = Some(ipareg_parse_dummy);
__init[12][125].offset = (((10132 as i32)) as u32);
__init[12][125].n_ofst = (((4 as i32)) as u32);
__init[12][125].n_start = (0 as i32);
__init[12][125].n_end = (0 as i32);
__init[12][125].en_print = ((0 as i32)) != 0;
__init[12][125].m_ofst = (0 as u32);
__init[12][126].construct = Some(ipareg_construct_dummy);
__init[12][126].parse = Some(ipareg_parse_dummy);
__init[12][126].offset = (((10664 as i32)) as u32);
__init[12][126].n_ofst = (((4 as i32)) as u32);
__init[12][126].n_start = (0 as i32);
__init[12][126].n_end = (0 as i32);
__init[12][126].en_print = ((0 as i32)) != 0;
__init[12][126].m_ofst = (0 as u32);
__init[12][127].construct = Some(ipareg_construct_dummy);
__init[12][127].parse = Some(ipareg_parse_dummy);
__init[12][127].offset = (((10532 as i32)) as u32);
__init[12][127].n_ofst = (((4 as i32)) as u32);
__init[12][127].n_start = (0 as i32);
__init[12][127].n_end = (0 as i32);
__init[12][127].en_print = ((0 as i32)) != 0;
__init[12][127].m_ofst = (0 as u32);
__init[12][98].construct = Some(ipareg_construct_dummy);
__init[12][98].parse = Some(ipareg_parse_dummy);
__init[12][98].offset = (((123388 as i32)) as u32);
__init[12][98].n_ofst = (0 as u32);
__init[12][98].n_start = (0 as i32);
__init[12][98].n_end = (0 as i32);
__init[12][98].en_print = ((0 as i32)) != 0;
__init[12][98].m_ofst = (0 as u32);
__init[14][4].construct = Some(ipareg_construct_dummy);
__init[14][4].parse = Some(ipareg_parse_dummy);
__init[14][4].offset = (((12336 as i32)) as u32);
__init[14][4].n_ofst = (((4096 as i32)) as u32);
__init[14][4].n_start = (0 as i32);
__init[14][4].n_end = (0 as i32);
__init[14][4].en_print = ((1 as i32)) != 0;
__init[14][4].m_ofst = (0 as u32);
__init[14][5].construct = Some(ipareg_construct_dummy);
__init[14][5].parse = Some(ipareg_parse_dummy);
__init[14][5].offset = (((12340 as i32)) as u32);
__init[14][5].n_ofst = (((4096 as i32)) as u32);
__init[14][5].n_start = (0 as i32);
__init[14][5].n_end = (0 as i32);
__init[14][5].en_print = ((1 as i32)) != 0;
__init[14][5].m_ofst = (0 as u32);
__init[14][6].construct = Some(ipareg_construct_dummy);
__init[14][6].parse = Some(ipareg_parse_dummy);
__init[14][6].offset = (((12344 as i32)) as u32);
__init[14][6].n_ofst = (((4096 as i32)) as u32);
__init[14][6].n_start = (0 as i32);
__init[14][6].n_end = (0 as i32);
__init[14][6].en_print = ((1 as i32)) != 0;
__init[14][6].m_ofst = (0 as u32);
__init[14][2].construct = Some(ipareg_construct_dummy);
__init[14][2].parse = Some(ipareg_parse_dummy);
__init[14][2].offset = (((12300 as i32)) as u32);
__init[14][2].n_ofst = (((4096 as i32)) as u32);
__init[14][2].n_start = (0 as i32);
__init[14][2].n_end = (0 as i32);
__init[14][2].en_print = ((1 as i32)) != 0;
__init[14][2].m_ofst = (0 as u32);
__init[14][13].construct = Some(ipareg_construct_dummy);
__init[14][13].parse = Some(ipareg_parse_dummy);
__init[14][13].offset = (((96 as i32)) as u32);
__init[14][13].n_ofst = (0 as u32);
__init[14][13].n_start = (0 as i32);
__init[14][13].n_end = (0 as i32);
__init[14][13].en_print = ((1 as i32)) != 0;
__init[14][13].m_ofst = (0 as u32);
__init[14][49].construct = Some(ipareg_construct_endp_init_ctrl_n_v4_0);
__init[14][49].parse = Some(ipareg_parse_dummy);
__init[14][49].offset = (((2048 as i32)) as u32);
__init[14][49].n_ofst = (((112 as i32)) as u32);
__init[14][49].n_start = (0 as i32);
__init[14][49].n_end = (22 as i32);
__init[14][49].en_print = ((1 as i32)) != 0;
__init[14][49].m_ofst = (0 as u32);
__init[14][42].construct = Some(ipareg_construct_endp_init_hdr_ext_n);
__init[14][42].parse = Some(ipareg_parse_dummy);
__init[14][42].offset = (((2068 as i32)) as u32);
__init[14][42].n_ofst = (((112 as i32)) as u32);
__init[14][42].n_start = (0 as i32);
__init[14][42].n_end = (22 as i32);
__init[14][42].en_print = ((1 as i32)) != 0;
__init[14][42].m_ofst = (0 as u32);
__init[14][43].construct = Some(ipareg_construct_endp_init_aggr_n);
__init[14][43].parse = Some(ipareg_parse_endp_init_aggr_n);
__init[14][43].offset = (((2084 as i32)) as u32);
__init[14][43].n_ofst = (((112 as i32)) as u32);
__init[14][43].n_start = (0 as i32);
__init[14][43].n_end = (22 as i32);
__init[14][43].en_print = ((1 as i32)) != 0;
__init[14][43].m_ofst = (0 as u32);
__init[14][93].construct = Some(ipareg_construct_tx_cfg_v4_0);
__init[14][93].parse = Some(ipareg_parse_tx_cfg_v4_0);
__init[14][93].offset = (((508 as i32)) as u32);
__init[14][93].n_ofst = (0 as u32);
__init[14][93].n_start = (0 as i32);
__init[14][93].n_end = (0 as i32);
__init[14][93].en_print = ((0 as i32)) != 0;
__init[14][93].m_ofst = (0 as u32);
__init[14][56].construct = Some(ipareg_construct_dummy);
__init[14][56].parse = Some(ipareg_parse_dummy);
__init[14][56].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[14][56].n_ofst = (0 as u32);
__init[14][56].n_start = (0 as i32);
__init[14][56].n_end = (0 as i32);
__init[14][56].en_print = ((0 as i32)) != 0;
__init[14][56].m_ofst = (0 as u32);
__init[14][65].construct = Some(ipareg_construct_debug_cnt_ctrl_n);
__init[14][65].parse = Some(ipareg_parse_dummy);
__init[14][65].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[14][65].n_ofst = (0 as u32);
__init[14][65].n_start = (0 as i32);
__init[14][65].n_end = (0 as i32);
__init[14][65].en_print = ((0 as i32)) != 0;
__init[14][65].m_ofst = (0 as u32);
__init[14][70].construct = Some(ipareg_construct_qcncm);
__init[14][70].parse = Some(ipareg_parse_qcncm);
__init[14][70].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[14][70].n_ofst = (0 as u32);
__init[14][70].n_start = (0 as i32);
__init[14][70].n_end = (0 as i32);
__init[14][70].en_print = ((0 as i32)) != 0;
__init[14][70].m_ofst = (0 as u32);
__init[14][69].construct = Some(ipareg_construct_single_ndp_mode);
__init[14][69].parse = Some(ipareg_parse_single_ndp_mode);
__init[14][69].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[14][69].n_ofst = (0 as u32);
__init[14][69].n_start = (0 as i32);
__init[14][69].n_end = (0 as i32);
__init[14][69].en_print = ((0 as i32)) != 0;
__init[14][69].m_ofst = (0 as u32);
__init[14][92].construct = Some(ipareg_construct_qsb_max_reads_v4_0);
__init[14][92].parse = Some(ipareg_parse_qsb_max_reads);
__init[14][92].offset = (((120 as i32)) as u32);
__init[14][92].n_ofst = (0 as u32);
__init[14][92].n_start = (0 as i32);
__init[14][92].n_end = (0 as i32);
__init[14][92].en_print = ((0 as i32)) != 0;
__init[14][92].m_ofst = (0 as u32);
__init[14][67].construct = Some(ipareg_construct_dummy);
__init[14][67].parse = Some(ipareg_parse_dummy);
__init[14][67].offset = (((332 as i32)) as u32);
__init[14][67].n_ofst = (0 as u32);
__init[14][67].n_start = (0 as i32);
__init[14][67].n_end = (0 as i32);
__init[14][67].en_print = ((0 as i32)) != 0;
__init[14][67].m_ofst = (0 as u32);
__init[14][41].construct = Some(ipareg_construct_endp_init_hdr_n);
__init[14][41].parse = Some(ipareg_parse_dummy);
__init[14][41].offset = (((2064 as i32)) as u32);
__init[14][41].n_ofst = (((112 as i32)) as u32);
__init[14][41].n_start = (0 as i32);
__init[14][41].n_end = (22 as i32);
__init[14][41].en_print = ((1 as i32)) != 0;
__init[14][41].m_ofst = (0 as u32);
__init[14][45].construct = Some(ipareg_construct_endp_init_route_n);
__init[14][45].parse = Some(ipareg_parse_dummy);
__init[14][45].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[14][45].n_ofst = (0 as u32);
__init[14][45].n_start = (0 as i32);
__init[14][45].n_end = (0 as i32);
__init[14][45].en_print = ((0 as i32)) != 0;
__init[14][45].m_ofst = (0 as u32);
__init[14][46].construct = Some(ipareg_construct_endp_init_mode_n);
__init[14][46].parse = Some(ipareg_parse_dummy);
__init[14][46].offset = (((2080 as i32)) as u32);
__init[14][46].n_ofst = (((112 as i32)) as u32);
__init[14][46].n_start = (0 as i32);
__init[14][46].n_end = (9 as i32);
__init[14][46].en_print = ((1 as i32)) != 0;
__init[14][46].m_ofst = (0 as u32);
__init[14][47].construct = Some(ipareg_construct_endp_init_nat_n);
__init[14][47].parse = Some(ipareg_parse_dummy);
__init[14][47].offset = (((2060 as i32)) as u32);
__init[14][47].n_ofst = (((112 as i32)) as u32);
__init[14][47].n_start = (0 as i32);
__init[14][47].n_end = (9 as i32);
__init[14][47].en_print = ((1 as i32)) != 0;
__init[14][47].m_ofst = (0 as u32);
__init[14][73].construct = Some(ipareg_construct_endp_status_n_v4_0);
__init[14][73].parse = Some(ipareg_parse_dummy);
__init[14][73].offset = (((2112 as i32)) as u32);
__init[14][73].n_ofst = (((112 as i32)) as u32);
__init[14][73].n_start = (0 as i32);
__init[14][73].n_end = (22 as i32);
__init[14][73].en_print = ((1 as i32)) != 0;
__init[14][73].m_ofst = (0 as u32);
__init[14][75].construct = Some(ipareg_construct_hash_cfg_n);
__init[14][75].parse = Some(ipareg_parse_hash_cfg_n);
__init[14][75].offset = (((2140 as i32)) as u32);
__init[14][75].n_ofst = (((112 as i32)) as u32);
__init[14][75].n_start = (0 as i32);
__init[14][75].n_end = (31 as i32);
__init[14][75].en_print = ((1 as i32)) != 0;
__init[14][75].m_ofst = (0 as u32);
__init[14][48].construct = Some(ipareg_construct_endp_init_conn_track_n);
__init[14][48].parse = Some(ipareg_parse_dummy);
__init[14][48].offset = (((2128 as i32)) as u32);
__init[14][48].n_ofst = (((112 as i32)) as u32);
__init[14][48].n_start = (0 as i32);
__init[14][48].n_end = (9 as i32);
__init[14][48].en_print = ((1 as i32)) != 0;
__init[14][48].m_ofst = (0 as u32);
__init[14][50].construct = Some(ipareg_construct_endp_init_ctrl_scnd_n);
__init[14][50].parse = Some(ipareg_parse_dummy);
__init[14][50].offset = (((2052 as i32)) as u32);
__init[14][50].n_ofst = (((112 as i32)) as u32);
__init[14][50].n_start = (0 as i32);
__init[14][50].n_end = (22 as i32);
__init[14][50].en_print = ((1 as i32)) != 0;
__init[14][50].m_ofst = (0 as u32);
__init[14][52].construct = Some(ipareg_construct_endp_init_hol_block_en_n);
__init[14][52].parse = Some(ipareg_parse_dummy);
__init[14][52].offset = (((2092 as i32)) as u32);
__init[14][52].n_ofst = (((112 as i32)) as u32);
__init[14][52].n_start = (10 as i32);
__init[14][52].n_end = (22 as i32);
__init[14][52].en_print = ((1 as i32)) != 0;
__init[14][52].m_ofst = (0 as u32);
__init[14][53].construct = Some(ipareg_construct_endp_init_hol_block_timer_n);
__init[14][53].parse = Some(ipareg_parse_dummy);
__init[14][53].offset = (((2096 as i32)) as u32);
__init[14][53].n_ofst = (((112 as i32)) as u32);
__init[14][53].n_start = (10 as i32);
__init[14][53].n_end = (22 as i32);
__init[14][53].en_print = ((1 as i32)) != 0;
__init[14][53].m_ofst = (0 as u32);
__init[14][54].construct = Some(ipareg_construct_endp_init_deaggr_n);
__init[14][54].parse = Some(ipareg_parse_dummy);
__init[14][54].offset = (((2100 as i32)) as u32);
__init[14][54].n_ofst = (((112 as i32)) as u32);
__init[14][54].n_start = (0 as i32);
__init[14][54].n_end = (9 as i32);
__init[14][54].en_print = ((1 as i32)) != 0;
__init[14][54].m_ofst = (0 as u32);
__init[14][55].construct = Some(ipareg_construct_dummy);
__init[14][55].parse = Some(ipareg_parse_dummy);
__init[14][55].offset = (((2108 as i32)) as u32);
__init[14][55].n_ofst = (((112 as i32)) as u32);
__init[14][55].n_start = (0 as i32);
__init[14][55].n_end = (9 as i32);
__init[14][55].en_print = ((1 as i32)) != 0;
__init[14][55].m_ofst = (0 as u32);
__init[14][57].construct = Some(ipareg_construct_endp_init_cfg_n);
__init[14][57].parse = Some(ipareg_parse_dummy);
__init[14][57].offset = (((2056 as i32)) as u32);
__init[14][57].n_ofst = (((112 as i32)) as u32);
__init[14][57].n_start = (0 as i32);
__init[14][57].n_end = (22 as i32);
__init[14][57].en_print = ((1 as i32)) != 0;
__init[14][57].m_ofst = (0 as u32);
__init[14][58].construct = Some(ipareg_construct_dummy);
__init[14][58].parse = Some(ipareg_parse_dummy);
__init[14][58].offset = (((12316 as i32)) as u32);
__init[14][58].n_ofst = (((4096 as i32)) as u32);
__init[14][58].n_start = (0 as i32);
__init[14][58].n_end = (0 as i32);
__init[14][58].en_print = ((1 as i32)) != 0;
__init[14][58].m_ofst = (0 as u32);
__init[14][59].construct = Some(ipareg_construct_endp_init_hdr_metadata_mask_n);
__init[14][59].parse = Some(ipareg_parse_dummy);
__init[14][59].offset = (((2072 as i32)) as u32);
__init[14][59].n_ofst = (((112 as i32)) as u32);
__init[14][59].n_start = (10 as i32);
__init[14][59].n_end = (22 as i32);
__init[14][59].en_print = ((1 as i32)) != 0;
__init[14][59].m_ofst = (0 as u32);
__init[14][60].construct = Some(ipareg_construct_endp_init_hdr_metadata_n);
__init[14][60].parse = Some(ipareg_parse_dummy);
__init[14][60].offset = (((2076 as i32)) as u32);
__init[14][60].n_ofst = (((112 as i32)) as u32);
__init[14][60].n_start = (0 as i32);
__init[14][60].n_end = (9 as i32);
__init[14][60].en_print = ((1 as i32)) != 0;
__init[14][60].m_ofst = (0 as u32);
__init[14][99].construct = Some(ipareg_construct_clkon_cfg);
__init[14][99].parse = Some(ipareg_parse_clkon_cfg);
__init[14][99].offset = (((68 as i32)) as u32);
__init[14][99].n_ofst = (0 as u32);
__init[14][99].n_start = (0 as i32);
__init[14][99].n_end = (0 as i32);
__init[14][99].en_print = ((0 as i32)) != 0;
__init[14][99].m_ofst = (0 as u32);
__init[14][103].construct = Some(ipareg_construct_dummy);
__init[14][103].parse = Some(ipareg_parse_dummy);
__init[14][103].offset = (((1792 as i32)) as u32);
__init[14][103].n_ofst = (((4 as i32)) as u32);
__init[14][103].n_start = (0 as i32);
__init[14][103].n_end = (0 as i32);
__init[14][103].en_print = ((0 as i32)) != 0;
__init[14][103].m_ofst = (0 as u32);
__init[14][104].construct = Some(ipareg_construct_dummy);
__init[14][104].parse = Some(ipareg_parse_dummy);
__init[14][104].offset = (((1800 as i32)) as u32);
__init[14][104].n_ofst = (((4 as i32)) as u32);
__init[14][104].n_start = (0 as i32);
__init[14][104].n_end = (0 as i32);
__init[14][104].en_print = ((0 as i32)) != 0;
__init[14][104].m_ofst = (0 as u32);
__init[14][105].construct = Some(ipareg_construct_dummy);
__init[14][105].parse = Some(ipareg_parse_dummy);
__init[14][105].offset = (((1808 as i32)) as u32);
__init[14][105].n_ofst = (((4 as i32)) as u32);
__init[14][105].n_start = (0 as i32);
__init[14][105].n_end = (0 as i32);
__init[14][105].en_print = ((0 as i32)) != 0;
__init[14][105].m_ofst = (0 as u32);
__init[14][106].construct = Some(ipareg_construct_dummy);
__init[14][106].parse = Some(ipareg_parse_dummy);
__init[14][106].offset = (((1816 as i32)) as u32);
__init[14][106].n_ofst = (((4 as i32)) as u32);
__init[14][106].n_start = (0 as i32);
__init[14][106].n_end = (0 as i32);
__init[14][106].en_print = ((0 as i32)) != 0;
__init[14][106].m_ofst = (0 as u32);
__init[14][107].construct = Some(ipareg_construct_dummy);
__init[14][107].parse = Some(ipareg_parse_dummy);
__init[14][107].offset = (((1824 as i32)) as u32);
__init[14][107].n_ofst = (0 as u32);
__init[14][107].n_start = (0 as i32);
__init[14][107].n_end = (0 as i32);
__init[14][107].en_print = ((0 as i32)) != 0;
__init[14][107].m_ofst = (0 as u32);
__init[14][108].construct = Some(ipareg_construct_dummy);
__init[14][108].parse = Some(ipareg_parse_dummy);
__init[14][108].offset = (((1828 as i32)) as u32);
__init[14][108].n_ofst = (0 as u32);
__init[14][108].n_start = (0 as i32);
__init[14][108].n_end = (0 as i32);
__init[14][108].en_print = ((0 as i32)) != 0;
__init[14][108].m_ofst = (0 as u32);
__init[14][109].construct = Some(ipareg_construct_dummy);
__init[14][109].parse = Some(ipareg_parse_dummy);
__init[14][109].offset = (((1832 as i32)) as u32);
__init[14][109].n_ofst = (0 as u32);
__init[14][109].n_start = (0 as i32);
__init[14][109].n_end = (0 as i32);
__init[14][109].en_print = ((0 as i32)) != 0;
__init[14][109].m_ofst = (0 as u32);
__init[14][110].construct = Some(ipareg_construct_dummy);
__init[14][110].parse = Some(ipareg_parse_dummy);
__init[14][110].offset = (((1836 as i32)) as u32);
__init[14][110].n_ofst = (0 as u32);
__init[14][110].n_start = (0 as i32);
__init[14][110].n_end = (0 as i32);
__init[14][110].en_print = ((0 as i32)) != 0;
__init[14][110].m_ofst = (0 as u32);
__init[14][111].construct = Some(ipareg_construct_dummy);
__init[14][111].parse = Some(ipareg_parse_dummy);
__init[14][111].offset = (((1840 as i32)) as u32);
__init[14][111].n_ofst = (0 as u32);
__init[14][111].n_start = (0 as i32);
__init[14][111].n_end = (0 as i32);
__init[14][111].en_print = ((0 as i32)) != 0;
__init[14][111].m_ofst = (0 as u32);
__init[14][112].construct = Some(ipareg_construct_dummy);
__init[14][112].parse = Some(ipareg_parse_dummy);
__init[14][112].offset = (((1844 as i32)) as u32);
__init[14][112].n_ofst = (0 as u32);
__init[14][112].n_start = (0 as i32);
__init[14][112].n_end = (0 as i32);
__init[14][112].en_print = ((0 as i32)) != 0;
__init[14][112].m_ofst = (0 as u32);
__init[14][113].construct = Some(ipareg_construct_dummy);
__init[14][113].parse = Some(ipareg_parse_dummy);
__init[14][113].offset = (((1848 as i32)) as u32);
__init[14][113].n_ofst = (0 as u32);
__init[14][113].n_start = (0 as i32);
__init[14][113].n_end = (0 as i32);
__init[14][113].en_print = ((0 as i32)) != 0;
__init[14][113].m_ofst = (0 as u32);
__init[14][114].construct = Some(ipareg_construct_dummy);
__init[14][114].parse = Some(ipareg_parse_dummy);
__init[14][114].offset = (((1852 as i32)) as u32);
__init[14][114].n_ofst = (0 as u32);
__init[14][114].n_start = (0 as i32);
__init[14][114].n_end = (0 as i32);
__init[14][114].en_print = ((0 as i32)) != 0;
__init[14][114].m_ofst = (0 as u32);
__init[14][115].construct = Some(ipareg_construct_dummy);
__init[14][115].parse = Some(ipareg_parse_dummy);
__init[14][115].offset = (((1856 as i32)) as u32);
__init[14][115].n_ofst = (0 as u32);
__init[14][115].n_start = (0 as i32);
__init[14][115].n_end = (0 as i32);
__init[14][115].en_print = ((0 as i32)) != 0;
__init[14][115].m_ofst = (0 as u32);
__init[14][116].construct = Some(ipareg_construct_dummy);
__init[14][116].parse = Some(ipareg_parse_dummy);
__init[14][116].offset = (((1860 as i32)) as u32);
__init[14][116].n_ofst = (0 as u32);
__init[14][116].n_start = (0 as i32);
__init[14][116].n_end = (0 as i32);
__init[14][116].en_print = ((0 as i32)) != 0;
__init[14][116].m_ofst = (0 as u32);
__init[14][117].construct = Some(ipareg_construct_dummy);
__init[14][117].parse = Some(ipareg_parse_dummy);
__init[14][117].offset = (((1864 as i32)) as u32);
__init[14][117].n_ofst = (0 as u32);
__init[14][117].n_start = (0 as i32);
__init[14][117].n_end = (0 as i32);
__init[14][117].en_print = ((0 as i32)) != 0;
__init[14][117].m_ofst = (0 as u32);
__init[14][118].construct = Some(ipareg_construct_dummy);
__init[14][118].parse = Some(ipareg_parse_dummy);
__init[14][118].offset = (((1868 as i32)) as u32);
__init[14][118].n_ofst = (0 as u32);
__init[14][118].n_start = (0 as i32);
__init[14][118].n_end = (0 as i32);
__init[14][118].en_print = ((0 as i32)) != 0;
__init[14][118].m_ofst = (0 as u32);
__init[14][119].construct = Some(ipareg_construct_dummy);
__init[14][119].parse = Some(ipareg_parse_dummy);
__init[14][119].offset = (((1872 as i32)) as u32);
__init[14][119].n_ofst = (((4 as i32)) as u32);
__init[14][119].n_start = (0 as i32);
__init[14][119].n_end = (0 as i32);
__init[14][119].en_print = ((1 as i32)) != 0;
__init[14][119].m_ofst = (0 as u32);
__init[14][120].construct = Some(ipareg_construct_dummy);
__init[14][120].parse = Some(ipareg_parse_dummy);
__init[14][120].offset = (((1880 as i32)) as u32);
__init[14][120].n_ofst = (((4 as i32)) as u32);
__init[14][120].n_start = (0 as i32);
__init[14][120].n_end = (0 as i32);
__init[14][120].en_print = ((1 as i32)) != 0;
__init[14][120].m_ofst = (0 as u32);
__init[14][17].construct = Some(ipareg_construct_dummy);
__init[14][17].parse = Some(ipareg_parse_dummy);
__init[14][17].offset = (((144 as i32)) as u32);
__init[14][17].n_ofst = (0 as u32);
__init[14][17].n_start = (0 as i32);
__init[14][17].n_end = (0 as i32);
__init[14][17].en_print = ((1 as i32)) != 0;
__init[14][17].m_ofst = (0 as u32);
__init[14][18].construct = Some(ipareg_construct_dummy);
__init[14][18].parse = Some(ipareg_parse_dummy);
__init[14][18].offset = (((148 as i32)) as u32);
__init[14][18].n_ofst = (0 as u32);
__init[14][18].n_start = (0 as i32);
__init[14][18].n_end = (0 as i32);
__init[14][18].en_print = ((1 as i32)) != 0;
__init[14][18].m_ofst = (0 as u32);
__init[14][19].construct = Some(ipareg_construct_dummy);
__init[14][19].parse = Some(ipareg_parse_dummy);
__init[14][19].offset = (((152 as i32)) as u32);
__init[14][19].n_ofst = (0 as u32);
__init[14][19].n_start = (0 as i32);
__init[14][19].n_end = (0 as i32);
__init[14][19].en_print = ((1 as i32)) != 0;
__init[14][19].m_ofst = (0 as u32);
__init[14][20].construct = Some(ipareg_construct_dummy);
__init[14][20].parse = Some(ipareg_parse_dummy);
__init[14][20].offset = (((156 as i32)) as u32);
__init[14][20].n_ofst = (0 as u32);
__init[14][20].n_start = (0 as i32);
__init[14][20].n_end = (0 as i32);
__init[14][20].en_print = ((1 as i32)) != 0;
__init[14][20].m_ofst = (0 as u32);
__init[14][23].construct = Some(ipareg_construct_dummy);
__init[14][23].parse = Some(ipareg_parse_dummy);
__init[14][23].offset = (((160 as i32)) as u32);
__init[14][23].n_ofst = (0 as u32);
__init[14][23].n_start = (0 as i32);
__init[14][23].n_end = (0 as i32);
__init[14][23].en_print = ((1 as i32)) != 0;
__init[14][23].m_ofst = (0 as u32);
__init[14][24].construct = Some(ipareg_construct_dummy);
__init[14][24].parse = Some(ipareg_parse_dummy);
__init[14][24].offset = (((164 as i32)) as u32);
__init[14][24].n_ofst = (0 as u32);
__init[14][24].n_start = (0 as i32);
__init[14][24].n_end = (0 as i32);
__init[14][24].en_print = ((1 as i32)) != 0;
__init[14][24].m_ofst = (0 as u32);
__init[14][25].construct = Some(ipareg_construct_dummy);
__init[14][25].parse = Some(ipareg_parse_dummy);
__init[14][25].offset = (((168 as i32)) as u32);
__init[14][25].n_ofst = (0 as u32);
__init[14][25].n_start = (0 as i32);
__init[14][25].n_end = (0 as i32);
__init[14][25].en_print = ((1 as i32)) != 0;
__init[14][25].m_ofst = (0 as u32);
__init[14][26].construct = Some(ipareg_construct_dummy);
__init[14][26].parse = Some(ipareg_parse_dummy);
__init[14][26].offset = (((172 as i32)) as u32);
__init[14][26].n_ofst = (0 as u32);
__init[14][26].n_start = (0 as i32);
__init[14][26].n_end = (0 as i32);
__init[14][26].en_print = ((1 as i32)) != 0;
__init[14][26].m_ofst = (0 as u32);
__init[14][27].construct = Some(ipareg_construct_dummy);
__init[14][27].parse = Some(ipareg_parse_dummy);
__init[14][27].offset = (((176 as i32)) as u32);
__init[14][27].n_ofst = (0 as u32);
__init[14][27].n_start = (0 as i32);
__init[14][27].n_end = (0 as i32);
__init[14][27].en_print = ((1 as i32)) != 0;
__init[14][27].m_ofst = (0 as u32);
__init[14][29].construct = Some(ipareg_construct_dummy);
__init[14][29].parse = Some(ipareg_parse_dummy);
__init[14][29].offset = (((180 as i32)) as u32);
__init[14][29].n_ofst = (0 as u32);
__init[14][29].n_start = (0 as i32);
__init[14][29].n_end = (0 as i32);
__init[14][29].en_print = ((1 as i32)) != 0;
__init[14][29].m_ofst = (0 as u32);
__init[14][31].construct = Some(ipareg_construct_dummy);
__init[14][31].parse = Some(ipareg_parse_dummy);
__init[14][31].offset = (((184 as i32)) as u32);
__init[14][31].n_ofst = (0 as u32);
__init[14][31].n_start = (0 as i32);
__init[14][31].n_end = (0 as i32);
__init[14][31].en_print = ((1 as i32)) != 0;
__init[14][31].m_ofst = (0 as u32);
__init[14][32].construct = Some(ipareg_construct_dummy);
__init[14][32].parse = Some(ipareg_parse_dummy);
__init[14][32].offset = (((188 as i32)) as u32);
__init[14][32].n_ofst = (0 as u32);
__init[14][32].n_start = (0 as i32);
__init[14][32].n_end = (0 as i32);
__init[14][32].en_print = ((1 as i32)) != 0;
__init[14][32].m_ofst = (0 as u32);
__init[14][33].construct = Some(ipareg_construct_dummy);
__init[14][33].parse = Some(ipareg_parse_dummy);
__init[14][33].offset = (((192 as i32)) as u32);
__init[14][33].n_ofst = (0 as u32);
__init[14][33].n_start = (0 as i32);
__init[14][33].n_end = (0 as i32);
__init[14][33].en_print = ((1 as i32)) != 0;
__init[14][33].m_ofst = (0 as u32);
__init[14][34].construct = Some(ipareg_construct_dummy);
__init[14][34].parse = Some(ipareg_parse_dummy);
__init[14][34].offset = (((196 as i32)) as u32);
__init[14][34].n_ofst = (0 as u32);
__init[14][34].n_start = (0 as i32);
__init[14][34].n_end = (0 as i32);
__init[14][34].en_print = ((1 as i32)) != 0;
__init[14][34].m_ofst = (0 as u32);
__init[14][121].construct = Some(ipareg_construct_dummy);
__init[14][121].parse = Some(ipareg_parse_dummy);
__init[14][121].offset = (((12312 as i32)) as u32);
__init[14][121].n_ofst = (((4096 as i32)) as u32);
__init[14][121].n_start = (0 as i32);
__init[14][121].n_end = (0 as i32);
__init[14][121].en_print = ((1 as i32)) != 0;
__init[14][121].m_ofst = (0 as u32);
__init[14][122].construct = Some(ipareg_construct_dummy);
__init[14][122].parse = Some(ipareg_parse_dummy);
__init[14][122].offset = (((12320 as i32)) as u32);
__init[14][122].n_ofst = (((4096 as i32)) as u32);
__init[14][122].n_start = (0 as i32);
__init[14][122].n_end = (0 as i32);
__init[14][122].en_print = ((1 as i32)) != 0;
__init[14][122].m_ofst = (0 as u32);
__init[14][123].construct = Some(ipareg_construct_dummy);
__init[14][123].parse = Some(ipareg_parse_dummy);
__init[14][123].offset = (((12324 as i32)) as u32);
__init[14][123].n_ofst = (((4096 as i32)) as u32);
__init[14][123].n_start = (0 as i32);
__init[14][123].n_end = (0 as i32);
__init[14][123].en_print = ((1 as i32)) != 0;
__init[14][123].m_ofst = (0 as u32);
__init[14][124].construct = Some(ipareg_construct_dummy);
__init[14][124].parse = Some(ipareg_parse_dummy);
__init[14][124].offset = (((12328 as i32)) as u32);
__init[14][124].n_ofst = (((4096 as i32)) as u32);
__init[14][124].n_start = (0 as i32);
__init[14][124].n_end = (0 as i32);
__init[14][124].en_print = ((1 as i32)) != 0;
__init[14][124].m_ofst = (0 as u32);
__init[14][7].construct = Some(ipareg_construct_dummy);
__init[14][7].parse = Some(ipareg_parse_dummy);
__init[14][7].offset = (((12348 as i32)) as u32);
__init[14][7].n_ofst = (((4096 as i32)) as u32);
__init[14][7].n_start = (0 as i32);
__init[14][7].n_end = (0 as i32);
__init[14][7].en_print = ((1 as i32)) != 0;
__init[14][7].m_ofst = (0 as u32);
__init[14][8].construct = Some(ipareg_construct_dummy);
__init[14][8].parse = Some(ipareg_parse_dummy);
__init[14][8].offset = (((12352 as i32)) as u32);
__init[14][8].n_ofst = (((4096 as i32)) as u32);
__init[14][8].n_start = (0 as i32);
__init[14][8].n_end = (0 as i32);
__init[14][8].en_print = ((1 as i32)) != 0;
__init[14][8].m_ofst = (0 as u32);
__init[14][9].construct = Some(ipareg_construct_dummy);
__init[14][9].parse = Some(ipareg_parse_dummy);
__init[14][9].offset = (((12356 as i32)) as u32);
__init[14][9].n_ofst = (((4096 as i32)) as u32);
__init[14][9].n_start = (0 as i32);
__init[14][9].n_end = (0 as i32);
__init[14][9].en_print = ((1 as i32)) != 0;
__init[14][9].m_ofst = (0 as u32);
__init[14][51].construct = Some(ipareg_construct_dummy);
__init[14][51].parse = Some(ipareg_parse_dummy);
__init[14][51].offset = (((2148 as i32)) as u32);
__init[14][51].n_ofst = (((112 as i32)) as u32);
__init[14][51].n_start = (0 as i32);
__init[14][51].n_end = (22 as i32);
__init[14][51].en_print = ((1 as i32)) != 0;
__init[14][51].m_ofst = (0 as u32);
__init[14][61].construct = Some(ipareg_construct_dummy);
__init[14][61].parse = Some(ipareg_parse_dummy);
__init[14][61].offset = (((3272 as i32)) as u32);
__init[14][61].n_ofst = (((112 as i32)) as u32);
__init[14][61].n_start = (10 as i32);
__init[14][61].n_end = (22 as i32);
__init[14][61].en_print = ((1 as i32)) != 0;
__init[14][61].m_ofst = (0 as u32);
__init[14][62].construct = Some(ipareg_construct_endp_init_rsrc_grp_n_v3_5);
__init[14][62].parse = Some(ipareg_parse_dummy);
__init[14][62].offset = (((2104 as i32)) as u32);
__init[14][62].n_ofst = (((112 as i32)) as u32);
__init[14][62].n_start = (0 as i32);
__init[14][62].n_end = (22 as i32);
__init[14][62].en_print = ((1 as i32)) != 0;
__init[14][62].m_ofst = (0 as u32);
__init[14][74].construct = Some(ipareg_construct_dummy);
__init[14][74].parse = Some(ipareg_parse_dummy);
__init[14][74].offset = (((3264 as i32)) as u32);
__init[14][74].n_ofst = (((112 as i32)) as u32);
__init[14][74].n_start = (10 as i32);
__init[14][74].n_end = (22 as i32);
__init[14][74].en_print = ((1 as i32)) != 0;
__init[14][74].m_ofst = (0 as u32);
__init[16][94].construct = Some(ipareg_construct_idle_indication_cfg);
__init[16][94].parse = Some(ipareg_parse_dummy);
__init[16][94].offset = (((576 as i32)) as u32);
__init[16][94].n_ofst = (0 as u32);
__init[16][94].n_start = (0 as i32);
__init[16][94].n_end = (0 as i32);
__init[16][94].en_print = ((0 as i32)) != 0;
__init[16][94].m_ofst = (0 as u32);
__init[16][53].construct = Some(ipareg_construct_endp_init_hol_block_timer_n_v4_2);
__init[16][53].parse = Some(ipareg_parse_dummy);
__init[16][53].offset = (((2096 as i32)) as u32);
__init[16][53].n_ofst = (((112 as i32)) as u32);
__init[16][53].n_start = (8 as i32);
__init[16][53].n_end = (16 as i32);
__init[16][53].en_print = ((1 as i32)) != 0;
__init[16][53].m_ofst = (0 as u32);
__init[16][75].construct = Some(ipareg_construct_dummy);
__init[16][75].parse = Some(ipareg_parse_dummy);
__init[16][75].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[16][75].n_ofst = (0 as u32);
__init[16][75].n_start = (0 as i32);
__init[16][75].n_end = (0 as i32);
__init[16][75].en_print = ((0 as i32)) != 0;
__init[16][75].m_ofst = (0 as u32);
__init[16][90].construct = Some(ipareg_construct_dummy);
__init[16][90].parse = Some(ipareg_parse_dummy);
__init[16][90].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[16][90].n_ofst = (0 as u32);
__init[16][90].n_start = (0 as i32);
__init[16][90].n_end = (0 as i32);
__init[16][90].en_print = ((0 as i32)) != 0;
__init[16][90].m_ofst = (0 as u32);
__init[16][68].construct = Some(ipareg_construct_dummy);
__init[16][68].parse = Some(ipareg_parse_dummy);
__init[16][68].offset = (((328 as i32)) as u32);
__init[16][68].n_ofst = (0 as u32);
__init[16][68].n_start = (0 as i32);
__init[16][68].n_end = (0 as i32);
__init[16][68].en_print = ((0 as i32)) != 0;
__init[16][68].m_ofst = (0 as u32);
__init[17][76].construct = Some(ipareg_construct_rsrg_grp_xy_v4_5);
__init[17][76].parse = Some(ipareg_parse_dummy);
__init[17][76].offset = (((1024 as i32)) as u32);
__init[17][76].n_ofst = (((32 as i32)) as u32);
__init[17][76].n_start = (0 as i32);
__init[17][76].n_end = (0 as i32);
__init[17][76].en_print = ((0 as i32)) != 0;
__init[17][76].m_ofst = (0 as u32);
__init[17][77].construct = Some(ipareg_construct_rsrg_grp_xy_v4_5);
__init[17][77].parse = Some(ipareg_parse_dummy);
__init[17][77].offset = (((1028 as i32)) as u32);
__init[17][77].n_ofst = (((32 as i32)) as u32);
__init[17][77].n_start = (0 as i32);
__init[17][77].n_end = (0 as i32);
__init[17][77].en_print = ((0 as i32)) != 0;
__init[17][77].m_ofst = (0 as u32);
__init[17][78].construct = Some(ipareg_construct_rsrg_grp_xy_v4_5);
__init[17][78].parse = Some(ipareg_parse_dummy);
__init[17][78].offset = (((1032 as i32)) as u32);
__init[17][78].n_ofst = (((32 as i32)) as u32);
__init[17][78].n_start = (0 as i32);
__init[17][78].n_end = (0 as i32);
__init[17][78].en_print = ((0 as i32)) != 0;
__init[17][78].m_ofst = (0 as u32);
__init[17][80].construct = Some(ipareg_construct_rsrg_grp_xy_v4_5);
__init[17][80].parse = Some(ipareg_parse_dummy);
__init[17][80].offset = (((1280 as i32)) as u32);
__init[17][80].n_ofst = (((32 as i32)) as u32);
__init[17][80].n_start = (0 as i32);
__init[17][80].n_end = (0 as i32);
__init[17][80].en_print = ((0 as i32)) != 0;
__init[17][80].m_ofst = (0 as u32);
__init[17][81].construct = Some(ipareg_construct_rsrg_grp_xy_v4_5);
__init[17][81].parse = Some(ipareg_parse_dummy);
__init[17][81].offset = (((1284 as i32)) as u32);
__init[17][81].n_ofst = (((32 as i32)) as u32);
__init[17][81].n_start = (0 as i32);
__init[17][81].n_end = (0 as i32);
__init[17][81].en_print = ((0 as i32)) != 0;
__init[17][81].m_ofst = (0 as u32);
__init[17][82].construct = Some(ipareg_construct_rsrg_grp_xy_v4_5);
__init[17][82].parse = Some(ipareg_parse_dummy);
__init[17][82].offset = (((1288 as i32)) as u32);
__init[17][82].n_ofst = (((32 as i32)) as u32);
__init[17][82].n_start = (0 as i32);
__init[17][82].n_end = (0 as i32);
__init[17][82].en_print = ((0 as i32)) != 0;
__init[17][82].m_ofst = (0 as u32);
__init[17][86].construct = Some(ipareg_construct_rx_hps_clients_depth0_v4_5);
__init[17][86].parse = Some(ipareg_parse_dummy);
__init[17][86].offset = (((9156 as i32)) as u32);
__init[17][86].n_ofst = (0 as u32);
__init[17][86].n_start = (0 as i32);
__init[17][86].n_end = (0 as i32);
__init[17][86].en_print = ((0 as i32)) != 0;
__init[17][86].m_ofst = (0 as u32);
__init[17][88].construct = Some(ipareg_construct_rx_hps_clients_depth0_v4_5);
__init[17][88].parse = Some(ipareg_parse_dummy);
__init[17][88].offset = (((9164 as i32)) as u32);
__init[17][88].n_ofst = (0 as u32);
__init[17][88].n_start = (0 as i32);
__init[17][88].n_end = (0 as i32);
__init[17][88].en_print = ((0 as i32)) != 0;
__init[17][88].m_ofst = (0 as u32);
__init[17][10].construct = Some(ipareg_construct_dummy);
__init[17][10].parse = Some(ipareg_parse_dummy);
__init[17][10].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][10].n_ofst = (0 as u32);
__init[17][10].n_start = (0 as i32);
__init[17][10].n_end = (0 as i32);
__init[17][10].en_print = ((0 as i32)) != 0;
__init[17][10].m_ofst = (0 as u32);
__init[17][16].construct = Some(ipareg_construct_comp_cfg_v4_5);
__init[17][16].parse = Some(ipareg_parse_comp_cfg_v4_5);
__init[17][16].offset = (((60 as i32)) as u32);
__init[17][16].n_ofst = (0 as u32);
__init[17][16].n_start = (0 as i32);
__init[17][16].n_end = (0 as i32);
__init[17][16].en_print = ((0 as i32)) != 0;
__init[17][16].m_ofst = (0 as u32);
__init[17][17].construct = Some(ipareg_construct_dummy);
__init[17][17].parse = Some(ipareg_parse_state_tx_wrapper_v4_5);
__init[17][17].offset = (((144 as i32)) as u32);
__init[17][17].n_ofst = (0 as u32);
__init[17][17].n_start = (0 as i32);
__init[17][17].n_end = (0 as i32);
__init[17][17].en_print = ((1 as i32)) != 0;
__init[17][17].m_ofst = (0 as u32);
__init[17][20].construct = Some(ipareg_construct_dummy);
__init[17][20].parse = Some(ipareg_parse_dummy);
__init[17][20].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][20].n_ofst = (0 as u32);
__init[17][20].n_start = (0 as i32);
__init[17][20].n_end = (0 as i32);
__init[17][20].en_print = ((0 as i32)) != 0;
__init[17][20].m_ofst = (0 as u32);
__init[17][21].construct = Some(ipareg_construct_dummy);
__init[17][21].parse = Some(ipareg_parse_dummy);
__init[17][21].offset = (((156 as i32)) as u32);
__init[17][21].n_ofst = (0 as u32);
__init[17][21].n_start = (0 as i32);
__init[17][21].n_end = (0 as i32);
__init[17][21].en_print = ((1 as i32)) != 0;
__init[17][21].m_ofst = (0 as u32);
__init[17][22].construct = Some(ipareg_construct_dummy);
__init[17][22].parse = Some(ipareg_parse_dummy);
__init[17][22].offset = (((204 as i32)) as u32);
__init[17][22].n_ofst = (0 as u32);
__init[17][22].n_start = (0 as i32);
__init[17][22].n_end = (0 as i32);
__init[17][22].en_print = ((1 as i32)) != 0;
__init[17][22].m_ofst = (0 as u32);
__init[17][30].construct = Some(ipareg_construct_dummy);
__init[17][30].parse = Some(ipareg_parse_dummy);
__init[17][30].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][30].n_ofst = (0 as u32);
__init[17][30].n_start = (0 as i32);
__init[17][30].n_end = (0 as i32);
__init[17][30].en_print = ((0 as i32)) != 0;
__init[17][30].m_ofst = (0 as u32);
__init[17][35].construct = Some(ipareg_construct_dummy);
__init[17][35].parse = Some(ipareg_parse_dummy);
__init[17][35].offset = (((200 as i32)) as u32);
__init[17][35].n_ofst = (0 as u32);
__init[17][35].n_start = (0 as i32);
__init[17][35].n_end = (0 as i32);
__init[17][35].en_print = ((1 as i32)) != 0;
__init[17][35].m_ofst = (0 as u32);
__init[17][36].construct = Some(ipareg_construct_dummy);
__init[17][36].parse = Some(ipareg_parse_dummy);
__init[17][36].offset = (((208 as i32)) as u32);
__init[17][36].n_ofst = (0 as u32);
__init[17][36].n_start = (0 as i32);
__init[17][36].n_end = (0 as i32);
__init[17][36].en_print = ((1 as i32)) != 0;
__init[17][36].m_ofst = (0 as u32);
__init[17][37].construct = Some(ipareg_construct_dummy);
__init[17][37].parse = Some(ipareg_parse_state_coal_master);
__init[17][37].offset = (((212 as i32)) as u32);
__init[17][37].n_ofst = (0 as u32);
__init[17][37].n_start = (0 as i32);
__init[17][37].n_end = (0 as i32);
__init[17][37].en_print = ((1 as i32)) != 0;
__init[17][37].m_ofst = (0 as u32);
__init[17][38].construct = Some(ipareg_construct_dummy);
__init[17][38].parse = Some(ipareg_parse_dummy);
__init[17][38].offset = (((216 as i32)) as u32);
__init[17][38].n_ofst = (0 as u32);
__init[17][38].n_start = (0 as i32);
__init[17][38].n_end = (0 as i32);
__init[17][38].en_print = ((1 as i32)) != 0;
__init[17][38].m_ofst = (0 as u32);
__init[17][39].construct = Some(ipareg_construct_dummy);
__init[17][39].parse = Some(ipareg_parse_dummy);
__init[17][39].offset = (((220 as i32)) as u32);
__init[17][39].n_ofst = (0 as u32);
__init[17][39].n_start = (0 as i32);
__init[17][39].n_end = (0 as i32);
__init[17][39].en_print = ((1 as i32)) != 0;
__init[17][39].m_ofst = (0 as u32);
__init[17][40].construct = Some(ipareg_construct_dummy);
__init[17][40].parse = Some(ipareg_parse_dummy);
__init[17][40].offset = (((224 as i32)) as u32);
__init[17][40].n_ofst = (0 as u32);
__init[17][40].n_start = (0 as i32);
__init[17][40].n_end = (0 as i32);
__init[17][40].en_print = ((1 as i32)) != 0;
__init[17][40].m_ofst = (0 as u32);
__init[17][74].construct = Some(ipareg_construct_dummy);
__init[17][74].parse = Some(ipareg_parse_dummy);
__init[17][74].offset = (((2144 as i32)) as u32);
__init[17][74].n_ofst = (((112 as i32)) as u32);
__init[17][74].n_start = (13 as i32);
__init[17][74].n_end = (30 as i32);
__init[17][74].en_print = ((1 as i32)) != 0;
__init[17][74].m_ofst = (0 as u32);
__init[17][46].construct = Some(ipareg_construct_endp_init_mode_n_v4_5);
__init[17][46].parse = Some(ipareg_parse_dummy);
__init[17][46].offset = (((2080 as i32)) as u32);
__init[17][46].n_ofst = (((112 as i32)) as u32);
__init[17][46].n_start = (0 as i32);
__init[17][46].n_end = (12 as i32);
__init[17][46].en_print = ((1 as i32)) != 0;
__init[17][46].m_ofst = (0 as u32);
__init[17][93].construct = Some(ipareg_construct_tx_cfg_v4_5);
__init[17][93].parse = Some(ipareg_parse_tx_cfg_v4_5);
__init[17][93].offset = (((508 as i32)) as u32);
__init[17][93].n_ofst = (0 as u32);
__init[17][93].n_start = (0 as i32);
__init[17][93].n_end = (0 as i32);
__init[17][93].en_print = ((0 as i32)) != 0;
__init[17][93].m_ofst = (0 as u32);
__init[17][99].construct = Some(ipareg_construct_clkon_cfg_v4_5);
__init[17][99].parse = Some(ipareg_parse_clkon_cfg_v4_5);
__init[17][99].offset = (((68 as i32)) as u32);
__init[17][99].n_ofst = (0 as u32);
__init[17][99].n_start = (0 as i32);
__init[17][99].n_end = (0 as i32);
__init[17][99].en_print = ((0 as i32)) != 0;
__init[17][99].m_ofst = (0 as u32);
__init[17][100].construct = Some(ipareg_construct_qtime_timestamp_cfg);
__init[17][100].parse = Some(ipareg_parse_dummy);
__init[17][100].offset = (((588 as i32)) as u32);
__init[17][100].n_ofst = (0 as u32);
__init[17][100].n_start = (0 as i32);
__init[17][100].n_end = (0 as i32);
__init[17][100].en_print = ((1 as i32)) != 0;
__init[17][100].m_ofst = (0 as u32);
__init[17][101].construct = Some(ipareg_construct_timers_pulse_gran_cfg);
__init[17][101].parse = Some(ipareg_parse_timers_pulse_gran_cfg);
__init[17][101].offset = (((596 as i32)) as u32);
__init[17][101].n_ofst = (0 as u32);
__init[17][101].n_start = (0 as i32);
__init[17][101].n_end = (0 as i32);
__init[17][101].en_print = ((1 as i32)) != 0;
__init[17][101].m_ofst = (0 as u32);
__init[17][102].construct = Some(ipareg_construct_timers_xo_clk_div_cfg);
__init[17][102].parse = Some(ipareg_parse_timers_xo_clk_div_cfg);
__init[17][102].offset = (((592 as i32)) as u32);
__init[17][102].n_ofst = (0 as u32);
__init[17][102].n_start = (0 as i32);
__init[17][102].n_end = (0 as i32);
__init[17][102].en_print = ((1 as i32)) != 0;
__init[17][102].m_ofst = (0 as u32);
__init[17][103].construct = Some(ipareg_construct_dummy);
__init[17][103].parse = Some(ipareg_parse_dummy);
__init[17][103].offset = (((1792 as i32)) as u32);
__init[17][103].n_ofst = (((4 as i32)) as u32);
__init[17][103].n_start = (0 as i32);
__init[17][103].n_end = (0 as i32);
__init[17][103].en_print = ((0 as i32)) != 0;
__init[17][103].m_ofst = (0 as u32);
__init[17][104].construct = Some(ipareg_construct_dummy);
__init[17][104].parse = Some(ipareg_parse_dummy);
__init[17][104].offset = (((1800 as i32)) as u32);
__init[17][104].n_ofst = (((4 as i32)) as u32);
__init[17][104].n_start = (0 as i32);
__init[17][104].n_end = (0 as i32);
__init[17][104].en_print = ((0 as i32)) != 0;
__init[17][104].m_ofst = (0 as u32);
__init[17][105].construct = Some(ipareg_construct_dummy);
__init[17][105].parse = Some(ipareg_parse_dummy);
__init[17][105].offset = (((1808 as i32)) as u32);
__init[17][105].n_ofst = (((4 as i32)) as u32);
__init[17][105].n_start = (0 as i32);
__init[17][105].n_end = (0 as i32);
__init[17][105].en_print = ((0 as i32)) != 0;
__init[17][105].m_ofst = (0 as u32);
__init[17][106].construct = Some(ipareg_construct_dummy);
__init[17][106].parse = Some(ipareg_parse_dummy);
__init[17][106].offset = (((1816 as i32)) as u32);
__init[17][106].n_ofst = (((4 as i32)) as u32);
__init[17][106].n_start = (0 as i32);
__init[17][106].n_end = (0 as i32);
__init[17][106].en_print = ((0 as i32)) != 0;
__init[17][106].m_ofst = (0 as u32);
__init[17][107].construct = Some(ipareg_construct_dummy);
__init[17][107].parse = Some(ipareg_parse_dummy);
__init[17][107].offset = (((1824 as i32)) as u32);
__init[17][107].n_ofst = (0 as u32);
__init[17][107].n_start = (0 as i32);
__init[17][107].n_end = (0 as i32);
__init[17][107].en_print = ((0 as i32)) != 0;
__init[17][107].m_ofst = (0 as u32);
__init[17][108].construct = Some(ipareg_construct_dummy);
__init[17][108].parse = Some(ipareg_parse_dummy);
__init[17][108].offset = (((1828 as i32)) as u32);
__init[17][108].n_ofst = (0 as u32);
__init[17][108].n_start = (0 as i32);
__init[17][108].n_end = (0 as i32);
__init[17][108].en_print = ((0 as i32)) != 0;
__init[17][108].m_ofst = (0 as u32);
__init[17][109].construct = Some(ipareg_construct_dummy);
__init[17][109].parse = Some(ipareg_parse_dummy);
__init[17][109].offset = (((1832 as i32)) as u32);
__init[17][109].n_ofst = (0 as u32);
__init[17][109].n_start = (0 as i32);
__init[17][109].n_end = (0 as i32);
__init[17][109].en_print = ((0 as i32)) != 0;
__init[17][109].m_ofst = (0 as u32);
__init[17][110].construct = Some(ipareg_construct_dummy);
__init[17][110].parse = Some(ipareg_parse_dummy);
__init[17][110].offset = (((1836 as i32)) as u32);
__init[17][110].n_ofst = (0 as u32);
__init[17][110].n_start = (0 as i32);
__init[17][110].n_end = (0 as i32);
__init[17][110].en_print = ((0 as i32)) != 0;
__init[17][110].m_ofst = (0 as u32);
__init[17][119].construct = Some(ipareg_construct_dummy);
__init[17][119].parse = Some(ipareg_parse_dummy);
__init[17][119].offset = (((1872 as i32)) as u32);
__init[17][119].n_ofst = (((4 as i32)) as u32);
__init[17][119].n_start = (0 as i32);
__init[17][119].n_end = (0 as i32);
__init[17][119].en_print = ((1 as i32)) != 0;
__init[17][119].m_ofst = (0 as u32);
__init[17][120].construct = Some(ipareg_construct_dummy);
__init[17][120].parse = Some(ipareg_parse_dummy);
__init[17][120].offset = (((1880 as i32)) as u32);
__init[17][120].n_ofst = (((4 as i32)) as u32);
__init[17][120].n_start = (0 as i32);
__init[17][120].n_end = (0 as i32);
__init[17][120].en_print = ((1 as i32)) != 0;
__init[17][120].m_ofst = (0 as u32);
__init[17][55].construct = Some(ipareg_construct_dummy);
__init[17][55].parse = Some(ipareg_parse_dummy);
__init[17][55].offset = (((2108 as i32)) as u32);
__init[17][55].n_ofst = (((112 as i32)) as u32);
__init[17][55].n_start = (0 as i32);
__init[17][55].n_end = (12 as i32);
__init[17][55].en_print = ((1 as i32)) != 0;
__init[17][55].m_ofst = (0 as u32);
__init[17][57].construct = Some(ipareg_construct_endp_init_cfg_n);
__init[17][57].parse = Some(ipareg_parse_dummy);
__init[17][57].offset = (((2056 as i32)) as u32);
__init[17][57].n_ofst = (((112 as i32)) as u32);
__init[17][57].n_start = (0 as i32);
__init[17][57].n_end = (30 as i32);
__init[17][57].en_print = ((1 as i32)) != 0;
__init[17][57].m_ofst = (0 as u32);
__init[17][54].construct = Some(ipareg_construct_endp_init_deaggr_n_v4_5);
__init[17][54].parse = Some(ipareg_parse_dummy);
__init[17][54].offset = (((2100 as i32)) as u32);
__init[17][54].n_ofst = (((112 as i32)) as u32);
__init[17][54].n_start = (0 as i32);
__init[17][54].n_end = (12 as i32);
__init[17][54].en_print = ((1 as i32)) != 0;
__init[17][54].m_ofst = (0 as u32);
__init[17][49].construct = Some(ipareg_construct_endp_init_ctrl_n_v4_0);
__init[17][49].parse = Some(ipareg_parse_dummy);
__init[17][49].offset = (((2048 as i32)) as u32);
__init[17][49].n_ofst = (((112 as i32)) as u32);
__init[17][49].n_start = (0 as i32);
__init[17][49].n_end = (30 as i32);
__init[17][49].en_print = ((1 as i32)) != 0;
__init[17][49].m_ofst = (0 as u32);
__init[17][50].construct = Some(ipareg_construct_endp_init_ctrl_scnd_n);
__init[17][50].parse = Some(ipareg_parse_dummy);
__init[17][50].offset = (((2052 as i32)) as u32);
__init[17][50].n_ofst = (((112 as i32)) as u32);
__init[17][50].n_start = (0 as i32);
__init[17][50].n_end = (30 as i32);
__init[17][50].en_print = ((1 as i32)) != 0;
__init[17][50].m_ofst = (0 as u32);
__init[17][51].construct = Some(ipareg_construct_dummy);
__init[17][51].parse = Some(ipareg_parse_dummy);
__init[17][51].offset = (((2148 as i32)) as u32);
__init[17][51].n_ofst = (((112 as i32)) as u32);
__init[17][51].n_start = (0 as i32);
__init[17][51].n_end = (30 as i32);
__init[17][51].en_print = ((1 as i32)) != 0;
__init[17][51].m_ofst = (0 as u32);
__init[17][61].construct = Some(ipareg_construct_dummy);
__init[17][61].parse = Some(ipareg_parse_dummy);
__init[17][61].offset = (((3272 as i32)) as u32);
__init[17][61].n_ofst = (((112 as i32)) as u32);
__init[17][61].n_start = (13 as i32);
__init[17][61].n_end = (30 as i32);
__init[17][61].en_print = ((1 as i32)) != 0;
__init[17][61].m_ofst = (0 as u32);
__init[17][75].construct = Some(ipareg_construct_hash_cfg_n);
__init[17][75].parse = Some(ipareg_parse_hash_cfg_n);
__init[17][75].offset = (((2140 as i32)) as u32);
__init[17][75].n_ofst = (((112 as i32)) as u32);
__init[17][75].n_start = (0 as i32);
__init[17][75].n_end = (31 as i32);
__init[17][75].en_print = ((1 as i32)) != 0;
__init[17][75].m_ofst = (0 as u32);
__init[17][73].construct = Some(ipareg_construct_endp_status_n_v4_5);
__init[17][73].parse = Some(ipareg_parse_dummy);
__init[17][73].offset = (((2112 as i32)) as u32);
__init[17][73].n_ofst = (((112 as i32)) as u32);
__init[17][73].n_start = (0 as i32);
__init[17][73].n_end = (30 as i32);
__init[17][73].en_print = ((1 as i32)) != 0;
__init[17][73].m_ofst = (0 as u32);
__init[17][47].construct = Some(ipareg_construct_endp_init_nat_n);
__init[17][47].parse = Some(ipareg_parse_dummy);
__init[17][47].offset = (((2060 as i32)) as u32);
__init[17][47].n_ofst = (((112 as i32)) as u32);
__init[17][47].n_start = (0 as i32);
__init[17][47].n_end = (12 as i32);
__init[17][47].en_print = ((1 as i32)) != 0;
__init[17][47].m_ofst = (0 as u32);
__init[17][48].construct = Some(ipareg_construct_endp_init_conn_track_n);
__init[17][48].parse = Some(ipareg_parse_dummy);
__init[17][48].offset = (((2128 as i32)) as u32);
__init[17][48].n_ofst = (((112 as i32)) as u32);
__init[17][48].n_start = (0 as i32);
__init[17][48].n_end = (12 as i32);
__init[17][48].en_print = ((1 as i32)) != 0;
__init[17][48].m_ofst = (0 as u32);
__init[17][62].construct = Some(ipareg_construct_endp_init_rsrc_grp_n_v4_5);
__init[17][62].parse = Some(ipareg_parse_dummy);
__init[17][62].offset = (((2104 as i32)) as u32);
__init[17][62].n_ofst = (((112 as i32)) as u32);
__init[17][62].n_start = (0 as i32);
__init[17][62].n_end = (30 as i32);
__init[17][62].en_print = ((1 as i32)) != 0;
__init[17][62].m_ofst = (0 as u32);
__init[17][111].construct = Some(ipareg_construct_dummy);
__init[17][111].parse = Some(ipareg_parse_dummy);
__init[17][111].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][111].n_ofst = (0 as u32);
__init[17][111].n_start = (0 as i32);
__init[17][111].n_end = (0 as i32);
__init[17][111].en_print = ((0 as i32)) != 0;
__init[17][111].m_ofst = (0 as u32);
__init[17][112].construct = Some(ipareg_construct_dummy);
__init[17][112].parse = Some(ipareg_parse_dummy);
__init[17][112].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][112].n_ofst = (0 as u32);
__init[17][112].n_start = (0 as i32);
__init[17][112].n_end = (0 as i32);
__init[17][112].en_print = ((0 as i32)) != 0;
__init[17][112].m_ofst = (0 as u32);
__init[17][113].construct = Some(ipareg_construct_dummy);
__init[17][113].parse = Some(ipareg_parse_dummy);
__init[17][113].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][113].n_ofst = (0 as u32);
__init[17][113].n_start = (0 as i32);
__init[17][113].n_end = (0 as i32);
__init[17][113].en_print = ((0 as i32)) != 0;
__init[17][113].m_ofst = (0 as u32);
__init[17][114].construct = Some(ipareg_construct_dummy);
__init[17][114].parse = Some(ipareg_parse_dummy);
__init[17][114].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][114].n_ofst = (0 as u32);
__init[17][114].n_start = (0 as i32);
__init[17][114].n_end = (0 as i32);
__init[17][114].en_print = ((0 as i32)) != 0;
__init[17][114].m_ofst = (0 as u32);
__init[17][115].construct = Some(ipareg_construct_dummy);
__init[17][115].parse = Some(ipareg_parse_dummy);
__init[17][115].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][115].n_ofst = (0 as u32);
__init[17][115].n_start = (0 as i32);
__init[17][115].n_end = (0 as i32);
__init[17][115].en_print = ((0 as i32)) != 0;
__init[17][115].m_ofst = (0 as u32);
__init[17][116].construct = Some(ipareg_construct_dummy);
__init[17][116].parse = Some(ipareg_parse_dummy);
__init[17][116].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][116].n_ofst = (0 as u32);
__init[17][116].n_start = (0 as i32);
__init[17][116].n_end = (0 as i32);
__init[17][116].en_print = ((0 as i32)) != 0;
__init[17][116].m_ofst = (0 as u32);
__init[17][117].construct = Some(ipareg_construct_dummy);
__init[17][117].parse = Some(ipareg_parse_dummy);
__init[17][117].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][117].n_ofst = (0 as u32);
__init[17][117].n_start = (0 as i32);
__init[17][117].n_end = (0 as i32);
__init[17][117].en_print = ((0 as i32)) != 0;
__init[17][117].m_ofst = (0 as u32);
__init[17][118].construct = Some(ipareg_construct_dummy);
__init[17][118].parse = Some(ipareg_parse_dummy);
__init[17][118].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[17][118].n_ofst = (0 as u32);
__init[17][118].n_start = (0 as i32);
__init[17][118].n_end = (0 as i32);
__init[17][118].en_print = ((0 as i32)) != 0;
__init[17][118].m_ofst = (0 as u32);
__init[17][95].construct = Some(ipareg_construct_dummy);
__init[17][95].parse = Some(ipareg_parse_dummy);
__init[17][95].offset = (((9584 as i32)) as u32);
__init[17][95].n_ofst = (0 as u32);
__init[17][95].n_start = (0 as i32);
__init[17][95].n_end = (0 as i32);
__init[17][95].en_print = ((0 as i32)) != 0;
__init[17][95].m_ofst = (0 as u32);
__init[17][96].construct = Some(ipareg_construct_dummy);
__init[17][96].parse = Some(ipareg_parse_dummy);
__init[17][96].offset = (((9588 as i32)) as u32);
__init[17][96].n_ofst = (0 as u32);
__init[17][96].n_start = (0 as i32);
__init[17][96].n_end = (0 as i32);
__init[17][96].en_print = ((0 as i32)) != 0;
__init[17][96].m_ofst = (0 as u32);
__init[17][97].construct = Some(ipareg_construct_dummy);
__init[17][97].parse = Some(ipareg_parse_dummy);
__init[17][97].offset = (((9592 as i32)) as u32);
__init[17][97].n_ofst = (0 as u32);
__init[17][97].n_start = (0 as i32);
__init[17][97].n_end = (0 as i32);
__init[17][97].en_print = ((0 as i32)) != 0;
__init[17][97].m_ofst = (0 as u32);
__init[17][98].construct = Some(ipareg_construct_dummy);
__init[17][98].parse = Some(ipareg_parse_dummy);
__init[17][98].offset = (((9596 as i32)) as u32);
__init[17][98].n_ofst = (0 as u32);
__init[17][98].n_start = (0 as i32);
__init[17][98].n_end = (0 as i32);
__init[17][98].en_print = ((0 as i32)) != 0;
__init[17][98].m_ofst = (0 as u32);
__init[17][14].construct = Some(ipareg_construct_dummy);
__init[17][14].parse = Some(ipareg_parse_dummy);
__init[17][14].offset = (((88 as i32)) as u32);
__init[17][14].n_ofst = (0 as u32);
__init[17][14].n_start = (0 as i32);
__init[17][14].n_end = (0 as i32);
__init[17][14].en_print = ((1 as i32)) != 0;
__init[17][14].m_ofst = (0 as u32);
__init[17][52].construct = Some(ipareg_construct_endp_init_hol_block_en_n);
__init[17][52].parse = Some(ipareg_parse_dummy);
__init[17][52].offset = (((2092 as i32)) as u32);
__init[17][52].n_ofst = (((112 as i32)) as u32);
__init[17][52].n_start = (13 as i32);
__init[17][52].n_end = (30 as i32);
__init[17][52].en_print = ((1 as i32)) != 0;
__init[17][52].m_ofst = (0 as u32);
__init[17][53].construct = Some(ipareg_construct_endp_init_hol_block_timer_n_v4_5);
__init[17][53].parse = Some(ipareg_parse_dummy);
__init[17][53].offset = (((2096 as i32)) as u32);
__init[17][53].n_ofst = (((112 as i32)) as u32);
__init[17][53].n_start = (13 as i32);
__init[17][53].n_end = (30 as i32);
__init[17][53].en_print = ((1 as i32)) != 0;
__init[17][53].m_ofst = (0 as u32);
__init[17][43].construct = Some(ipareg_construct_endp_init_aggr_n_v4_5);
__init[17][43].parse = Some(ipareg_parse_endp_init_aggr_n_v4_5);
__init[17][43].offset = (((2084 as i32)) as u32);
__init[17][43].n_ofst = (((112 as i32)) as u32);
__init[17][43].n_start = (0 as i32);
__init[17][43].n_end = (30 as i32);
__init[17][43].en_print = ((1 as i32)) != 0;
__init[17][43].m_ofst = (0 as u32);
__init[17][64].construct = Some(ipareg_construct_dummy);
__init[17][64].parse = Some(ipareg_parse_dummy);
__init[17][64].offset = (((65536 as i32)) as u32);
__init[17][64].n_ofst = (((4 as i32)) as u32);
__init[17][64].n_start = (0 as i32);
__init[17][64].n_end = (0 as i32);
__init[17][64].en_print = ((0 as i32)) != 0;
__init[17][64].m_ofst = (0 as u32);
__init[17][41].construct = Some(ipareg_construct_endp_init_hdr_n_v4_5);
__init[17][41].parse = Some(ipareg_parse_dummy);
__init[17][41].offset = (((2064 as i32)) as u32);
__init[17][41].n_ofst = (((112 as i32)) as u32);
__init[17][41].n_start = (0 as i32);
__init[17][41].n_end = (30 as i32);
__init[17][41].en_print = ((1 as i32)) != 0;
__init[17][41].m_ofst = (0 as u32);
__init[17][42].construct = Some(ipareg_construct_endp_init_hdr_ext_n_v4_5);
__init[17][42].parse = Some(ipareg_parse_dummy);
__init[17][42].offset = (((2068 as i32)) as u32);
__init[17][42].n_ofst = (((112 as i32)) as u32);
__init[17][42].n_start = (0 as i32);
__init[17][42].n_end = (30 as i32);
__init[17][42].en_print = ((1 as i32)) != 0;
__init[17][42].m_ofst = (0 as u32);
__init[17][60].construct = Some(ipareg_construct_endp_init_hdr_metadata_n);
__init[17][60].parse = Some(ipareg_parse_dummy);
__init[17][60].offset = (((2076 as i32)) as u32);
__init[17][60].n_ofst = (((112 as i32)) as u32);
__init[17][60].n_start = (0 as i32);
__init[17][60].n_end = (12 as i32);
__init[17][60].en_print = ((1 as i32)) != 0;
__init[17][60].m_ofst = (0 as u32);
__init[17][59].construct = Some(ipareg_construct_endp_init_hdr_metadata_mask_n);
__init[17][59].parse = Some(ipareg_parse_dummy);
__init[17][59].offset = (((2072 as i32)) as u32);
__init[17][59].n_ofst = (((112 as i32)) as u32);
__init[17][59].n_start = (13 as i32);
__init[17][59].n_end = (30 as i32);
__init[17][59].en_print = ((1 as i32)) != 0;
__init[17][59].m_ofst = (0 as u32);
__init[17][66].construct = Some(ipareg_construct_dummy);
__init[17][66].parse = Some(ipareg_parse_dummy);
__init[17][66].offset = (((532480 as i32)) as u32);
__init[17][66].n_ofst = (((4 as i32)) as u32);
__init[17][66].n_start = (0 as i32);
__init[17][66].n_end = (0 as i32);
__init[17][66].en_print = ((0 as i32)) != 0;
__init[17][66].m_ofst = (((128 as i32)) as u32);
__init[17][128].construct = Some(ipareg_construct_coal_evict_lru);
__init[17][128].parse = Some(ipareg_parse_coal_evict_lru);
__init[17][128].offset = (((6156 as i32)) as u32);
__init[17][128].n_ofst = (0 as u32);
__init[17][128].n_start = (0 as i32);
__init[17][128].n_end = (0 as i32);
__init[17][128].en_print = ((0 as i32)) != 0;
__init[17][128].m_ofst = (0 as u32);
__init[17][129].construct = Some(ipareg_construct_coal_qmap_cfg);
__init[17][129].parse = Some(ipareg_parse_coal_qmap_cfg);
__init[17][129].offset = (((6160 as i32)) as u32);
__init[17][129].n_ofst = (0 as u32);
__init[17][129].n_start = (0 as i32);
__init[17][129].n_end = (0 as i32);
__init[17][129].en_print = ((0 as i32)) != 0;
__init[17][129].m_ofst = (0 as u32);
__init[17][143].construct = Some(ipareg_construct_nat_uc_external_cfg);
__init[17][143].parse = Some(ipareg_parse_nat_uc_external_cfg);
__init[17][143].offset = (((512 as i32)) as u32);
__init[17][143].n_ofst = (0 as u32);
__init[17][143].n_start = (0 as i32);
__init[17][143].n_end = (0 as i32);
__init[17][143].en_print = ((0 as i32)) != 0;
__init[17][143].m_ofst = (0 as u32);
__init[17][144].construct = Some(ipareg_construct_nat_uc_local_cfg);
__init[17][144].parse = Some(ipareg_parse_nat_uc_local_cfg);
__init[17][144].offset = (((516 as i32)) as u32);
__init[17][144].n_ofst = (0 as u32);
__init[17][144].n_start = (0 as i32);
__init[17][144].n_end = (0 as i32);
__init[17][144].en_print = ((0 as i32)) != 0;
__init[17][144].m_ofst = (0 as u32);
__init[17][145].construct = Some(ipareg_construct_nat_uc_shared_cfg);
__init[17][145].parse = Some(ipareg_parse_nat_uc_shared_cfg);
__init[17][145].offset = (((520 as i32)) as u32);
__init[17][145].n_ofst = (0 as u32);
__init[17][145].n_start = (0 as i32);
__init[17][145].n_end = (0 as i32);
__init[17][145].en_print = ((0 as i32)) != 0;
__init[17][145].m_ofst = (0 as u32);
__init[17][146].construct = Some(ipareg_construct_conn_track_uc_external_cfg);
__init[17][146].parse = Some(ipareg_parse_conn_track_uc_external_cfg);
__init[17][146].offset = (((560 as i32)) as u32);
__init[17][146].n_ofst = (0 as u32);
__init[17][146].n_start = (0 as i32);
__init[17][146].n_end = (0 as i32);
__init[17][146].en_print = ((0 as i32)) != 0;
__init[17][146].m_ofst = (0 as u32);
__init[17][147].construct = Some(ipareg_construct_conn_track_uc_local_cfg);
__init[17][147].parse = Some(ipareg_parse_conn_track_uc_local_cfg);
__init[17][147].offset = (((564 as i32)) as u32);
__init[17][147].n_ofst = (0 as u32);
__init[17][147].n_start = (0 as i32);
__init[17][147].n_end = (0 as i32);
__init[17][147].en_print = ((0 as i32)) != 0;
__init[17][147].m_ofst = (0 as u32);
__init[17][148].construct = Some(ipareg_construct_conn_track_uc_shared_cfg);
__init[17][148].parse = Some(ipareg_parse_conn_track_uc_shared_cfg);
__init[17][148].offset = (((568 as i32)) as u32);
__init[17][148].n_ofst = (0 as u32);
__init[17][148].n_start = (0 as i32);
__init[17][148].n_end = (0 as i32);
__init[17][148].en_print = ((0 as i32)) != 0;
__init[17][148].m_ofst = (0 as u32);
__init[18][17].construct = Some(ipareg_construct_dummy);
__init[18][17].parse = Some(ipareg_parse_state_tx_wrapper_v4_7);
__init[18][17].offset = (((144 as i32)) as u32);
__init[18][17].n_ofst = (0 as u32);
__init[18][17].n_start = (0 as i32);
__init[18][17].n_end = (0 as i32);
__init[18][17].en_print = ((1 as i32)) != 0;
__init[18][17].m_ofst = (0 as u32);
__init[19][125].construct = Some(ipareg_construct_dummy);
__init[19][125].parse = Some(ipareg_parse_dummy);
__init[19][125].offset = (((9920 as i32)) as u32);
__init[19][125].n_ofst = (((4 as i32)) as u32);
__init[19][125].n_start = (0 as i32);
__init[19][125].n_end = (30 as i32);
__init[19][125].en_print = ((0 as i32)) != 0;
__init[19][125].m_ofst = (0 as u32);
__init[19][127].construct = Some(ipareg_construct_dummy);
__init[19][127].parse = Some(ipareg_parse_dummy);
__init[19][127].offset = (((10072 as i32)) as u32);
__init[19][127].n_ofst = (((4 as i32)) as u32);
__init[19][127].n_start = (0 as i32);
__init[19][127].n_end = (30 as i32);
__init[19][127].en_print = ((0 as i32)) != 0;
__init[19][127].m_ofst = (0 as u32);
__init[19][126].construct = Some(ipareg_construct_dummy);
__init[19][126].parse = Some(ipareg_parse_dummy);
__init[19][126].offset = (((10196 as i32)) as u32);
__init[19][126].n_ofst = (((4 as i32)) as u32);
__init[19][126].n_start = (0 as i32);
__init[19][126].n_end = (30 as i32);
__init[19][126].en_print = ((0 as i32)) != 0;
__init[19][126].m_ofst = (0 as u32);
__init[19][16].construct = Some(ipareg_construct_comp_cfg_v4_9);
__init[19][16].parse = Some(ipareg_parse_comp_cfg_v4_9);
__init[19][16].offset = (((60 as i32)) as u32);
__init[19][16].n_ofst = (0 as u32);
__init[19][16].n_start = (0 as i32);
__init[19][16].n_end = (0 as i32);
__init[19][16].en_print = ((0 as i32)) != 0;
__init[19][16].m_ofst = (0 as u32);
__init[19][92].construct = Some(ipareg_construct_qsb_max_reads_v4_0);
__init[19][92].parse = Some(ipareg_parse_qsb_max_reads);
__init[19][92].offset = (((120 as i32)) as u32);
__init[19][92].n_ofst = (0 as u32);
__init[19][92].n_start = (0 as i32);
__init[19][92].n_end = (0 as i32);
__init[19][92].en_print = ((0 as i32)) != 0;
__init[19][92].m_ofst = (0 as u32);
__init[19][91].construct = Some(ipareg_construct_qsb_max_writes);
__init[19][91].parse = Some(ipareg_parse_qsb_max_writes);
__init[19][91].offset = (((116 as i32)) as u32);
__init[19][91].n_ofst = (0 as u32);
__init[19][91].n_start = (0 as i32);
__init[19][91].n_end = (0 as i32);
__init[19][91].en_print = ((0 as i32)) != 0;
__init[19][91].m_ofst = (0 as u32);
__init[19][93].construct = Some(ipareg_construct_tx_cfg_v4_9);
__init[19][93].parse = Some(ipareg_parse_tx_cfg_v4_9);
__init[19][93].offset = (((508 as i32)) as u32);
__init[19][93].n_ofst = (0 as u32);
__init[19][93].n_start = (0 as i32);
__init[19][93].n_end = (0 as i32);
__init[19][93].en_print = ((0 as i32)) != 0;
__init[19][93].m_ofst = (0 as u32);
__init[19][47].construct = Some(ipareg_construct_endp_init_nat_n);
__init[19][47].parse = Some(ipareg_parse_dummy);
__init[19][47].offset = (((2060 as i32)) as u32);
__init[19][47].n_ofst = (((112 as i32)) as u32);
__init[19][47].n_start = (0 as i32);
__init[19][47].n_end = (10 as i32);
__init[19][47].en_print = ((0 as i32)) != 0;
__init[19][47].m_ofst = (0 as u32);
__init[19][41].construct = Some(ipareg_construct_endp_init_hdr_n_v4_9);
__init[19][41].parse = Some(ipareg_parse_dummy);
__init[19][41].offset = (((2064 as i32)) as u32);
__init[19][41].n_ofst = (((112 as i32)) as u32);
__init[19][41].n_start = (0 as i32);
__init[19][41].n_end = (30 as i32);
__init[19][41].en_print = ((0 as i32)) != 0;
__init[19][41].m_ofst = (0 as u32);
__init[19][60].construct = Some(ipareg_construct_endp_init_hdr_metadata_n);
__init[19][60].parse = Some(ipareg_parse_dummy);
__init[19][60].offset = (((2076 as i32)) as u32);
__init[19][60].n_ofst = (((112 as i32)) as u32);
__init[19][60].n_start = (0 as i32);
__init[19][60].n_end = (10 as i32);
__init[19][60].en_print = ((0 as i32)) != 0;
__init[19][60].m_ofst = (0 as u32);
__init[19][46].construct = Some(ipareg_construct_endp_init_mode_n_v4_5);
__init[19][46].parse = Some(ipareg_parse_dummy);
__init[19][46].offset = (((2080 as i32)) as u32);
__init[19][46].n_ofst = (((112 as i32)) as u32);
__init[19][46].n_start = (0 as i32);
__init[19][46].n_end = (10 as i32);
__init[19][46].en_print = ((0 as i32)) != 0;
__init[19][46].m_ofst = (0 as u32);
__init[19][54].construct = Some(ipareg_construct_endp_init_deaggr_n_v4_5);
__init[19][54].parse = Some(ipareg_parse_dummy);
__init[19][54].offset = (((2100 as i32)) as u32);
__init[19][54].n_ofst = (((112 as i32)) as u32);
__init[19][54].n_start = (0 as i32);
__init[19][54].n_end = (10 as i32);
__init[19][54].en_print = ((0 as i32)) != 0;
__init[19][54].m_ofst = (0 as u32);
__init[19][62].construct = Some(ipareg_construct_endp_init_rsrc_grp_n_v4_9);
__init[19][62].parse = Some(ipareg_parse_dummy);
__init[19][62].offset = (((2104 as i32)) as u32);
__init[19][62].n_ofst = (((112 as i32)) as u32);
__init[19][62].n_start = (0 as i32);
__init[19][62].n_end = (30 as i32);
__init[19][62].en_print = ((0 as i32)) != 0;
__init[19][62].m_ofst = (0 as u32);
__init[19][55].construct = Some(ipareg_construct_dummy);
__init[19][55].parse = Some(ipareg_parse_dummy);
__init[19][55].offset = (((2108 as i32)) as u32);
__init[19][55].n_ofst = (((112 as i32)) as u32);
__init[19][55].n_start = (0 as i32);
__init[19][55].n_end = (10 as i32);
__init[19][55].en_print = ((0 as i32)) != 0;
__init[19][55].m_ofst = (0 as u32);
__init[19][48].construct = Some(ipareg_construct_endp_init_conn_track_n);
__init[19][48].parse = Some(ipareg_parse_dummy);
__init[19][48].offset = (((2128 as i32)) as u32);
__init[19][48].n_ofst = (((112 as i32)) as u32);
__init[19][48].n_start = (0 as i32);
__init[19][48].n_end = (10 as i32);
__init[19][48].en_print = ((0 as i32)) != 0;
__init[19][48].m_ofst = (0 as u32);
__init[19][38].construct = Some(ipareg_construct_dummy);
__init[19][38].parse = Some(ipareg_parse_dummy);
__init[19][38].offset = (((220 as i32)) as u32);
__init[19][38].n_ofst = (0 as u32);
__init[19][38].n_start = (0 as i32);
__init[19][38].n_end = (0 as i32);
__init[19][38].en_print = ((1 as i32)) != 0;
__init[19][38].m_ofst = (0 as u32);
__init[19][1].construct = Some(ipareg_construct_dummy);
__init[19][1].parse = Some(ipareg_parse_dummy);
__init[19][1].offset = (((16392 as i32)) as u32);
__init[19][1].n_ofst = (((4096 as i32)) as u32);
__init[19][1].n_start = (0 as i32);
__init[19][1].n_end = (0 as i32);
__init[19][1].en_print = ((0 as i32)) != 0;
__init[19][1].m_ofst = (0 as u32);
__init[19][2].construct = Some(ipareg_construct_dummy);
__init[19][2].parse = Some(ipareg_parse_dummy);
__init[19][2].offset = (((16396 as i32)) as u32);
__init[19][2].n_ofst = (((4096 as i32)) as u32);
__init[19][2].n_start = (0 as i32);
__init[19][2].n_end = (0 as i32);
__init[19][2].en_print = ((0 as i32)) != 0;
__init[19][2].m_ofst = (0 as u32);
__init[19][3].construct = Some(ipareg_construct_dummy);
__init[19][3].parse = Some(ipareg_parse_dummy);
__init[19][3].offset = (((16400 as i32)) as u32);
__init[19][3].n_ofst = (((4096 as i32)) as u32);
__init[19][3].n_start = (0 as i32);
__init[19][3].n_end = (0 as i32);
__init[19][3].en_print = ((0 as i32)) != 0;
__init[19][3].m_ofst = (0 as u32);
__init[19][121].construct = Some(ipareg_construct_dummy);
__init[19][121].parse = Some(ipareg_parse_dummy);
__init[19][121].offset = (((16408 as i32)) as u32);
__init[19][121].n_ofst = (((4096 as i32)) as u32);
__init[19][121].n_start = (0 as i32);
__init[19][121].n_end = (0 as i32);
__init[19][121].en_print = ((0 as i32)) != 0;
__init[19][121].m_ofst = (0 as u32);
__init[19][4].construct = Some(ipareg_construct_dummy);
__init[19][4].parse = Some(ipareg_parse_dummy);
__init[19][4].offset = (((16432 as i32)) as u32);
__init[19][4].n_ofst = (((4096 as i32)) as u32);
__init[19][4].n_start = (0 as i32);
__init[19][4].n_end = (0 as i32);
__init[19][4].en_print = ((0 as i32)) != 0;
__init[19][4].m_ofst = (0 as u32);
__init[19][5].construct = Some(ipareg_construct_dummy);
__init[19][5].parse = Some(ipareg_parse_dummy);
__init[19][5].offset = (((16436 as i32)) as u32);
__init[19][5].n_ofst = (((4096 as i32)) as u32);
__init[19][5].n_start = (0 as i32);
__init[19][5].n_end = (0 as i32);
__init[19][5].en_print = ((0 as i32)) != 0;
__init[19][5].m_ofst = (0 as u32);
__init[19][6].construct = Some(ipareg_construct_dummy);
__init[19][6].parse = Some(ipareg_parse_dummy);
__init[19][6].offset = (((16440 as i32)) as u32);
__init[19][6].n_ofst = (((4096 as i32)) as u32);
__init[19][6].n_start = (0 as i32);
__init[19][6].n_end = (0 as i32);
__init[19][6].en_print = ((0 as i32)) != 0;
__init[19][6].m_ofst = (0 as u32);
__init[19][7].construct = Some(ipareg_construct_dummy);
__init[19][7].parse = Some(ipareg_parse_dummy);
__init[19][7].offset = (((16444 as i32)) as u32);
__init[19][7].n_ofst = (((4096 as i32)) as u32);
__init[19][7].n_start = (0 as i32);
__init[19][7].n_end = (0 as i32);
__init[19][7].en_print = ((0 as i32)) != 0;
__init[19][7].m_ofst = (0 as u32);
__init[19][8].construct = Some(ipareg_construct_dummy);
__init[19][8].parse = Some(ipareg_parse_dummy);
__init[19][8].offset = (((16448 as i32)) as u32);
__init[19][8].n_ofst = (((4096 as i32)) as u32);
__init[19][8].n_start = (0 as i32);
__init[19][8].n_end = (0 as i32);
__init[19][8].en_print = ((0 as i32)) != 0;
__init[19][8].m_ofst = (0 as u32);
__init[19][9].construct = Some(ipareg_construct_dummy);
__init[19][9].parse = Some(ipareg_parse_dummy);
__init[19][9].offset = (((16452 as i32)) as u32);
__init[19][9].n_ofst = (((4096 as i32)) as u32);
__init[19][9].n_start = (0 as i32);
__init[19][9].n_end = (0 as i32);
__init[19][9].en_print = ((0 as i32)) != 0;
__init[19][9].m_ofst = (0 as u32);
__init[19][58].construct = Some(ipareg_construct_dummy);
__init[19][58].parse = Some(ipareg_parse_dummy);
__init[19][58].offset = (((16412 as i32)) as u32);
__init[19][58].n_ofst = (((4096 as i32)) as u32);
__init[19][58].n_start = (0 as i32);
__init[19][58].n_end = (0 as i32);
__init[19][58].en_print = ((1 as i32)) != 0;
__init[19][58].m_ofst = (0 as u32);
__init[19][122].construct = Some(ipareg_construct_dummy);
__init[19][122].parse = Some(ipareg_parse_dummy);
__init[19][122].offset = (((16416 as i32)) as u32);
__init[19][122].n_ofst = (((4096 as i32)) as u32);
__init[19][122].n_start = (0 as i32);
__init[19][122].n_end = (0 as i32);
__init[19][122].en_print = ((1 as i32)) != 0;
__init[19][122].m_ofst = (0 as u32);
__init[19][123].construct = Some(ipareg_construct_dummy);
__init[19][123].parse = Some(ipareg_parse_dummy);
__init[19][123].offset = (((16420 as i32)) as u32);
__init[19][123].n_ofst = (((4096 as i32)) as u32);
__init[19][123].n_start = (0 as i32);
__init[19][123].n_end = (0 as i32);
__init[19][123].en_print = ((1 as i32)) != 0;
__init[19][123].m_ofst = (0 as u32);
__init[19][124].construct = Some(ipareg_construct_dummy);
__init[19][124].parse = Some(ipareg_parse_dummy);
__init[19][124].offset = (((16424 as i32)) as u32);
__init[19][124].n_ofst = (((4096 as i32)) as u32);
__init[19][124].n_start = (0 as i32);
__init[19][124].n_end = (0 as i32);
__init[19][124].en_print = ((1 as i32)) != 0;
__init[19][124].m_ofst = (0 as u32);
__init[21][15].construct = Some(ipareg_construct_dummy);
__init[21][15].parse = Some(ipareg_parse_dummy);
__init[21][15].offset = (((36 as i32)) as u32);
__init[21][15].n_ofst = (0 as u32);
__init[21][15].n_start = (0 as i32);
__init[21][15].n_end = (0 as i32);
__init[21][15].en_print = ((0 as i32)) != 0;
__init[21][15].m_ofst = (0 as u32);
__init[21][12].construct = Some(ipareg_construct_dummy);
__init[21][12].parse = Some(ipareg_parse_dummy);
__init[21][12].offset = (((40 as i32)) as u32);
__init[21][12].n_ofst = (0 as u32);
__init[21][12].n_start = (0 as i32);
__init[21][12].n_end = (0 as i32);
__init[21][12].en_print = ((0 as i32)) != 0;
__init[21][12].m_ofst = (0 as u32);
__init[21][130].construct = Some(ipareg_construct_dummy);
__init[21][130].parse = Some(ipareg_parse_ipa_flavor_0);
__init[21][130].offset = (0 as u32);
__init[21][130].n_ofst = (0 as u32);
__init[21][130].n_start = (0 as i32);
__init[21][130].n_end = (0 as i32);
__init[21][130].en_print = ((0 as i32)) != 0;
__init[21][130].m_ofst = (0 as u32);
__init[21][11].construct = Some(ipareg_construct_dummy);
__init[21][11].parse = Some(ipareg_parse_dummy);
__init[21][11].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][11].n_ofst = (0 as u32);
__init[21][11].n_start = (0 as i32);
__init[21][11].n_end = (0 as i32);
__init[21][11].en_print = ((0 as i32)) != 0;
__init[21][11].m_ofst = (0 as u32);
__init[21][16].construct = Some(ipareg_construct_comp_cfg_v5_0);
__init[21][16].parse = Some(ipareg_parse_comp_cfg_v5_0);
__init[21][16].offset = (((44 as i32)) as u32);
__init[21][16].n_ofst = (0 as u32);
__init[21][16].n_start = (0 as i32);
__init[21][16].n_end = (0 as i32);
__init[21][16].en_print = ((0 as i32)) != 0;
__init[21][16].m_ofst = (0 as u32);
__init[21][99].construct = Some(ipareg_construct_clkon_cfg_v4_5);
__init[21][99].parse = Some(ipareg_parse_clkon_cfg_v4_5);
__init[21][99].offset = (((52 as i32)) as u32);
__init[21][99].n_ofst = (0 as u32);
__init[21][99].n_start = (0 as i32);
__init[21][99].n_end = (0 as i32);
__init[21][99].en_print = ((0 as i32)) != 0;
__init[21][99].m_ofst = (0 as u32);
__init[21][0].construct = Some(ipareg_construct_route_v5_0);
__init[21][0].parse = Some(ipareg_parse_dummy);
__init[21][0].offset = (((56 as i32)) as u32);
__init[21][0].n_ofst = (0 as u32);
__init[21][0].n_start = (0 as i32);
__init[21][0].n_end = (0 as i32);
__init[21][0].en_print = ((0 as i32)) != 0;
__init[21][0].m_ofst = (0 as u32);
__init[21][63].construct = Some(ipareg_construct_dummy);
__init[21][63].parse = Some(ipareg_parse_shared_mem_size);
__init[21][63].offset = (((64 as i32)) as u32);
__init[21][63].n_ofst = (0 as u32);
__init[21][63].n_start = (0 as i32);
__init[21][63].n_end = (0 as i32);
__init[21][63].en_print = ((0 as i32)) != 0;
__init[21][63].m_ofst = (0 as u32);
__init[21][14].construct = Some(ipareg_construct_dummy);
__init[21][14].parse = Some(ipareg_parse_dummy);
__init[21][14].offset = (((72 as i32)) as u32);
__init[21][14].n_ofst = (0 as u32);
__init[21][14].n_start = (0 as i32);
__init[21][14].n_end = (0 as i32);
__init[21][14].en_print = ((1 as i32)) != 0;
__init[21][14].m_ofst = (0 as u32);
__init[21][13].construct = Some(ipareg_construct_dummy);
__init[21][13].parse = Some(ipareg_parse_dummy);
__init[21][13].offset = (((68 as i32)) as u32);
__init[21][13].n_ofst = (0 as u32);
__init[21][13].n_start = (0 as i32);
__init[21][13].n_end = (0 as i32);
__init[21][13].en_print = ((1 as i32)) != 0;
__init[21][13].m_ofst = (0 as u32);
__init[21][91].construct = Some(ipareg_construct_qsb_max_writes);
__init[21][91].parse = Some(ipareg_parse_qsb_max_writes);
__init[21][91].offset = (((84 as i32)) as u32);
__init[21][91].n_ofst = (0 as u32);
__init[21][91].n_start = (0 as i32);
__init[21][91].n_end = (0 as i32);
__init[21][91].en_print = ((0 as i32)) != 0;
__init[21][91].m_ofst = (0 as u32);
__init[21][92].construct = Some(ipareg_construct_qsb_max_reads_v4_0);
__init[21][92].parse = Some(ipareg_parse_qsb_max_reads);
__init[21][92].offset = (((88 as i32)) as u32);
__init[21][92].n_ofst = (0 as u32);
__init[21][92].n_start = (0 as i32);
__init[21][92].n_end = (0 as i32);
__init[21][92].en_print = ((0 as i32)) != 0;
__init[21][92].m_ofst = (0 as u32);
__init[21][18].construct = Some(ipareg_construct_dummy);
__init[21][18].parse = Some(ipareg_parse_dummy);
__init[21][18].offset = (((152 as i32)) as u32);
__init[21][18].n_ofst = (0 as u32);
__init[21][18].n_start = (0 as i32);
__init[21][18].n_end = (0 as i32);
__init[21][18].en_print = ((1 as i32)) != 0;
__init[21][18].m_ofst = (0 as u32);
__init[21][19].construct = Some(ipareg_construct_dummy);
__init[21][19].parse = Some(ipareg_parse_dummy);
__init[21][19].offset = (((164 as i32)) as u32);
__init[21][19].n_ofst = (0 as u32);
__init[21][19].n_start = (0 as i32);
__init[21][19].n_end = (0 as i32);
__init[21][19].en_print = ((1 as i32)) != 0;
__init[21][19].m_ofst = (0 as u32);
__init[21][21].construct = Some(ipareg_construct_dummy);
__init[21][21].parse = Some(ipareg_parse_dummy);
__init[21][21].offset = (((168 as i32)) as u32);
__init[21][21].n_ofst = (0 as u32);
__init[21][21].n_start = (0 as i32);
__init[21][21].n_end = (0 as i32);
__init[21][21].en_print = ((1 as i32)) != 0;
__init[21][21].m_ofst = (0 as u32);
__init[21][23].construct = Some(ipareg_construct_dummy);
__init[21][23].parse = Some(ipareg_parse_dummy);
__init[21][23].offset = (((172 as i32)) as u32);
__init[21][23].n_ofst = (0 as u32);
__init[21][23].n_start = (0 as i32);
__init[21][23].n_end = (0 as i32);
__init[21][23].en_print = ((1 as i32)) != 0;
__init[21][23].m_ofst = (0 as u32);
__init[21][24].construct = Some(ipareg_construct_dummy);
__init[21][24].parse = Some(ipareg_parse_dummy);
__init[21][24].offset = (((176 as i32)) as u32);
__init[21][24].n_ofst = (0 as u32);
__init[21][24].n_start = (0 as i32);
__init[21][24].n_end = (0 as i32);
__init[21][24].en_print = ((1 as i32)) != 0;
__init[21][24].m_ofst = (0 as u32);
__init[21][25].construct = Some(ipareg_construct_dummy);
__init[21][25].parse = Some(ipareg_parse_dummy);
__init[21][25].offset = (((180 as i32)) as u32);
__init[21][25].n_ofst = (0 as u32);
__init[21][25].n_start = (0 as i32);
__init[21][25].n_end = (0 as i32);
__init[21][25].en_print = ((1 as i32)) != 0;
__init[21][25].m_ofst = (0 as u32);
__init[21][26].construct = Some(ipareg_construct_dummy);
__init[21][26].parse = Some(ipareg_parse_dummy);
__init[21][26].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][26].n_ofst = (0 as u32);
__init[21][26].n_start = (0 as i32);
__init[21][26].n_end = (0 as i32);
__init[21][26].en_print = ((1 as i32)) != 0;
__init[21][26].m_ofst = (0 as u32);
__init[21][27].construct = Some(ipareg_construct_dummy);
__init[21][27].parse = Some(ipareg_parse_dummy);
__init[21][27].offset = (((148 as i32)) as u32);
__init[21][27].n_ofst = (0 as u32);
__init[21][27].n_start = (0 as i32);
__init[21][27].n_end = (0 as i32);
__init[21][27].en_print = ((1 as i32)) != 0;
__init[21][27].m_ofst = (0 as u32);
__init[21][29].construct = Some(ipareg_construct_dummy);
__init[21][29].parse = Some(ipareg_parse_dummy);
__init[21][29].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][29].n_ofst = (0 as u32);
__init[21][29].n_start = (0 as i32);
__init[21][29].n_end = (0 as i32);
__init[21][29].en_print = ((1 as i32)) != 0;
__init[21][29].m_ofst = (0 as u32);
__init[21][132].construct = Some(ipareg_construct_dummy);
__init[21][132].parse = Some(ipareg_parse_dummy);
__init[21][132].offset = (((256 as i32)) as u32);
__init[21][132].n_ofst = (((4 as i32)) as u32);
__init[21][132].n_start = (0 as i32);
__init[21][132].n_end = (0 as i32);
__init[21][132].en_print = ((1 as i32)) != 0;
__init[21][132].m_ofst = (0 as u32);
__init[21][31].construct = Some(ipareg_construct_dummy);
__init[21][31].parse = Some(ipareg_parse_dummy);
__init[21][31].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][31].n_ofst = (0 as u32);
__init[21][31].n_start = (0 as i32);
__init[21][31].n_end = (0 as i32);
__init[21][31].en_print = ((1 as i32)) != 0;
__init[21][31].m_ofst = (0 as u32);
__init[21][32].construct = Some(ipareg_construct_dummy);
__init[21][32].parse = Some(ipareg_parse_dummy);
__init[21][32].offset = (((184 as i32)) as u32);
__init[21][32].n_ofst = (0 as u32);
__init[21][32].n_start = (0 as i32);
__init[21][32].n_end = (0 as i32);
__init[21][32].en_print = ((1 as i32)) != 0;
__init[21][32].m_ofst = (0 as u32);
__init[21][38].construct = Some(ipareg_construct_dummy);
__init[21][38].parse = Some(ipareg_parse_dummy);
__init[21][38].offset = (((1244 as i32)) as u32);
__init[21][38].n_ofst = (0 as u32);
__init[21][38].n_start = (0 as i32);
__init[21][38].n_end = (0 as i32);
__init[21][38].en_print = ((1 as i32)) != 0;
__init[21][38].m_ofst = (0 as u32);
__init[21][40].construct = Some(ipareg_construct_dummy);
__init[21][40].parse = Some(ipareg_parse_dummy);
__init[21][40].offset = (((220 as i32)) as u32);
__init[21][40].n_ofst = (0 as u32);
__init[21][40].n_start = (0 as i32);
__init[21][40].n_end = (0 as i32);
__init[21][40].en_print = ((1 as i32)) != 0;
__init[21][40].m_ofst = (0 as u32);
__init[21][68].construct = Some(ipareg_construct_dummy);
__init[21][68].parse = Some(ipareg_parse_dummy);
__init[21][68].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][68].n_ofst = (0 as u32);
__init[21][68].n_start = (0 as i32);
__init[21][68].n_end = (0 as i32);
__init[21][68].en_print = ((0 as i32)) != 0;
__init[21][68].m_ofst = (0 as u32);
__init[21][67].construct = Some(ipareg_construct_dummy);
__init[21][67].parse = Some(ipareg_parse_dummy);
__init[21][67].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][67].n_ofst = (0 as u32);
__init[21][67].n_start = (0 as i32);
__init[21][67].n_end = (0 as i32);
__init[21][67].en_print = ((0 as i32)) != 0;
__init[21][67].m_ofst = (0 as u32);
__init[21][140].construct = Some(ipareg_construct_dummy);
__init[21][140].parse = Some(ipareg_parse_dummy);
__init[21][140].offset = (((1028 as i32)) as u32);
__init[21][140].n_ofst = (0 as u32);
__init[21][140].n_start = (0 as i32);
__init[21][140].n_end = (0 as i32);
__init[21][140].en_print = ((0 as i32)) != 0;
__init[21][140].m_ofst = (0 as u32);
__init[21][71].construct = Some(ipareg_construct_dummy);
__init[21][71].parse = Some(ipareg_parse_dummy);
__init[21][71].offset = (((1136 as i32)) as u32);
__init[21][71].n_ofst = (0 as u32);
__init[21][71].n_start = (0 as i32);
__init[21][71].n_end = (0 as i32);
__init[21][71].en_print = ((0 as i32)) != 0;
__init[21][71].m_ofst = (0 as u32);
__init[21][72].construct = Some(ipareg_construct_dummy);
__init[21][72].parse = Some(ipareg_parse_dummy);
__init[21][72].offset = (((1144 as i32)) as u32);
__init[21][72].n_ofst = (0 as u32);
__init[21][72].n_start = (0 as i32);
__init[21][72].n_end = (0 as i32);
__init[21][72].en_print = ((0 as i32)) != 0;
__init[21][72].m_ofst = (0 as u32);
__init[21][44].construct = Some(ipareg_construct_dummy);
__init[21][44].parse = Some(ipareg_parse_dummy);
__init[21][44].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][44].n_ofst = (0 as u32);
__init[21][44].n_start = (0 as i32);
__init[21][44].n_end = (0 as i32);
__init[21][44].en_print = ((0 as i32)) != 0;
__init[21][44].m_ofst = (0 as u32);
__init[21][133].construct = Some(ipareg_construct_dummy);
__init[21][133].parse = Some(ipareg_parse_dummy);
__init[21][133].offset = (((1712 as i32)) as u32);
__init[21][133].n_ofst = (((4 as i32)) as u32);
__init[21][133].n_start = (0 as i32);
__init[21][133].n_end = (0 as i32);
__init[21][133].en_print = ((0 as i32)) != 0;
__init[21][133].m_ofst = (0 as u32);
__init[21][93].construct = Some(ipareg_construct_tx_cfg_v5_0);
__init[21][93].parse = Some(ipareg_parse_tx_cfg_v5_0);
__init[21][93].offset = (((1160 as i32)) as u32);
__init[21][93].n_ofst = (0 as u32);
__init[21][93].n_start = (0 as i32);
__init[21][93].n_end = (0 as i32);
__init[21][93].en_print = ((0 as i32)) != 0;
__init[21][93].m_ofst = (0 as u32);
__init[21][94].construct = Some(ipareg_construct_idle_indication_cfg);
__init[21][94].parse = Some(ipareg_parse_dummy);
__init[21][94].offset = (((1192 as i32)) as u32);
__init[21][94].n_ofst = (0 as u32);
__init[21][94].n_start = (0 as i32);
__init[21][94].n_end = (0 as i32);
__init[21][94].en_print = ((0 as i32)) != 0;
__init[21][94].m_ofst = (0 as u32);
__init[21][100].construct = Some(ipareg_construct_qtime_timestamp_cfg);
__init[21][100].parse = Some(ipareg_parse_dummy);
__init[21][100].offset = (((1196 as i32)) as u32);
__init[21][100].n_ofst = (0 as u32);
__init[21][100].n_start = (0 as i32);
__init[21][100].n_end = (0 as i32);
__init[21][100].en_print = ((1 as i32)) != 0;
__init[21][100].m_ofst = (0 as u32);
__init[21][102].construct = Some(ipareg_construct_timers_xo_clk_div_cfg);
__init[21][102].parse = Some(ipareg_parse_timers_xo_clk_div_cfg);
__init[21][102].offset = (((1200 as i32)) as u32);
__init[21][102].n_ofst = (0 as u32);
__init[21][102].n_start = (0 as i32);
__init[21][102].n_end = (0 as i32);
__init[21][102].en_print = ((1 as i32)) != 0;
__init[21][102].m_ofst = (0 as u32);
__init[21][101].construct = Some(ipareg_construct_timers_pulse_gran_cfg_v5_0);
__init[21][101].parse = Some(ipareg_parse_timers_pulse_gran_cfg_v5_0);
__init[21][101].offset = (((1204 as i32)) as u32);
__init[21][101].n_ofst = (0 as u32);
__init[21][101].n_start = (0 as i32);
__init[21][101].n_end = (0 as i32);
__init[21][101].en_print = ((1 as i32)) != 0;
__init[21][101].m_ofst = (0 as u32);
__init[21][76].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[21][76].parse = Some(ipareg_parse_dummy);
__init[21][76].offset = (((1280 as i32)) as u32);
__init[21][76].n_ofst = (((32 as i32)) as u32);
__init[21][76].n_start = (0 as i32);
__init[21][76].n_end = (0 as i32);
__init[21][76].en_print = ((0 as i32)) != 0;
__init[21][76].m_ofst = (0 as u32);
__init[21][77].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[21][77].parse = Some(ipareg_parse_dummy);
__init[21][77].offset = (((1284 as i32)) as u32);
__init[21][77].n_ofst = (((32 as i32)) as u32);
__init[21][77].n_start = (0 as i32);
__init[21][77].n_end = (0 as i32);
__init[21][77].en_print = ((0 as i32)) != 0;
__init[21][77].m_ofst = (0 as u32);
__init[21][80].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[21][80].parse = Some(ipareg_parse_dummy);
__init[21][80].offset = (((1536 as i32)) as u32);
__init[21][80].n_ofst = (((32 as i32)) as u32);
__init[21][80].n_start = (0 as i32);
__init[21][80].n_end = (0 as i32);
__init[21][80].en_print = ((0 as i32)) != 0;
__init[21][80].m_ofst = (0 as u32);
__init[21][81].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[21][81].parse = Some(ipareg_parse_dummy);
__init[21][81].offset = (((1540 as i32)) as u32);
__init[21][81].n_ofst = (((32 as i32)) as u32);
__init[21][81].n_start = (0 as i32);
__init[21][81].n_end = (0 as i32);
__init[21][81].en_print = ((0 as i32)) != 0;
__init[21][81].m_ofst = (0 as u32);
__init[21][78].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[21][78].parse = Some(ipareg_parse_dummy);
__init[21][78].offset = (((1288 as i32)) as u32);
__init[21][78].n_ofst = (((32 as i32)) as u32);
__init[21][78].n_start = (0 as i32);
__init[21][78].n_end = (0 as i32);
__init[21][78].en_print = ((0 as i32)) != 0;
__init[21][78].m_ofst = (0 as u32);
__init[21][79].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[21][79].parse = Some(ipareg_parse_dummy);
__init[21][79].offset = (((1292 as i32)) as u32);
__init[21][79].n_ofst = (((32 as i32)) as u32);
__init[21][79].n_start = (0 as i32);
__init[21][79].n_end = (0 as i32);
__init[21][79].en_print = ((0 as i32)) != 0;
__init[21][79].m_ofst = (0 as u32);
__init[21][82].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[21][82].parse = Some(ipareg_parse_dummy);
__init[21][82].offset = (((1544 as i32)) as u32);
__init[21][82].n_ofst = (((32 as i32)) as u32);
__init[21][82].n_start = (0 as i32);
__init[21][82].n_end = (0 as i32);
__init[21][82].en_print = ((0 as i32)) != 0;
__init[21][82].m_ofst = (0 as u32);
__init[21][83].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[21][83].parse = Some(ipareg_parse_dummy);
__init[21][83].offset = (((1548 as i32)) as u32);
__init[21][83].n_ofst = (((32 as i32)) as u32);
__init[21][83].n_start = (0 as i32);
__init[21][83].n_end = (0 as i32);
__init[21][83].en_print = ((0 as i32)) != 0;
__init[21][83].m_ofst = (0 as u32);
__init[21][84].construct = Some(ipareg_construct_rsrg_grp_cfg);
__init[21][84].parse = Some(ipareg_parse_dummy);
__init[21][84].offset = (((1696 as i32)) as u32);
__init[21][84].n_ofst = (0 as u32);
__init[21][84].n_start = (0 as i32);
__init[21][84].n_end = (0 as i32);
__init[21][84].en_print = ((0 as i32)) != 0;
__init[21][84].m_ofst = (0 as u32);
__init[21][85].construct = Some(ipareg_construct_rsrg_grp_cfg_ext);
__init[21][85].parse = Some(ipareg_parse_dummy);
__init[21][85].offset = (((1700 as i32)) as u32);
__init[21][85].n_ofst = (0 as u32);
__init[21][85].n_start = (0 as i32);
__init[21][85].n_end = (0 as i32);
__init[21][85].en_print = ((0 as i32)) != 0;
__init[21][85].m_ofst = (0 as u32);
__init[21][103].construct = Some(ipareg_construct_dummy);
__init[21][103].parse = Some(ipareg_parse_dummy);
__init[21][103].offset = (((1744 as i32)) as u32);
__init[21][103].n_ofst = (((4 as i32)) as u32);
__init[21][103].n_start = (0 as i32);
__init[21][103].n_end = (0 as i32);
__init[21][103].en_print = ((0 as i32)) != 0;
__init[21][103].m_ofst = (0 as u32);
__init[21][104].construct = Some(ipareg_construct_dummy);
__init[21][104].parse = Some(ipareg_parse_dummy);
__init[21][104].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][104].n_ofst = (((4 as i32)) as u32);
__init[21][104].n_start = (0 as i32);
__init[21][104].n_end = (0 as i32);
__init[21][104].en_print = ((0 as i32)) != 0;
__init[21][104].m_ofst = (0 as u32);
__init[21][134].construct = Some(ipareg_construct_dummy);
__init[21][134].parse = Some(ipareg_parse_dummy);
__init[21][134].offset = (((1808 as i32)) as u32);
__init[21][134].n_ofst = (((4 as i32)) as u32);
__init[21][134].n_start = (0 as i32);
__init[21][134].n_end = (0 as i32);
__init[21][134].en_print = ((0 as i32)) != 0;
__init[21][134].m_ofst = (((8 as i32)) as u32);
__init[21][105].construct = Some(ipareg_construct_dummy);
__init[21][105].parse = Some(ipareg_parse_dummy);
__init[21][105].offset = (((1760 as i32)) as u32);
__init[21][105].n_ofst = (((4 as i32)) as u32);
__init[21][105].n_start = (0 as i32);
__init[21][105].n_end = (0 as i32);
__init[21][105].en_print = ((0 as i32)) != 0;
__init[21][105].m_ofst = (0 as u32);
__init[21][106].construct = Some(ipareg_construct_dummy);
__init[21][106].parse = Some(ipareg_parse_dummy);
__init[21][106].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][106].n_ofst = (((4 as i32)) as u32);
__init[21][106].n_start = (0 as i32);
__init[21][106].n_end = (0 as i32);
__init[21][106].en_print = ((0 as i32)) != 0;
__init[21][106].m_ofst = (0 as u32);
__init[21][138].construct = Some(ipareg_construct_dummy);
__init[21][138].parse = Some(ipareg_parse_dummy);
__init[21][138].offset = (((1872 as i32)) as u32);
__init[21][138].n_ofst = (((4 as i32)) as u32);
__init[21][138].n_start = (0 as i32);
__init[21][138].n_end = (0 as i32);
__init[21][138].en_print = ((0 as i32)) != 0;
__init[21][138].m_ofst = (((8 as i32)) as u32);
__init[21][107].construct = Some(ipareg_construct_dummy);
__init[21][107].parse = Some(ipareg_parse_dummy);
__init[21][107].offset = (((1792 as i32)) as u32);
__init[21][107].n_ofst = (0 as u32);
__init[21][107].n_start = (0 as i32);
__init[21][107].n_end = (0 as i32);
__init[21][107].en_print = ((0 as i32)) != 0;
__init[21][107].m_ofst = (0 as u32);
__init[21][108].construct = Some(ipareg_construct_dummy);
__init[21][108].parse = Some(ipareg_parse_dummy);
__init[21][108].offset = (((1796 as i32)) as u32);
__init[21][108].n_ofst = (0 as u32);
__init[21][108].n_start = (0 as i32);
__init[21][108].n_end = (0 as i32);
__init[21][108].en_print = ((0 as i32)) != 0;
__init[21][108].m_ofst = (0 as u32);
__init[21][109].construct = Some(ipareg_construct_dummy);
__init[21][109].parse = Some(ipareg_parse_dummy);
__init[21][109].offset = (((1800 as i32)) as u32);
__init[21][109].n_ofst = (0 as u32);
__init[21][109].n_start = (0 as i32);
__init[21][109].n_end = (0 as i32);
__init[21][109].en_print = ((0 as i32)) != 0;
__init[21][109].m_ofst = (0 as u32);
__init[21][110].construct = Some(ipareg_construct_dummy);
__init[21][110].parse = Some(ipareg_parse_dummy);
__init[21][110].offset = (((1804 as i32)) as u32);
__init[21][110].n_ofst = (0 as u32);
__init[21][110].n_start = (0 as i32);
__init[21][110].n_end = (0 as i32);
__init[21][110].en_print = ((0 as i32)) != 0;
__init[21][110].m_ofst = (0 as u32);
__init[21][119].construct = Some(ipareg_construct_dummy);
__init[21][119].parse = Some(ipareg_parse_dummy);
__init[21][119].offset = (((1776 as i32)) as u32);
__init[21][119].n_ofst = (((4 as i32)) as u32);
__init[21][119].n_start = (0 as i32);
__init[21][119].n_end = (0 as i32);
__init[21][119].en_print = ((1 as i32)) != 0;
__init[21][119].m_ofst = (0 as u32);
__init[21][120].construct = Some(ipareg_construct_dummy);
__init[21][120].parse = Some(ipareg_parse_dummy);
__init[21][120].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][120].n_ofst = (((4 as i32)) as u32);
__init[21][120].n_start = (0 as i32);
__init[21][120].n_end = (0 as i32);
__init[21][120].en_print = ((1 as i32)) != 0;
__init[21][120].m_ofst = (0 as u32);
__init[21][139].construct = Some(ipareg_construct_dummy);
__init[21][139].parse = Some(ipareg_parse_dummy);
__init[21][139].offset = (((1936 as i32)) as u32);
__init[21][139].n_ofst = (((4 as i32)) as u32);
__init[21][139].n_start = (0 as i32);
__init[21][139].n_end = (0 as i32);
__init[21][139].en_print = ((1 as i32)) != 0;
__init[21][139].m_ofst = (((8 as i32)) as u32);
__init[21][49].construct = Some(ipareg_construct_endp_init_ctrl_n_v4_0);
__init[21][49].parse = Some(ipareg_parse_dummy);
__init[21][49].offset = (((4096 as i32)) as u32);
__init[21][49].n_ofst = (((128 as i32)) as u32);
__init[21][49].n_start = (0 as i32);
__init[21][49].n_end = (30 as i32);
__init[21][49].en_print = ((1 as i32)) != 0;
__init[21][49].m_ofst = (0 as u32);
__init[21][50].construct = Some(ipareg_construct_endp_init_ctrl_scnd_n);
__init[21][50].parse = Some(ipareg_parse_dummy);
__init[21][50].offset = (((4100 as i32)) as u32);
__init[21][50].n_ofst = (((128 as i32)) as u32);
__init[21][50].n_start = (0 as i32);
__init[21][50].n_end = (30 as i32);
__init[21][50].en_print = ((1 as i32)) != 0;
__init[21][50].m_ofst = (0 as u32);
__init[21][57].construct = Some(ipareg_construct_endp_init_cfg_n);
__init[21][57].parse = Some(ipareg_parse_dummy);
__init[21][57].offset = (((4104 as i32)) as u32);
__init[21][57].n_ofst = (((128 as i32)) as u32);
__init[21][57].n_start = (0 as i32);
__init[21][57].n_end = (30 as i32);
__init[21][57].en_print = ((1 as i32)) != 0;
__init[21][57].m_ofst = (0 as u32);
__init[21][47].construct = Some(ipareg_construct_endp_init_nat_n);
__init[21][47].parse = Some(ipareg_parse_dummy);
__init[21][47].offset = (((4108 as i32)) as u32);
__init[21][47].n_ofst = (((128 as i32)) as u32);
__init[21][47].n_start = (0 as i32);
__init[21][47].n_end = (10 as i32);
__init[21][47].en_print = ((0 as i32)) != 0;
__init[21][47].m_ofst = (0 as u32);
__init[21][41].construct = Some(ipareg_construct_endp_init_hdr_n_v4_9);
__init[21][41].parse = Some(ipareg_parse_dummy);
__init[21][41].offset = (((4112 as i32)) as u32);
__init[21][41].n_ofst = (((128 as i32)) as u32);
__init[21][41].n_start = (0 as i32);
__init[21][41].n_end = (30 as i32);
__init[21][41].en_print = ((0 as i32)) != 0;
__init[21][41].m_ofst = (0 as u32);
__init[21][42].construct = Some(ipareg_construct_endp_init_hdr_ext_n_v5_0);
__init[21][42].parse = Some(ipareg_parse_dummy);
__init[21][42].offset = (((4116 as i32)) as u32);
__init[21][42].n_ofst = (((128 as i32)) as u32);
__init[21][42].n_start = (0 as i32);
__init[21][42].n_end = (30 as i32);
__init[21][42].en_print = ((1 as i32)) != 0;
__init[21][42].m_ofst = (0 as u32);
__init[21][60].construct = Some(ipareg_construct_endp_init_hdr_metadata_n);
__init[21][60].parse = Some(ipareg_parse_dummy);
__init[21][60].offset = (((4124 as i32)) as u32);
__init[21][60].n_ofst = (((128 as i32)) as u32);
__init[21][60].n_start = (0 as i32);
__init[21][60].n_end = (10 as i32);
__init[21][60].en_print = ((0 as i32)) != 0;
__init[21][60].m_ofst = (0 as u32);
__init[21][46].construct = Some(ipareg_construct_endp_init_mode_n_v5_0);
__init[21][46].parse = Some(ipareg_parse_dummy);
__init[21][46].offset = (((4128 as i32)) as u32);
__init[21][46].n_ofst = (((128 as i32)) as u32);
__init[21][46].n_start = (0 as i32);
__init[21][46].n_end = (10 as i32);
__init[21][46].en_print = ((0 as i32)) != 0;
__init[21][46].m_ofst = (0 as u32);
__init[21][43].construct = Some(ipareg_construct_endp_init_aggr_n_v4_5);
__init[21][43].parse = Some(ipareg_parse_endp_init_aggr_n_v4_5);
__init[21][43].offset = (((4132 as i32)) as u32);
__init[21][43].n_ofst = (((128 as i32)) as u32);
__init[21][43].n_start = (0 as i32);
__init[21][43].n_end = (30 as i32);
__init[21][43].en_print = ((1 as i32)) != 0;
__init[21][43].m_ofst = (0 as u32);
__init[21][54].construct = Some(ipareg_construct_endp_init_deaggr_n_v4_5);
__init[21][54].parse = Some(ipareg_parse_dummy);
__init[21][54].offset = (((4148 as i32)) as u32);
__init[21][54].n_ofst = (((128 as i32)) as u32);
__init[21][54].n_start = (0 as i32);
__init[21][54].n_end = (10 as i32);
__init[21][54].en_print = ((0 as i32)) != 0;
__init[21][54].m_ofst = (0 as u32);
__init[21][62].construct = Some(ipareg_construct_endp_init_rsrc_grp_n_v5_0);
__init[21][62].parse = Some(ipareg_parse_dummy);
__init[21][62].offset = (((4152 as i32)) as u32);
__init[21][62].n_ofst = (((128 as i32)) as u32);
__init[21][62].n_start = (0 as i32);
__init[21][62].n_end = (30 as i32);
__init[21][62].en_print = ((0 as i32)) != 0;
__init[21][62].m_ofst = (0 as u32);
__init[21][55].construct = Some(ipareg_construct_dummy);
__init[21][55].parse = Some(ipareg_parse_dummy);
__init[21][55].offset = (((4156 as i32)) as u32);
__init[21][55].n_ofst = (((128 as i32)) as u32);
__init[21][55].n_start = (0 as i32);
__init[21][55].n_end = (10 as i32);
__init[21][55].en_print = ((0 as i32)) != 0;
__init[21][55].m_ofst = (0 as u32);
__init[21][73].construct = Some(ipareg_construct_endp_status_n_v5_0);
__init[21][73].parse = Some(ipareg_parse_dummy);
__init[21][73].offset = (((4160 as i32)) as u32);
__init[21][73].n_ofst = (((128 as i32)) as u32);
__init[21][73].n_start = (0 as i32);
__init[21][73].n_end = (30 as i32);
__init[21][73].en_print = ((1 as i32)) != 0;
__init[21][73].m_ofst = (0 as u32);
__init[21][48].construct = Some(ipareg_construct_endp_init_conn_track_n);
__init[21][48].parse = Some(ipareg_parse_dummy);
__init[21][48].offset = (((4176 as i32)) as u32);
__init[21][48].n_ofst = (((128 as i32)) as u32);
__init[21][48].n_start = (0 as i32);
__init[21][48].n_end = (10 as i32);
__init[21][48].en_print = ((0 as i32)) != 0;
__init[21][48].m_ofst = (0 as u32);
__init[21][75].construct = Some(ipareg_construct_dummy);
__init[21][75].parse = Some(ipareg_parse_dummy);
__init[21][75].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][75].n_ofst = (((112 as i32)) as u32);
__init[21][75].n_start = (0 as i32);
__init[21][75].n_end = (31 as i32);
__init[21][75].en_print = ((1 as i32)) != 0;
__init[21][75].m_ofst = (0 as u32);
__init[21][141].construct = Some(ipareg_construct_cache_cfg_n);
__init[21][141].parse = Some(ipareg_parse_cache_cfg_n);
__init[21][141].offset = (((4188 as i32)) as u32);
__init[21][141].n_ofst = (((128 as i32)) as u32);
__init[21][141].n_start = (0 as i32);
__init[21][141].n_end = (31 as i32);
__init[21][141].en_print = ((1 as i32)) != 0;
__init[21][141].m_ofst = (0 as u32);
__init[21][142].construct = Some(ipareg_construct_cache_cfg_n);
__init[21][142].parse = Some(ipareg_parse_cache_cfg_n);
__init[21][142].offset = (((4208 as i32)) as u32);
__init[21][142].n_ofst = (((128 as i32)) as u32);
__init[21][142].n_start = (0 as i32);
__init[21][142].n_end = (31 as i32);
__init[21][142].en_print = ((1 as i32)) != 0;
__init[21][142].m_ofst = (0 as u32);
__init[21][51].construct = Some(ipareg_construct_dummy);
__init[21][51].parse = Some(ipareg_parse_dummy);
__init[21][51].offset = (((4196 as i32)) as u32);
__init[21][51].n_ofst = (((128 as i32)) as u32);
__init[21][51].n_start = (0 as i32);
__init[21][51].n_end = (30 as i32);
__init[21][51].en_print = ((1 as i32)) != 0;
__init[21][51].m_ofst = (0 as u32);
__init[21][59].construct = Some(ipareg_construct_endp_init_hdr_metadata_mask_n);
__init[21][59].parse = Some(ipareg_parse_dummy);
__init[21][59].offset = (((4120 as i32)) as u32);
__init[21][59].n_ofst = (((128 as i32)) as u32);
__init[21][59].n_start = (13 as i32);
__init[21][59].n_end = (30 as i32);
__init[21][59].en_print = ((1 as i32)) != 0;
__init[21][59].m_ofst = (0 as u32);
__init[21][52].construct = Some(ipareg_construct_endp_init_hol_block_en_n);
__init[21][52].parse = Some(ipareg_parse_dummy);
__init[21][52].offset = (((4140 as i32)) as u32);
__init[21][52].n_ofst = (((128 as i32)) as u32);
__init[21][52].n_start = (13 as i32);
__init[21][52].n_end = (30 as i32);
__init[21][52].en_print = ((1 as i32)) != 0;
__init[21][52].m_ofst = (0 as u32);
__init[21][53].construct = Some(ipareg_construct_endp_init_hol_block_timer_n_v5_0);
__init[21][53].parse = Some(ipareg_parse_dummy);
__init[21][53].offset = (((4144 as i32)) as u32);
__init[21][53].n_ofst = (((128 as i32)) as u32);
__init[21][53].n_start = (13 as i32);
__init[21][53].n_end = (30 as i32);
__init[21][53].en_print = ((1 as i32)) != 0;
__init[21][53].m_ofst = (0 as u32);
__init[21][61].construct = Some(ipareg_construct_dummy);
__init[21][61].parse = Some(ipareg_parse_dummy);
__init[21][61].offset = (((4200 as i32)) as u32);
__init[21][61].n_ofst = (((128 as i32)) as u32);
__init[21][61].n_start = (13 as i32);
__init[21][61].n_end = (30 as i32);
__init[21][61].en_print = ((1 as i32)) != 0;
__init[21][61].m_ofst = (0 as u32);
__init[21][128].construct = Some(ipareg_construct_coal_evict_lru);
__init[21][128].parse = Some(ipareg_parse_coal_evict_lru);
__init[21][128].offset = (((2328 as i32)) as u32);
__init[21][128].n_ofst = (0 as u32);
__init[21][128].n_start = (0 as i32);
__init[21][128].n_end = (0 as i32);
__init[21][128].en_print = ((0 as i32)) != 0;
__init[21][128].m_ofst = (0 as u32);
__init[21][129].construct = Some(ipareg_construct_coal_qmap_cfg);
__init[21][129].parse = Some(ipareg_parse_coal_qmap_cfg);
__init[21][129].offset = (((2332 as i32)) as u32);
__init[21][129].n_ofst = (0 as u32);
__init[21][129].n_start = (0 as i32);
__init[21][129].n_end = (0 as i32);
__init[21][129].en_print = ((0 as i32)) != 0;
__init[21][129].m_ofst = (0 as u32);
__init[21][149].construct = Some(ipareg_construct_dummy);
__init[21][149].parse = Some(ipareg_parse_dummy);
__init[21][149].offset = (((2356 as i32)) as u32);
__init[21][149].n_ofst = (((4 as i32)) as u32);
__init[21][149].n_start = (0 as i32);
__init[21][149].n_end = (0 as i32);
__init[21][149].en_print = ((0 as i32)) != 0;
__init[21][149].m_ofst = (0 as u32);
__init[21][150].construct = Some(ipareg_construct_dummy);
__init[21][150].parse = Some(ipareg_parse_dummy);
__init[21][150].offset = (((2340 as i32)) as u32);
__init[21][150].n_ofst = (((4 as i32)) as u32);
__init[21][150].n_start = (0 as i32);
__init[21][150].n_end = (0 as i32);
__init[21][150].en_print = ((0 as i32)) != 0;
__init[21][150].m_ofst = (0 as u32);
__init[21][151].construct = Some(ipareg_construct_dummy);
__init[21][151].parse = Some(ipareg_parse_dummy);
__init[21][151].offset = (((4204 as i32)) as u32);
__init[21][151].n_ofst = (((128 as i32)) as u32);
__init[21][151].n_start = (0 as i32);
__init[21][151].n_end = (0 as i32);
__init[21][151].en_print = ((0 as i32)) != 0;
__init[21][151].m_ofst = (0 as u32);
__init[21][87].construct = Some(ipareg_construct_dummy);
__init[21][87].parse = Some(ipareg_parse_dummy);
__init[21][87].offset = (((33480 as i32)) as u32);
__init[21][87].n_ofst = (0 as u32);
__init[21][87].n_start = (0 as i32);
__init[21][87].n_end = (0 as i32);
__init[21][87].en_print = ((0 as i32)) != 0;
__init[21][87].m_ofst = (0 as u32);
__init[21][89].construct = Some(ipareg_construct_dummy);
__init[21][89].parse = Some(ipareg_parse_dummy);
__init[21][89].offset = (((33488 as i32)) as u32);
__init[21][89].n_ofst = (0 as u32);
__init[21][89].n_start = (0 as i32);
__init[21][89].n_end = (0 as i32);
__init[21][89].en_print = ((0 as i32)) != 0;
__init[21][89].m_ofst = (0 as u32);
__init[21][86].construct = Some(ipareg_construct_rx_hps_clients_depth0_v4_5);
__init[21][86].parse = Some(ipareg_parse_dummy);
__init[21][86].offset = (((33476 as i32)) as u32);
__init[21][86].n_ofst = (0 as u32);
__init[21][86].n_start = (0 as i32);
__init[21][86].n_end = (0 as i32);
__init[21][86].en_print = ((0 as i32)) != 0;
__init[21][86].m_ofst = (0 as u32);
__init[21][88].construct = Some(ipareg_construct_rx_hps_clients_depth0_v4_5);
__init[21][88].parse = Some(ipareg_parse_dummy);
__init[21][88].offset = (((33484 as i32)) as u32);
__init[21][88].n_ofst = (0 as u32);
__init[21][88].n_start = (0 as i32);
__init[21][88].n_end = (0 as i32);
__init[21][88].en_print = ((0 as i32)) != 0;
__init[21][88].m_ofst = (0 as u32);
__init[21][95].construct = Some(ipareg_construct_dummy);
__init[21][95].parse = Some(ipareg_parse_dummy);
__init[21][95].offset = (((34180 as i32)) as u32);
__init[21][95].n_ofst = (0 as u32);
__init[21][95].n_start = (0 as i32);
__init[21][95].n_end = (0 as i32);
__init[21][95].en_print = ((0 as i32)) != 0;
__init[21][95].m_ofst = (0 as u32);
__init[21][96].construct = Some(ipareg_construct_dummy);
__init[21][96].parse = Some(ipareg_parse_dummy);
__init[21][96].offset = (((34184 as i32)) as u32);
__init[21][96].n_ofst = (0 as u32);
__init[21][96].n_start = (0 as i32);
__init[21][96].n_end = (0 as i32);
__init[21][96].en_print = ((0 as i32)) != 0;
__init[21][96].m_ofst = (0 as u32);
__init[21][97].construct = Some(ipareg_construct_dummy);
__init[21][97].parse = Some(ipareg_parse_dummy);
__init[21][97].offset = (((34188 as i32)) as u32);
__init[21][97].n_ofst = (0 as u32);
__init[21][97].n_start = (0 as i32);
__init[21][97].n_end = (0 as i32);
__init[21][97].en_print = ((0 as i32)) != 0;
__init[21][97].m_ofst = (0 as u32);
__init[21][98].construct = Some(ipareg_construct_dummy);
__init[21][98].parse = Some(ipareg_parse_dummy);
__init[21][98].offset = (((34192 as i32)) as u32);
__init[21][98].n_ofst = (0 as u32);
__init[21][98].n_start = (0 as i32);
__init[21][98].n_end = (0 as i32);
__init[21][98].en_print = ((0 as i32)) != 0;
__init[21][98].m_ofst = (0 as u32);
__init[21][125].construct = Some(ipareg_construct_dummy);
__init[21][125].parse = Some(ipareg_parse_dummy);
__init[21][125].offset = (((34816 as i32)) as u32);
__init[21][125].n_ofst = (((4 as i32)) as u32);
__init[21][125].n_start = (0 as i32);
__init[21][125].n_end = (30 as i32);
__init[21][125].en_print = ((0 as i32)) != 0;
__init[21][125].m_ofst = (0 as u32);
__init[21][127].construct = Some(ipareg_construct_dummy);
__init[21][127].parse = Some(ipareg_parse_dummy);
__init[21][127].offset = (((36864 as i32)) as u32);
__init[21][127].n_ofst = (((4 as i32)) as u32);
__init[21][127].n_start = (0 as i32);
__init[21][127].n_end = (30 as i32);
__init[21][127].en_print = ((0 as i32)) != 0;
__init[21][127].m_ofst = (0 as u32);
__init[21][126].construct = Some(ipareg_construct_dummy);
__init[21][126].parse = Some(ipareg_parse_dummy);
__init[21][126].offset = (((37888 as i32)) as u32);
__init[21][126].n_ofst = (((4 as i32)) as u32);
__init[21][126].n_start = (0 as i32);
__init[21][126].n_end = (30 as i32);
__init[21][126].en_print = ((0 as i32)) != 0;
__init[21][126].m_ofst = (0 as u32);
__init[21][1].construct = Some(ipareg_construct_dummy);
__init[21][1].parse = Some(ipareg_parse_dummy);
__init[21][1].offset = (((49160 as i32)) as u32);
__init[21][1].n_ofst = (((4096 as i32)) as u32);
__init[21][1].n_start = (0 as i32);
__init[21][1].n_end = (0 as i32);
__init[21][1].en_print = ((0 as i32)) != 0;
__init[21][1].m_ofst = (0 as u32);
__init[21][2].construct = Some(ipareg_construct_dummy);
__init[21][2].parse = Some(ipareg_parse_dummy);
__init[21][2].offset = (((49164 as i32)) as u32);
__init[21][2].n_ofst = (((4096 as i32)) as u32);
__init[21][2].n_start = (0 as i32);
__init[21][2].n_end = (0 as i32);
__init[21][2].en_print = ((0 as i32)) != 0;
__init[21][2].m_ofst = (0 as u32);
__init[21][3].construct = Some(ipareg_construct_dummy);
__init[21][3].parse = Some(ipareg_parse_dummy);
__init[21][3].offset = (((49168 as i32)) as u32);
__init[21][3].n_ofst = (((4096 as i32)) as u32);
__init[21][3].n_start = (0 as i32);
__init[21][3].n_end = (0 as i32);
__init[21][3].en_print = ((0 as i32)) != 0;
__init[21][3].m_ofst = (0 as u32);
__init[21][121].construct = Some(ipareg_construct_dummy);
__init[21][121].parse = Some(ipareg_parse_dummy);
__init[21][121].offset = (((49176 as i32)) as u32);
__init[21][121].n_ofst = (((4096 as i32)) as u32);
__init[21][121].n_start = (0 as i32);
__init[21][121].n_end = (0 as i32);
__init[21][121].en_print = ((0 as i32)) != 0;
__init[21][121].m_ofst = (0 as u32);
__init[21][4].construct = Some(ipareg_construct_dummy);
__init[21][4].parse = Some(ipareg_parse_dummy);
__init[21][4].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][4].n_ofst = (((4096 as i32)) as u32);
__init[21][4].n_start = (0 as i32);
__init[21][4].n_end = (0 as i32);
__init[21][4].en_print = ((0 as i32)) != 0;
__init[21][4].m_ofst = (0 as u32);
__init[21][135].construct = Some(ipareg_construct_dummy);
__init[21][135].parse = Some(ipareg_parse_dummy);
__init[21][135].offset = (((49200 as i32)) as u32);
__init[21][135].n_ofst = (((4096 as i32)) as u32);
__init[21][135].n_start = (0 as i32);
__init[21][135].n_end = (0 as i32);
__init[21][135].en_print = ((0 as i32)) != 0;
__init[21][135].m_ofst = (((4 as i32)) as u32);
__init[21][5].construct = Some(ipareg_construct_dummy);
__init[21][5].parse = Some(ipareg_parse_dummy);
__init[21][5].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][5].n_ofst = (((4096 as i32)) as u32);
__init[21][5].n_start = (0 as i32);
__init[21][5].n_end = (0 as i32);
__init[21][5].en_print = ((0 as i32)) != 0;
__init[21][5].m_ofst = (0 as u32);
__init[21][137].construct = Some(ipareg_construct_dummy);
__init[21][137].parse = Some(ipareg_parse_dummy);
__init[21][137].offset = (((49232 as i32)) as u32);
__init[21][137].n_ofst = (((4096 as i32)) as u32);
__init[21][137].n_start = (0 as i32);
__init[21][137].n_end = (0 as i32);
__init[21][137].en_print = ((0 as i32)) != 0;
__init[21][137].m_ofst = (((4 as i32)) as u32);
__init[21][6].construct = Some(ipareg_construct_dummy);
__init[21][6].parse = Some(ipareg_parse_dummy);
__init[21][6].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][6].n_ofst = (((4096 as i32)) as u32);
__init[21][6].n_start = (0 as i32);
__init[21][6].n_end = (0 as i32);
__init[21][6].en_print = ((0 as i32)) != 0;
__init[21][6].m_ofst = (0 as u32);
__init[21][136].construct = Some(ipareg_construct_dummy);
__init[21][136].parse = Some(ipareg_parse_dummy);
__init[21][136].offset = (((49264 as i32)) as u32);
__init[21][136].n_ofst = (((4096 as i32)) as u32);
__init[21][136].n_start = (0 as i32);
__init[21][136].n_end = (0 as i32);
__init[21][136].en_print = ((0 as i32)) != 0;
__init[21][136].m_ofst = (((4 as i32)) as u32);
__init[21][7].construct = Some(ipareg_construct_dummy);
__init[21][7].parse = Some(ipareg_parse_dummy);
__init[21][7].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][7].n_ofst = (((4096 as i32)) as u32);
__init[21][7].n_start = (0 as i32);
__init[21][7].n_end = (0 as i32);
__init[21][7].en_print = ((0 as i32)) != 0;
__init[21][7].m_ofst = (0 as u32);
__init[21][8].construct = Some(ipareg_construct_dummy);
__init[21][8].parse = Some(ipareg_parse_dummy);
__init[21][8].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][8].n_ofst = (((4096 as i32)) as u32);
__init[21][8].n_start = (0 as i32);
__init[21][8].n_end = (0 as i32);
__init[21][8].en_print = ((0 as i32)) != 0;
__init[21][8].m_ofst = (0 as u32);
__init[21][9].construct = Some(ipareg_construct_dummy);
__init[21][9].parse = Some(ipareg_parse_dummy);
__init[21][9].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[21][9].n_ofst = (((4096 as i32)) as u32);
__init[21][9].n_start = (0 as i32);
__init[21][9].n_end = (0 as i32);
__init[21][9].en_print = ((0 as i32)) != 0;
__init[21][9].m_ofst = (0 as u32);
__init[21][58].construct = Some(ipareg_construct_dummy);
__init[21][58].parse = Some(ipareg_parse_dummy);
__init[21][58].offset = (((49180 as i32)) as u32);
__init[21][58].n_ofst = (((4096 as i32)) as u32);
__init[21][58].n_start = (0 as i32);
__init[21][58].n_end = (0 as i32);
__init[21][58].en_print = ((1 as i32)) != 0;
__init[21][58].m_ofst = (0 as u32);
__init[21][122].construct = Some(ipareg_construct_dummy);
__init[21][122].parse = Some(ipareg_parse_dummy);
__init[21][122].offset = (((49184 as i32)) as u32);
__init[21][122].n_ofst = (((4096 as i32)) as u32);
__init[21][122].n_start = (0 as i32);
__init[21][122].n_end = (0 as i32);
__init[21][122].en_print = ((1 as i32)) != 0;
__init[21][122].m_ofst = (0 as u32);
__init[21][123].construct = Some(ipareg_construct_dummy);
__init[21][123].parse = Some(ipareg_parse_dummy);
__init[21][123].offset = (((49188 as i32)) as u32);
__init[21][123].n_ofst = (((4096 as i32)) as u32);
__init[21][123].n_start = (0 as i32);
__init[21][123].n_end = (0 as i32);
__init[21][123].en_print = ((1 as i32)) != 0;
__init[21][123].m_ofst = (0 as u32);
__init[21][124].construct = Some(ipareg_construct_dummy);
__init[21][124].parse = Some(ipareg_parse_dummy);
__init[21][124].offset = (((49192 as i32)) as u32);
__init[21][124].n_ofst = (((4096 as i32)) as u32);
__init[21][124].n_start = (0 as i32);
__init[21][124].n_end = (0 as i32);
__init[21][124].en_print = ((1 as i32)) != 0;
__init[21][124].m_ofst = (0 as u32);
__init[24][15].construct = Some(ipareg_construct_dummy);
__init[24][15].parse = Some(ipareg_parse_dummy);
__init[24][15].offset = (((64 as i32)) as u32);
__init[24][15].n_ofst = (0 as u32);
__init[24][15].n_start = (0 as i32);
__init[24][15].n_end = (0 as i32);
__init[24][15].en_print = ((0 as i32)) != 0;
__init[24][15].m_ofst = (0 as u32);
__init[24][12].construct = Some(ipareg_construct_dummy);
__init[24][12].parse = Some(ipareg_parse_dummy);
__init[24][12].offset = (((68 as i32)) as u32);
__init[24][12].n_ofst = (0 as u32);
__init[24][12].n_start = (0 as i32);
__init[24][12].n_end = (0 as i32);
__init[24][12].en_print = ((0 as i32)) != 0;
__init[24][12].m_ofst = (0 as u32);
__init[24][130].construct = Some(ipareg_construct_dummy);
__init[24][130].parse = Some(ipareg_parse_ipa_flavor_0);
__init[24][130].offset = (0 as u32);
__init[24][130].n_ofst = (0 as u32);
__init[24][130].n_start = (0 as i32);
__init[24][130].n_end = (0 as i32);
__init[24][130].en_print = ((0 as i32)) != 0;
__init[24][130].m_ofst = (0 as u32);
__init[24][131].construct = Some(ipareg_construct_dummy);
__init[24][131].parse = Some(ipareg_parse_ipa_flavor_9);
__init[24][131].offset = (((36 as i32)) as u32);
__init[24][131].n_ofst = (0 as u32);
__init[24][131].n_start = (0 as i32);
__init[24][131].n_end = (0 as i32);
__init[24][131].en_print = ((0 as i32)) != 0;
__init[24][131].m_ofst = (0 as u32);
__init[24][11].construct = Some(ipareg_construct_dummy);
__init[24][11].parse = Some(ipareg_parse_dummy);
__init[24][11].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][11].n_ofst = (0 as u32);
__init[24][11].n_start = (0 as i32);
__init[24][11].n_end = (0 as i32);
__init[24][11].en_print = ((0 as i32)) != 0;
__init[24][11].m_ofst = (0 as u32);
__init[24][16].construct = Some(ipareg_construct_comp_cfg_v5_0);
__init[24][16].parse = Some(ipareg_parse_comp_cfg_v5_0);
__init[24][16].offset = (((72 as i32)) as u32);
__init[24][16].n_ofst = (0 as u32);
__init[24][16].n_start = (0 as i32);
__init[24][16].n_end = (0 as i32);
__init[24][16].en_print = ((0 as i32)) != 0;
__init[24][16].m_ofst = (0 as u32);
__init[24][99].construct = Some(ipareg_construct_clkon_cfg_v4_5);
__init[24][99].parse = Some(ipareg_parse_clkon_cfg_v4_5);
__init[24][99].offset = (((80 as i32)) as u32);
__init[24][99].n_ofst = (0 as u32);
__init[24][99].n_start = (0 as i32);
__init[24][99].n_end = (0 as i32);
__init[24][99].en_print = ((0 as i32)) != 0;
__init[24][99].m_ofst = (0 as u32);
__init[24][0].construct = Some(ipareg_construct_route_v5_0);
__init[24][0].parse = Some(ipareg_parse_dummy);
__init[24][0].offset = (((84 as i32)) as u32);
__init[24][0].n_ofst = (0 as u32);
__init[24][0].n_start = (0 as i32);
__init[24][0].n_end = (0 as i32);
__init[24][0].en_print = ((0 as i32)) != 0;
__init[24][0].m_ofst = (0 as u32);
__init[24][63].construct = Some(ipareg_construct_dummy);
__init[24][63].parse = Some(ipareg_parse_shared_mem_size);
__init[24][63].offset = (((92 as i32)) as u32);
__init[24][63].n_ofst = (0 as u32);
__init[24][63].n_start = (0 as i32);
__init[24][63].n_end = (0 as i32);
__init[24][63].en_print = ((0 as i32)) != 0;
__init[24][63].m_ofst = (0 as u32);
__init[24][14].construct = Some(ipareg_construct_dummy);
__init[24][14].parse = Some(ipareg_parse_dummy);
__init[24][14].offset = (((96 as i32)) as u32);
__init[24][14].n_ofst = (0 as u32);
__init[24][14].n_start = (0 as i32);
__init[24][14].n_end = (0 as i32);
__init[24][14].en_print = ((1 as i32)) != 0;
__init[24][14].m_ofst = (0 as u32);
__init[24][13].construct = Some(ipareg_construct_dummy);
__init[24][13].parse = Some(ipareg_parse_dummy);
__init[24][13].offset = (((100 as i32)) as u32);
__init[24][13].n_ofst = (0 as u32);
__init[24][13].n_start = (0 as i32);
__init[24][13].n_end = (0 as i32);
__init[24][13].en_print = ((1 as i32)) != 0;
__init[24][13].m_ofst = (0 as u32);
__init[24][91].construct = Some(ipareg_construct_qsb_max_writes);
__init[24][91].parse = Some(ipareg_parse_qsb_max_writes);
__init[24][91].offset = (((112 as i32)) as u32);
__init[24][91].n_ofst = (0 as u32);
__init[24][91].n_start = (0 as i32);
__init[24][91].n_end = (0 as i32);
__init[24][91].en_print = ((0 as i32)) != 0;
__init[24][91].m_ofst = (0 as u32);
__init[24][92].construct = Some(ipareg_construct_qsb_max_reads_v4_0);
__init[24][92].parse = Some(ipareg_parse_qsb_max_reads);
__init[24][92].offset = (((116 as i32)) as u32);
__init[24][92].n_ofst = (0 as u32);
__init[24][92].n_start = (0 as i32);
__init[24][92].n_end = (0 as i32);
__init[24][92].en_print = ((0 as i32)) != 0;
__init[24][92].m_ofst = (0 as u32);
__init[24][18].construct = Some(ipareg_construct_dummy);
__init[24][18].parse = Some(ipareg_parse_dummy);
__init[24][18].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][18].n_ofst = (0 as u32);
__init[24][18].n_start = (0 as i32);
__init[24][18].n_end = (0 as i32);
__init[24][18].en_print = ((1 as i32)) != 0;
__init[24][18].m_ofst = (0 as u32);
__init[24][19].construct = Some(ipareg_construct_dummy);
__init[24][19].parse = Some(ipareg_parse_dummy);
__init[24][19].offset = (((196 as i32)) as u32);
__init[24][19].n_ofst = (0 as u32);
__init[24][19].n_start = (0 as i32);
__init[24][19].n_end = (0 as i32);
__init[24][19].en_print = ((1 as i32)) != 0;
__init[24][19].m_ofst = (0 as u32);
__init[24][21].construct = Some(ipareg_construct_dummy);
__init[24][21].parse = Some(ipareg_parse_dummy);
__init[24][21].offset = (((200 as i32)) as u32);
__init[24][21].n_ofst = (0 as u32);
__init[24][21].n_start = (0 as i32);
__init[24][21].n_end = (0 as i32);
__init[24][21].en_print = ((1 as i32)) != 0;
__init[24][21].m_ofst = (0 as u32);
__init[24][23].construct = Some(ipareg_construct_dummy);
__init[24][23].parse = Some(ipareg_parse_dummy);
__init[24][23].offset = (((204 as i32)) as u32);
__init[24][23].n_ofst = (0 as u32);
__init[24][23].n_start = (0 as i32);
__init[24][23].n_end = (0 as i32);
__init[24][23].en_print = ((1 as i32)) != 0;
__init[24][23].m_ofst = (0 as u32);
__init[24][24].construct = Some(ipareg_construct_dummy);
__init[24][24].parse = Some(ipareg_parse_dummy);
__init[24][24].offset = (((208 as i32)) as u32);
__init[24][24].n_ofst = (0 as u32);
__init[24][24].n_start = (0 as i32);
__init[24][24].n_end = (0 as i32);
__init[24][24].en_print = ((1 as i32)) != 0;
__init[24][24].m_ofst = (0 as u32);
__init[24][25].construct = Some(ipareg_construct_dummy);
__init[24][25].parse = Some(ipareg_parse_dummy);
__init[24][25].offset = (((212 as i32)) as u32);
__init[24][25].n_ofst = (0 as u32);
__init[24][25].n_start = (0 as i32);
__init[24][25].n_end = (0 as i32);
__init[24][25].en_print = ((1 as i32)) != 0;
__init[24][25].m_ofst = (0 as u32);
__init[24][26].construct = Some(ipareg_construct_dummy);
__init[24][26].parse = Some(ipareg_parse_dummy);
__init[24][26].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][26].n_ofst = (0 as u32);
__init[24][26].n_start = (0 as i32);
__init[24][26].n_end = (0 as i32);
__init[24][26].en_print = ((1 as i32)) != 0;
__init[24][26].m_ofst = (0 as u32);
__init[24][27].construct = Some(ipareg_construct_dummy);
__init[24][27].parse = Some(ipareg_parse_dummy);
__init[24][27].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][27].n_ofst = (0 as u32);
__init[24][27].n_start = (0 as i32);
__init[24][27].n_end = (0 as i32);
__init[24][27].en_print = ((1 as i32)) != 0;
__init[24][27].m_ofst = (0 as u32);
__init[24][28].construct = Some(ipareg_construct_dummy);
__init[24][28].parse = Some(ipareg_parse_state_tsp);
__init[24][28].offset = (((284 as i32)) as u32);
__init[24][28].n_ofst = (0 as u32);
__init[24][28].n_start = (0 as i32);
__init[24][28].n_end = (0 as i32);
__init[24][28].en_print = ((1 as i32)) != 0;
__init[24][28].m_ofst = (0 as u32);
__init[24][29].construct = Some(ipareg_construct_dummy);
__init[24][29].parse = Some(ipareg_parse_dummy);
__init[24][29].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][29].n_ofst = (0 as u32);
__init[24][29].n_start = (0 as i32);
__init[24][29].n_end = (0 as i32);
__init[24][29].en_print = ((1 as i32)) != 0;
__init[24][29].m_ofst = (0 as u32);
__init[24][132].construct = Some(ipareg_construct_dummy);
__init[24][132].parse = Some(ipareg_parse_dummy);
__init[24][132].offset = (((288 as i32)) as u32);
__init[24][132].n_ofst = (((4 as i32)) as u32);
__init[24][132].n_start = (0 as i32);
__init[24][132].n_end = (0 as i32);
__init[24][132].en_print = ((1 as i32)) != 0;
__init[24][132].m_ofst = (0 as u32);
__init[24][31].construct = Some(ipareg_construct_dummy);
__init[24][31].parse = Some(ipareg_parse_dummy);
__init[24][31].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][31].n_ofst = (0 as u32);
__init[24][31].n_start = (0 as i32);
__init[24][31].n_end = (0 as i32);
__init[24][31].en_print = ((1 as i32)) != 0;
__init[24][31].m_ofst = (0 as u32);
__init[24][32].construct = Some(ipareg_construct_dummy);
__init[24][32].parse = Some(ipareg_parse_dummy);
__init[24][32].offset = (((216 as i32)) as u32);
__init[24][32].n_ofst = (0 as u32);
__init[24][32].n_start = (0 as i32);
__init[24][32].n_end = (0 as i32);
__init[24][32].en_print = ((1 as i32)) != 0;
__init[24][32].m_ofst = (0 as u32);
__init[24][38].construct = Some(ipareg_construct_dummy);
__init[24][38].parse = Some(ipareg_parse_dummy);
__init[24][38].offset = (((1244 as i32)) as u32);
__init[24][38].n_ofst = (0 as u32);
__init[24][38].n_start = (0 as i32);
__init[24][38].n_end = (0 as i32);
__init[24][38].en_print = ((1 as i32)) != 0;
__init[24][38].m_ofst = (0 as u32);
__init[24][40].construct = Some(ipareg_construct_dummy);
__init[24][40].parse = Some(ipareg_parse_dummy);
__init[24][40].offset = (((252 as i32)) as u32);
__init[24][40].n_ofst = (0 as u32);
__init[24][40].n_start = (0 as i32);
__init[24][40].n_end = (0 as i32);
__init[24][40].en_print = ((1 as i32)) != 0;
__init[24][40].m_ofst = (0 as u32);
__init[24][68].construct = Some(ipareg_construct_dummy);
__init[24][68].parse = Some(ipareg_parse_dummy);
__init[24][68].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][68].n_ofst = (0 as u32);
__init[24][68].n_start = (0 as i32);
__init[24][68].n_end = (0 as i32);
__init[24][68].en_print = ((0 as i32)) != 0;
__init[24][68].m_ofst = (0 as u32);
__init[24][67].construct = Some(ipareg_construct_dummy);
__init[24][67].parse = Some(ipareg_parse_dummy);
__init[24][67].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][67].n_ofst = (0 as u32);
__init[24][67].n_start = (0 as i32);
__init[24][67].n_end = (0 as i32);
__init[24][67].en_print = ((0 as i32)) != 0;
__init[24][67].m_ofst = (0 as u32);
__init[24][140].construct = Some(ipareg_construct_dummy);
__init[24][140].parse = Some(ipareg_parse_dummy);
__init[24][140].offset = (((1028 as i32)) as u32);
__init[24][140].n_ofst = (0 as u32);
__init[24][140].n_start = (0 as i32);
__init[24][140].n_end = (0 as i32);
__init[24][140].en_print = ((0 as i32)) != 0;
__init[24][140].m_ofst = (0 as u32);
__init[24][71].construct = Some(ipareg_construct_dummy);
__init[24][71].parse = Some(ipareg_parse_dummy);
__init[24][71].offset = (((1136 as i32)) as u32);
__init[24][71].n_ofst = (0 as u32);
__init[24][71].n_start = (0 as i32);
__init[24][71].n_end = (0 as i32);
__init[24][71].en_print = ((0 as i32)) != 0;
__init[24][71].m_ofst = (0 as u32);
__init[24][72].construct = Some(ipareg_construct_dummy);
__init[24][72].parse = Some(ipareg_parse_dummy);
__init[24][72].offset = (((1144 as i32)) as u32);
__init[24][72].n_ofst = (0 as u32);
__init[24][72].n_start = (0 as i32);
__init[24][72].n_end = (0 as i32);
__init[24][72].en_print = ((0 as i32)) != 0;
__init[24][72].m_ofst = (0 as u32);
__init[24][93].construct = Some(ipareg_construct_tx_cfg_v5_0);
__init[24][93].parse = Some(ipareg_parse_tx_cfg_v5_0);
__init[24][93].offset = (((1160 as i32)) as u32);
__init[24][93].n_ofst = (0 as u32);
__init[24][93].n_start = (0 as i32);
__init[24][93].n_end = (0 as i32);
__init[24][93].en_print = ((0 as i32)) != 0;
__init[24][93].m_ofst = (0 as u32);
__init[24][94].construct = Some(ipareg_construct_idle_indication_cfg);
__init[24][94].parse = Some(ipareg_parse_dummy);
__init[24][94].offset = (((1192 as i32)) as u32);
__init[24][94].n_ofst = (0 as u32);
__init[24][94].n_start = (0 as i32);
__init[24][94].n_end = (0 as i32);
__init[24][94].en_print = ((0 as i32)) != 0;
__init[24][94].m_ofst = (0 as u32);
__init[24][100].construct = Some(ipareg_construct_qtime_timestamp_cfg_v5_5);
__init[24][100].parse = Some(ipareg_parse_dummy);
__init[24][100].offset = (((1196 as i32)) as u32);
__init[24][100].n_ofst = (0 as u32);
__init[24][100].n_start = (0 as i32);
__init[24][100].n_end = (0 as i32);
__init[24][100].en_print = ((1 as i32)) != 0;
__init[24][100].m_ofst = (0 as u32);
__init[24][102].construct = Some(ipareg_construct_timers_xo_clk_div_cfg);
__init[24][102].parse = Some(ipareg_parse_timers_xo_clk_div_cfg);
__init[24][102].offset = (((1200 as i32)) as u32);
__init[24][102].n_ofst = (0 as u32);
__init[24][102].n_start = (0 as i32);
__init[24][102].n_end = (0 as i32);
__init[24][102].en_print = ((1 as i32)) != 0;
__init[24][102].m_ofst = (0 as u32);
__init[24][101].construct = Some(ipareg_construct_timers_pulse_gran_cfg_v5_0);
__init[24][101].parse = Some(ipareg_parse_timers_pulse_gran_cfg_v5_0);
__init[24][101].offset = (((1204 as i32)) as u32);
__init[24][101].n_ofst = (0 as u32);
__init[24][101].n_start = (0 as i32);
__init[24][101].n_end = (0 as i32);
__init[24][101].en_print = ((1 as i32)) != 0;
__init[24][101].m_ofst = (0 as u32);
__init[24][164].construct = Some(ipareg_construct_dummy);
__init[24][164].parse = Some(ipareg_parse_dummy);
__init[24][164].offset = (((1252 as i32)) as u32);
__init[24][164].n_ofst = (0 as u32);
__init[24][164].n_start = (0 as i32);
__init[24][164].n_end = (0 as i32);
__init[24][164].en_print = ((0 as i32)) != 0;
__init[24][164].m_ofst = (0 as u32);
__init[24][165].construct = Some(ipareg_construct_dummy);
__init[24][165].parse = Some(ipareg_parse_dummy);
__init[24][165].offset = (((1256 as i32)) as u32);
__init[24][165].n_ofst = (0 as u32);
__init[24][165].n_start = (0 as i32);
__init[24][165].n_end = (0 as i32);
__init[24][165].en_print = ((0 as i32)) != 0;
__init[24][165].m_ofst = (0 as u32);
__init[24][76].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[24][76].parse = Some(ipareg_parse_dummy);
__init[24][76].offset = (((1280 as i32)) as u32);
__init[24][76].n_ofst = (((32 as i32)) as u32);
__init[24][76].n_start = (0 as i32);
__init[24][76].n_end = (0 as i32);
__init[24][76].en_print = ((0 as i32)) != 0;
__init[24][76].m_ofst = (0 as u32);
__init[24][77].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[24][77].parse = Some(ipareg_parse_dummy);
__init[24][77].offset = (((1284 as i32)) as u32);
__init[24][77].n_ofst = (((32 as i32)) as u32);
__init[24][77].n_start = (0 as i32);
__init[24][77].n_end = (0 as i32);
__init[24][77].en_print = ((0 as i32)) != 0;
__init[24][77].m_ofst = (0 as u32);
__init[24][80].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[24][80].parse = Some(ipareg_parse_dummy);
__init[24][80].offset = (((1536 as i32)) as u32);
__init[24][80].n_ofst = (((32 as i32)) as u32);
__init[24][80].n_start = (0 as i32);
__init[24][80].n_end = (0 as i32);
__init[24][80].en_print = ((0 as i32)) != 0;
__init[24][80].m_ofst = (0 as u32);
__init[24][81].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[24][81].parse = Some(ipareg_parse_dummy);
__init[24][81].offset = (((1540 as i32)) as u32);
__init[24][81].n_ofst = (((32 as i32)) as u32);
__init[24][81].n_start = (0 as i32);
__init[24][81].n_end = (0 as i32);
__init[24][81].en_print = ((0 as i32)) != 0;
__init[24][81].m_ofst = (0 as u32);
__init[24][78].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[24][78].parse = Some(ipareg_parse_dummy);
__init[24][78].offset = (((1288 as i32)) as u32);
__init[24][78].n_ofst = (((32 as i32)) as u32);
__init[24][78].n_start = (0 as i32);
__init[24][78].n_end = (0 as i32);
__init[24][78].en_print = ((0 as i32)) != 0;
__init[24][78].m_ofst = (0 as u32);
__init[24][79].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[24][79].parse = Some(ipareg_parse_dummy);
__init[24][79].offset = (((1292 as i32)) as u32);
__init[24][79].n_ofst = (((32 as i32)) as u32);
__init[24][79].n_start = (0 as i32);
__init[24][79].n_end = (0 as i32);
__init[24][79].en_print = ((0 as i32)) != 0;
__init[24][79].m_ofst = (0 as u32);
__init[24][82].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[24][82].parse = Some(ipareg_parse_dummy);
__init[24][82].offset = (((1544 as i32)) as u32);
__init[24][82].n_ofst = (((32 as i32)) as u32);
__init[24][82].n_start = (0 as i32);
__init[24][82].n_end = (0 as i32);
__init[24][82].en_print = ((0 as i32)) != 0;
__init[24][82].m_ofst = (0 as u32);
__init[24][83].construct = Some(ipareg_construct_rsrg_grp_xy_v5_0);
__init[24][83].parse = Some(ipareg_parse_dummy);
__init[24][83].offset = (((1548 as i32)) as u32);
__init[24][83].n_ofst = (((32 as i32)) as u32);
__init[24][83].n_start = (0 as i32);
__init[24][83].n_end = (0 as i32);
__init[24][83].en_print = ((0 as i32)) != 0;
__init[24][83].m_ofst = (0 as u32);
__init[24][44].construct = Some(ipareg_construct_dummy);
__init[24][44].parse = Some(ipareg_parse_dummy);
__init[24][44].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][44].n_ofst = (0 as u32);
__init[24][44].n_start = (0 as i32);
__init[24][44].n_end = (0 as i32);
__init[24][44].en_print = ((0 as i32)) != 0;
__init[24][44].m_ofst = (0 as u32);
__init[24][133].construct = Some(ipareg_construct_dummy);
__init[24][133].parse = Some(ipareg_parse_dummy);
__init[24][133].offset = (((1712 as i32)) as u32);
__init[24][133].n_ofst = (((4 as i32)) as u32);
__init[24][133].n_start = (0 as i32);
__init[24][133].n_end = (0 as i32);
__init[24][133].en_print = ((0 as i32)) != 0;
__init[24][133].m_ofst = (0 as u32);
__init[24][103].construct = Some(ipareg_construct_dummy);
__init[24][103].parse = Some(ipareg_parse_dummy);
__init[24][103].offset = (((1744 as i32)) as u32);
__init[24][103].n_ofst = (((4 as i32)) as u32);
__init[24][103].n_start = (0 as i32);
__init[24][103].n_end = (0 as i32);
__init[24][103].en_print = ((0 as i32)) != 0;
__init[24][103].m_ofst = (0 as u32);
__init[24][104].construct = Some(ipareg_construct_dummy);
__init[24][104].parse = Some(ipareg_parse_dummy);
__init[24][104].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][104].n_ofst = (((4 as i32)) as u32);
__init[24][104].n_start = (0 as i32);
__init[24][104].n_end = (0 as i32);
__init[24][104].en_print = ((0 as i32)) != 0;
__init[24][104].m_ofst = (0 as u32);
__init[24][134].construct = Some(ipareg_construct_dummy);
__init[24][134].parse = Some(ipareg_parse_dummy);
__init[24][134].offset = (((1808 as i32)) as u32);
__init[24][134].n_ofst = (((4 as i32)) as u32);
__init[24][134].n_start = (0 as i32);
__init[24][134].n_end = (0 as i32);
__init[24][134].en_print = ((0 as i32)) != 0;
__init[24][134].m_ofst = (((8 as i32)) as u32);
__init[24][105].construct = Some(ipareg_construct_dummy);
__init[24][105].parse = Some(ipareg_parse_dummy);
__init[24][105].offset = (((1760 as i32)) as u32);
__init[24][105].n_ofst = (((4 as i32)) as u32);
__init[24][105].n_start = (0 as i32);
__init[24][105].n_end = (0 as i32);
__init[24][105].en_print = ((0 as i32)) != 0;
__init[24][105].m_ofst = (0 as u32);
__init[24][106].construct = Some(ipareg_construct_dummy);
__init[24][106].parse = Some(ipareg_parse_dummy);
__init[24][106].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][106].n_ofst = (((4 as i32)) as u32);
__init[24][106].n_start = (0 as i32);
__init[24][106].n_end = (0 as i32);
__init[24][106].en_print = ((0 as i32)) != 0;
__init[24][106].m_ofst = (0 as u32);
__init[24][138].construct = Some(ipareg_construct_dummy);
__init[24][138].parse = Some(ipareg_parse_dummy);
__init[24][138].offset = (((1872 as i32)) as u32);
__init[24][138].n_ofst = (((4 as i32)) as u32);
__init[24][138].n_start = (0 as i32);
__init[24][138].n_end = (0 as i32);
__init[24][138].en_print = ((0 as i32)) != 0;
__init[24][138].m_ofst = (((8 as i32)) as u32);
__init[24][107].construct = Some(ipareg_construct_dummy);
__init[24][107].parse = Some(ipareg_parse_dummy);
__init[24][107].offset = (((1792 as i32)) as u32);
__init[24][107].n_ofst = (0 as u32);
__init[24][107].n_start = (0 as i32);
__init[24][107].n_end = (0 as i32);
__init[24][107].en_print = ((0 as i32)) != 0;
__init[24][107].m_ofst = (0 as u32);
__init[24][108].construct = Some(ipareg_construct_dummy);
__init[24][108].parse = Some(ipareg_parse_dummy);
__init[24][108].offset = (((1796 as i32)) as u32);
__init[24][108].n_ofst = (0 as u32);
__init[24][108].n_start = (0 as i32);
__init[24][108].n_end = (0 as i32);
__init[24][108].en_print = ((0 as i32)) != 0;
__init[24][108].m_ofst = (0 as u32);
__init[24][109].construct = Some(ipareg_construct_dummy);
__init[24][109].parse = Some(ipareg_parse_dummy);
__init[24][109].offset = (((1800 as i32)) as u32);
__init[24][109].n_ofst = (0 as u32);
__init[24][109].n_start = (0 as i32);
__init[24][109].n_end = (0 as i32);
__init[24][109].en_print = ((0 as i32)) != 0;
__init[24][109].m_ofst = (0 as u32);
__init[24][110].construct = Some(ipareg_construct_dummy);
__init[24][110].parse = Some(ipareg_parse_dummy);
__init[24][110].offset = (((1804 as i32)) as u32);
__init[24][110].n_ofst = (0 as u32);
__init[24][110].n_start = (0 as i32);
__init[24][110].n_end = (0 as i32);
__init[24][110].en_print = ((0 as i32)) != 0;
__init[24][110].m_ofst = (0 as u32);
__init[24][119].construct = Some(ipareg_construct_dummy);
__init[24][119].parse = Some(ipareg_parse_dummy);
__init[24][119].offset = (((1776 as i32)) as u32);
__init[24][119].n_ofst = (((4 as i32)) as u32);
__init[24][119].n_start = (0 as i32);
__init[24][119].n_end = (0 as i32);
__init[24][119].en_print = ((1 as i32)) != 0;
__init[24][119].m_ofst = (0 as u32);
__init[24][120].construct = Some(ipareg_construct_dummy);
__init[24][120].parse = Some(ipareg_parse_dummy);
__init[24][120].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][120].n_ofst = (((4 as i32)) as u32);
__init[24][120].n_start = (0 as i32);
__init[24][120].n_end = (0 as i32);
__init[24][120].en_print = ((1 as i32)) != 0;
__init[24][120].m_ofst = (0 as u32);
__init[24][139].construct = Some(ipareg_construct_dummy);
__init[24][139].parse = Some(ipareg_parse_dummy);
__init[24][139].offset = (((1936 as i32)) as u32);
__init[24][139].n_ofst = (((4 as i32)) as u32);
__init[24][139].n_start = (0 as i32);
__init[24][139].n_end = (0 as i32);
__init[24][139].en_print = ((1 as i32)) != 0;
__init[24][139].m_ofst = (((8 as i32)) as u32);
__init[24][49].construct = Some(ipareg_construct_endp_init_ctrl_n_v4_0);
__init[24][49].parse = Some(ipareg_parse_dummy);
__init[24][49].offset = (((4096 as i32)) as u32);
__init[24][49].n_ofst = (((128 as i32)) as u32);
__init[24][49].n_start = (0 as i32);
__init[24][49].n_end = (30 as i32);
__init[24][49].en_print = ((1 as i32)) != 0;
__init[24][49].m_ofst = (0 as u32);
__init[24][50].construct = Some(ipareg_construct_endp_init_ctrl_scnd_n);
__init[24][50].parse = Some(ipareg_parse_dummy);
__init[24][50].offset = (((4100 as i32)) as u32);
__init[24][50].n_ofst = (((128 as i32)) as u32);
__init[24][50].n_start = (0 as i32);
__init[24][50].n_end = (30 as i32);
__init[24][50].en_print = ((1 as i32)) != 0;
__init[24][50].m_ofst = (0 as u32);
__init[24][57].construct = Some(ipareg_construct_endp_init_cfg_n);
__init[24][57].parse = Some(ipareg_parse_dummy);
__init[24][57].offset = (((4104 as i32)) as u32);
__init[24][57].n_ofst = (((128 as i32)) as u32);
__init[24][57].n_start = (0 as i32);
__init[24][57].n_end = (30 as i32);
__init[24][57].en_print = ((1 as i32)) != 0;
__init[24][57].m_ofst = (0 as u32);
__init[24][47].construct = Some(ipareg_construct_endp_init_nat_n);
__init[24][47].parse = Some(ipareg_parse_dummy);
__init[24][47].offset = (((4108 as i32)) as u32);
__init[24][47].n_ofst = (((128 as i32)) as u32);
__init[24][47].n_start = (0 as i32);
__init[24][47].n_end = (10 as i32);
__init[24][47].en_print = ((0 as i32)) != 0;
__init[24][47].m_ofst = (0 as u32);
__init[24][41].construct = Some(ipareg_construct_endp_init_hdr_n_v4_9);
__init[24][41].parse = Some(ipareg_parse_dummy);
__init[24][41].offset = (((4112 as i32)) as u32);
__init[24][41].n_ofst = (((128 as i32)) as u32);
__init[24][41].n_start = (0 as i32);
__init[24][41].n_end = (30 as i32);
__init[24][41].en_print = ((0 as i32)) != 0;
__init[24][41].m_ofst = (0 as u32);
__init[24][42].construct = Some(ipareg_construct_endp_init_hdr_ext_n_v5_0);
__init[24][42].parse = Some(ipareg_parse_dummy);
__init[24][42].offset = (((4116 as i32)) as u32);
__init[24][42].n_ofst = (((128 as i32)) as u32);
__init[24][42].n_start = (0 as i32);
__init[24][42].n_end = (30 as i32);
__init[24][42].en_print = ((1 as i32)) != 0;
__init[24][42].m_ofst = (0 as u32);
__init[24][60].construct = Some(ipareg_construct_endp_init_hdr_metadata_n);
__init[24][60].parse = Some(ipareg_parse_dummy);
__init[24][60].offset = (((4124 as i32)) as u32);
__init[24][60].n_ofst = (((128 as i32)) as u32);
__init[24][60].n_start = (0 as i32);
__init[24][60].n_end = (10 as i32);
__init[24][60].en_print = ((0 as i32)) != 0;
__init[24][60].m_ofst = (0 as u32);
__init[24][46].construct = Some(ipareg_construct_endp_init_mode_n_v5_0);
__init[24][46].parse = Some(ipareg_parse_dummy);
__init[24][46].offset = (((4128 as i32)) as u32);
__init[24][46].n_ofst = (((128 as i32)) as u32);
__init[24][46].n_start = (0 as i32);
__init[24][46].n_end = (10 as i32);
__init[24][46].en_print = ((0 as i32)) != 0;
__init[24][46].m_ofst = (0 as u32);
__init[24][43].construct = Some(ipareg_construct_endp_init_aggr_n_v4_5);
__init[24][43].parse = Some(ipareg_parse_endp_init_aggr_n_v4_5);
__init[24][43].offset = (((4132 as i32)) as u32);
__init[24][43].n_ofst = (((128 as i32)) as u32);
__init[24][43].n_start = (0 as i32);
__init[24][43].n_end = (30 as i32);
__init[24][43].en_print = ((1 as i32)) != 0;
__init[24][43].m_ofst = (0 as u32);
__init[24][54].construct = Some(ipareg_construct_endp_init_deaggr_n_v4_5);
__init[24][54].parse = Some(ipareg_parse_dummy);
__init[24][54].offset = (((4148 as i32)) as u32);
__init[24][54].n_ofst = (((128 as i32)) as u32);
__init[24][54].n_start = (0 as i32);
__init[24][54].n_end = (10 as i32);
__init[24][54].en_print = ((0 as i32)) != 0;
__init[24][54].m_ofst = (0 as u32);
__init[24][62].construct = Some(ipareg_construct_endp_init_rsrc_grp_n_v5_0);
__init[24][62].parse = Some(ipareg_parse_dummy);
__init[24][62].offset = (((4152 as i32)) as u32);
__init[24][62].n_ofst = (((128 as i32)) as u32);
__init[24][62].n_start = (0 as i32);
__init[24][62].n_end = (30 as i32);
__init[24][62].en_print = ((0 as i32)) != 0;
__init[24][62].m_ofst = (0 as u32);
__init[24][55].construct = Some(ipareg_construct_dummy);
__init[24][55].parse = Some(ipareg_parse_dummy);
__init[24][55].offset = (((4156 as i32)) as u32);
__init[24][55].n_ofst = (((128 as i32)) as u32);
__init[24][55].n_start = (0 as i32);
__init[24][55].n_end = (10 as i32);
__init[24][55].en_print = ((0 as i32)) != 0;
__init[24][55].m_ofst = (0 as u32);
__init[24][73].construct = Some(ipareg_construct_endp_status_n_v5_0);
__init[24][73].parse = Some(ipareg_parse_dummy);
__init[24][73].offset = (((4160 as i32)) as u32);
__init[24][73].n_ofst = (((128 as i32)) as u32);
__init[24][73].n_start = (0 as i32);
__init[24][73].n_end = (30 as i32);
__init[24][73].en_print = ((1 as i32)) != 0;
__init[24][73].m_ofst = (0 as u32);
__init[24][48].construct = Some(ipareg_construct_endp_init_conn_track_n);
__init[24][48].parse = Some(ipareg_parse_dummy);
__init[24][48].offset = (((4176 as i32)) as u32);
__init[24][48].n_ofst = (((128 as i32)) as u32);
__init[24][48].n_start = (0 as i32);
__init[24][48].n_end = (10 as i32);
__init[24][48].en_print = ((0 as i32)) != 0;
__init[24][48].m_ofst = (0 as u32);
__init[24][75].construct = Some(ipareg_construct_dummy);
__init[24][75].parse = Some(ipareg_parse_dummy);
__init[24][75].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][75].n_ofst = (((112 as i32)) as u32);
__init[24][75].n_start = (0 as i32);
__init[24][75].n_end = (31 as i32);
__init[24][75].en_print = ((1 as i32)) != 0;
__init[24][75].m_ofst = (0 as u32);
__init[24][141].construct = Some(ipareg_construct_cache_cfg_n);
__init[24][141].parse = Some(ipareg_parse_cache_cfg_n);
__init[24][141].offset = (((4188 as i32)) as u32);
__init[24][141].n_ofst = (((128 as i32)) as u32);
__init[24][141].n_start = (0 as i32);
__init[24][141].n_end = (31 as i32);
__init[24][141].en_print = ((1 as i32)) != 0;
__init[24][141].m_ofst = (0 as u32);
__init[24][142].construct = Some(ipareg_construct_cache_cfg_n);
__init[24][142].parse = Some(ipareg_parse_cache_cfg_n);
__init[24][142].offset = (((4208 as i32)) as u32);
__init[24][142].n_ofst = (((128 as i32)) as u32);
__init[24][142].n_start = (0 as i32);
__init[24][142].n_end = (31 as i32);
__init[24][142].en_print = ((1 as i32)) != 0;
__init[24][142].m_ofst = (0 as u32);
__init[24][51].construct = Some(ipareg_construct_dummy);
__init[24][51].parse = Some(ipareg_parse_dummy);
__init[24][51].offset = (((4200 as i32)) as u32);
__init[24][51].n_ofst = (((128 as i32)) as u32);
__init[24][51].n_start = (0 as i32);
__init[24][51].n_end = (30 as i32);
__init[24][51].en_print = ((1 as i32)) != 0;
__init[24][51].m_ofst = (0 as u32);
__init[24][59].construct = Some(ipareg_construct_endp_init_hdr_metadata_mask_n);
__init[24][59].parse = Some(ipareg_parse_dummy);
__init[24][59].offset = (((4120 as i32)) as u32);
__init[24][59].n_ofst = (((128 as i32)) as u32);
__init[24][59].n_start = (13 as i32);
__init[24][59].n_end = (30 as i32);
__init[24][59].en_print = ((1 as i32)) != 0;
__init[24][59].m_ofst = (0 as u32);
__init[24][52].construct = Some(ipareg_construct_endp_init_hol_block_en_n);
__init[24][52].parse = Some(ipareg_parse_dummy);
__init[24][52].offset = (((4140 as i32)) as u32);
__init[24][52].n_ofst = (((128 as i32)) as u32);
__init[24][52].n_start = (13 as i32);
__init[24][52].n_end = (30 as i32);
__init[24][52].en_print = ((1 as i32)) != 0;
__init[24][52].m_ofst = (0 as u32);
__init[24][53].construct = Some(ipareg_construct_endp_init_hol_block_timer_n_v5_0);
__init[24][53].parse = Some(ipareg_parse_dummy);
__init[24][53].offset = (((4144 as i32)) as u32);
__init[24][53].n_ofst = (((128 as i32)) as u32);
__init[24][53].n_start = (13 as i32);
__init[24][53].n_end = (30 as i32);
__init[24][53].en_print = ((1 as i32)) != 0;
__init[24][53].m_ofst = (0 as u32);
__init[24][61].construct = Some(ipareg_construct_endp_init_prod_cfg_n_v5_5);
__init[24][61].parse = Some(ipareg_parse_endp_init_prod_cfg_n_v5_5);
__init[24][61].offset = (((4204 as i32)) as u32);
__init[24][61].n_ofst = (((128 as i32)) as u32);
__init[24][61].n_start = (13 as i32);
__init[24][61].n_end = (30 as i32);
__init[24][61].en_print = ((1 as i32)) != 0;
__init[24][61].m_ofst = (0 as u32);
__init[24][128].construct = Some(ipareg_construct_coal_evict_lru_v5_5);
__init[24][128].parse = Some(ipareg_parse_coal_evict_lru_v5_5);
__init[24][128].offset = (((2328 as i32)) as u32);
__init[24][128].n_ofst = (0 as u32);
__init[24][128].n_start = (0 as i32);
__init[24][128].n_end = (0 as i32);
__init[24][128].en_print = ((0 as i32)) != 0;
__init[24][128].m_ofst = (0 as u32);
__init[24][163].construct = Some(ipareg_construct_coal_master_cfg);
__init[24][163].parse = Some(ipareg_parse_coal_master_cfg);
__init[24][163].offset = (((2324 as i32)) as u32);
__init[24][163].n_ofst = (0 as u32);
__init[24][163].n_start = (0 as i32);
__init[24][163].n_end = (0 as i32);
__init[24][163].en_print = ((0 as i32)) != 0;
__init[24][163].m_ofst = (0 as u32);
__init[24][129].construct = Some(ipareg_construct_coal_qmap_cfg);
__init[24][129].parse = Some(ipareg_parse_coal_qmap_cfg);
__init[24][129].offset = (((2332 as i32)) as u32);
__init[24][129].n_ofst = (0 as u32);
__init[24][129].n_start = (0 as i32);
__init[24][129].n_end = (0 as i32);
__init[24][129].en_print = ((0 as i32)) != 0;
__init[24][129].m_ofst = (0 as u32);
__init[24][149].construct = Some(ipareg_construct_dummy);
__init[24][149].parse = Some(ipareg_parse_dummy);
__init[24][149].offset = (((2356 as i32)) as u32);
__init[24][149].n_ofst = (((4 as i32)) as u32);
__init[24][149].n_start = (0 as i32);
__init[24][149].n_end = (0 as i32);
__init[24][149].en_print = ((0 as i32)) != 0;
__init[24][149].m_ofst = (0 as u32);
__init[24][150].construct = Some(ipareg_construct_dummy);
__init[24][150].parse = Some(ipareg_parse_dummy);
__init[24][150].offset = (((2340 as i32)) as u32);
__init[24][150].n_ofst = (((4 as i32)) as u32);
__init[24][150].n_start = (0 as i32);
__init[24][150].n_end = (0 as i32);
__init[24][150].en_print = ((0 as i32)) != 0;
__init[24][150].m_ofst = (0 as u32);
__init[24][153].construct = Some(ipareg_construct_dummy);
__init[24][153].parse = Some(ipareg_parse_dummy);
__init[24][153].offset = (((2560 as i32)) as u32);
__init[24][153].n_ofst = (0 as u32);
__init[24][153].n_start = (0 as i32);
__init[24][153].n_end = (0 as i32);
__init[24][153].en_print = ((0 as i32)) != 0;
__init[24][153].m_ofst = (0 as u32);
__init[24][154].construct = Some(ipareg_construct_dummy);
__init[24][154].parse = Some(ipareg_parse_dummy);
__init[24][154].offset = (((2564 as i32)) as u32);
__init[24][154].n_ofst = (0 as u32);
__init[24][154].n_start = (0 as i32);
__init[24][154].n_end = (0 as i32);
__init[24][154].en_print = ((0 as i32)) != 0;
__init[24][154].m_ofst = (0 as u32);
__init[24][155].construct = Some(ipareg_construct_dummy);
__init[24][155].parse = Some(ipareg_parse_dummy);
__init[24][155].offset = (((2568 as i32)) as u32);
__init[24][155].n_ofst = (0 as u32);
__init[24][155].n_start = (0 as i32);
__init[24][155].n_end = (0 as i32);
__init[24][155].en_print = ((0 as i32)) != 0;
__init[24][155].m_ofst = (0 as u32);
__init[24][156].construct = Some(ipareg_construct_dummy);
__init[24][156].parse = Some(ipareg_parse_dummy);
__init[24][156].offset = (((2572 as i32)) as u32);
__init[24][156].n_ofst = (0 as u32);
__init[24][156].n_start = (0 as i32);
__init[24][156].n_end = (0 as i32);
__init[24][156].en_print = ((0 as i32)) != 0;
__init[24][156].m_ofst = (0 as u32);
__init[24][157].construct = Some(ipareg_construct_dummy);
__init[24][157].parse = Some(ipareg_parse_dummy);
__init[24][157].offset = (((2576 as i32)) as u32);
__init[24][157].n_ofst = (0 as u32);
__init[24][157].n_start = (0 as i32);
__init[24][157].n_end = (0 as i32);
__init[24][157].en_print = ((0 as i32)) != 0;
__init[24][157].m_ofst = (0 as u32);
__init[24][158].construct = Some(ipareg_construct_dummy);
__init[24][158].parse = Some(ipareg_parse_dummy);
__init[24][158].offset = (((2580 as i32)) as u32);
__init[24][158].n_ofst = (0 as u32);
__init[24][158].n_start = (0 as i32);
__init[24][158].n_end = (0 as i32);
__init[24][158].en_print = ((0 as i32)) != 0;
__init[24][158].m_ofst = (0 as u32);
__init[24][159].construct = Some(ipareg_construct_dummy);
__init[24][159].parse = Some(ipareg_parse_dummy);
__init[24][159].offset = (((2584 as i32)) as u32);
__init[24][159].n_ofst = (0 as u32);
__init[24][159].n_start = (0 as i32);
__init[24][159].n_end = (0 as i32);
__init[24][159].en_print = ((0 as i32)) != 0;
__init[24][159].m_ofst = (0 as u32);
__init[24][151].construct = Some(ipareg_construct_dummy);
__init[24][151].parse = Some(ipareg_parse_dummy);
__init[24][151].offset = (((4208 as i32)) as u32);
__init[24][151].n_ofst = (((128 as i32)) as u32);
__init[24][151].n_start = (0 as i32);
__init[24][151].n_end = (0 as i32);
__init[24][151].en_print = ((0 as i32)) != 0;
__init[24][151].m_ofst = (0 as u32);
__init[24][152].construct = Some(ipareg_construct_endp_init_nat_exc_suppress_n);
__init[24][152].parse = Some(ipareg_parse_dummy);
__init[24][152].offset = (((4216 as i32)) as u32);
__init[24][152].n_ofst = (((128 as i32)) as u32);
__init[24][152].n_start = (0 as i32);
__init[24][152].n_end = (0 as i32);
__init[24][152].en_print = ((0 as i32)) != 0;
__init[24][152].m_ofst = (0 as u32);
__init[24][87].construct = Some(ipareg_construct_dummy);
__init[24][87].parse = Some(ipareg_parse_dummy);
__init[24][87].offset = (((33480 as i32)) as u32);
__init[24][87].n_ofst = (0 as u32);
__init[24][87].n_start = (0 as i32);
__init[24][87].n_end = (0 as i32);
__init[24][87].en_print = ((0 as i32)) != 0;
__init[24][87].m_ofst = (0 as u32);
__init[24][89].construct = Some(ipareg_construct_dummy);
__init[24][89].parse = Some(ipareg_parse_dummy);
__init[24][89].offset = (((33488 as i32)) as u32);
__init[24][89].n_ofst = (0 as u32);
__init[24][89].n_start = (0 as i32);
__init[24][89].n_end = (0 as i32);
__init[24][89].en_print = ((0 as i32)) != 0;
__init[24][89].m_ofst = (0 as u32);
__init[24][86].construct = Some(ipareg_construct_rx_hps_clients_depth0_v4_5);
__init[24][86].parse = Some(ipareg_parse_dummy);
__init[24][86].offset = (((33476 as i32)) as u32);
__init[24][86].n_ofst = (0 as u32);
__init[24][86].n_start = (0 as i32);
__init[24][86].n_end = (0 as i32);
__init[24][86].en_print = ((0 as i32)) != 0;
__init[24][86].m_ofst = (0 as u32);
__init[24][88].construct = Some(ipareg_construct_rx_hps_clients_depth0_v4_5);
__init[24][88].parse = Some(ipareg_parse_dummy);
__init[24][88].offset = (((33484 as i32)) as u32);
__init[24][88].n_ofst = (0 as u32);
__init[24][88].n_start = (0 as i32);
__init[24][88].n_end = (0 as i32);
__init[24][88].en_print = ((0 as i32)) != 0;
__init[24][88].m_ofst = (0 as u32);
__init[24][95].construct = Some(ipareg_construct_dummy);
__init[24][95].parse = Some(ipareg_parse_dummy);
__init[24][95].offset = (((34180 as i32)) as u32);
__init[24][95].n_ofst = (0 as u32);
__init[24][95].n_start = (0 as i32);
__init[24][95].n_end = (0 as i32);
__init[24][95].en_print = ((0 as i32)) != 0;
__init[24][95].m_ofst = (0 as u32);
__init[24][96].construct = Some(ipareg_construct_dummy);
__init[24][96].parse = Some(ipareg_parse_dummy);
__init[24][96].offset = (((34184 as i32)) as u32);
__init[24][96].n_ofst = (0 as u32);
__init[24][96].n_start = (0 as i32);
__init[24][96].n_end = (0 as i32);
__init[24][96].en_print = ((0 as i32)) != 0;
__init[24][96].m_ofst = (0 as u32);
__init[24][97].construct = Some(ipareg_construct_dummy);
__init[24][97].parse = Some(ipareg_parse_dummy);
__init[24][97].offset = (((34188 as i32)) as u32);
__init[24][97].n_ofst = (0 as u32);
__init[24][97].n_start = (0 as i32);
__init[24][97].n_end = (0 as i32);
__init[24][97].en_print = ((0 as i32)) != 0;
__init[24][97].m_ofst = (0 as u32);
__init[24][98].construct = Some(ipareg_construct_dummy);
__init[24][98].parse = Some(ipareg_parse_dummy);
__init[24][98].offset = (((34192 as i32)) as u32);
__init[24][98].n_ofst = (0 as u32);
__init[24][98].n_start = (0 as i32);
__init[24][98].n_end = (0 as i32);
__init[24][98].en_print = ((0 as i32)) != 0;
__init[24][98].m_ofst = (0 as u32);
__init[24][160].construct = Some(ipareg_construct_dummy);
__init[24][160].parse = Some(ipareg_parse_dummy);
__init[24][160].offset = (((34268 as i32)) as u32);
__init[24][160].n_ofst = (0 as u32);
__init[24][160].n_start = (0 as i32);
__init[24][160].n_end = (0 as i32);
__init[24][160].en_print = ((0 as i32)) != 0;
__init[24][160].m_ofst = (0 as u32);
__init[24][161].construct = Some(ipareg_construct_dummy);
__init[24][161].parse = Some(ipareg_parse_dummy);
__init[24][161].offset = (((34272 as i32)) as u32);
__init[24][161].n_ofst = (0 as u32);
__init[24][161].n_start = (0 as i32);
__init[24][161].n_end = (0 as i32);
__init[24][161].en_print = ((0 as i32)) != 0;
__init[24][161].m_ofst = (0 as u32);
__init[24][162].construct = Some(ipareg_construct_dummy);
__init[24][162].parse = Some(ipareg_parse_dummy);
__init[24][162].offset = (((34276 as i32)) as u32);
__init[24][162].n_ofst = (0 as u32);
__init[24][162].n_start = (0 as i32);
__init[24][162].n_end = (0 as i32);
__init[24][162].en_print = ((0 as i32)) != 0;
__init[24][162].m_ofst = (0 as u32);
__init[24][125].construct = Some(ipareg_construct_dummy);
__init[24][125].parse = Some(ipareg_parse_dummy);
__init[24][125].offset = (((34816 as i32)) as u32);
__init[24][125].n_ofst = (((4 as i32)) as u32);
__init[24][125].n_start = (0 as i32);
__init[24][125].n_end = (30 as i32);
__init[24][125].en_print = ((0 as i32)) != 0;
__init[24][125].m_ofst = (0 as u32);
__init[24][127].construct = Some(ipareg_construct_dummy);
__init[24][127].parse = Some(ipareg_parse_dummy);
__init[24][127].offset = (((36864 as i32)) as u32);
__init[24][127].n_ofst = (((4 as i32)) as u32);
__init[24][127].n_start = (0 as i32);
__init[24][127].n_end = (30 as i32);
__init[24][127].en_print = ((0 as i32)) != 0;
__init[24][127].m_ofst = (0 as u32);
__init[24][126].construct = Some(ipareg_construct_dummy);
__init[24][126].parse = Some(ipareg_parse_dummy);
__init[24][126].offset = (((37888 as i32)) as u32);
__init[24][126].n_ofst = (((4 as i32)) as u32);
__init[24][126].n_start = (0 as i32);
__init[24][126].n_end = (30 as i32);
__init[24][126].en_print = ((0 as i32)) != 0;
__init[24][126].m_ofst = (0 as u32);
__init[24][1].construct = Some(ipareg_construct_dummy);
__init[24][1].parse = Some(ipareg_parse_dummy);
__init[24][1].offset = (((49160 as i32)) as u32);
__init[24][1].n_ofst = (((4096 as i32)) as u32);
__init[24][1].n_start = (0 as i32);
__init[24][1].n_end = (0 as i32);
__init[24][1].en_print = ((0 as i32)) != 0;
__init[24][1].m_ofst = (0 as u32);
__init[24][2].construct = Some(ipareg_construct_dummy);
__init[24][2].parse = Some(ipareg_parse_dummy);
__init[24][2].offset = (((49164 as i32)) as u32);
__init[24][2].n_ofst = (((4096 as i32)) as u32);
__init[24][2].n_start = (0 as i32);
__init[24][2].n_end = (0 as i32);
__init[24][2].en_print = ((0 as i32)) != 0;
__init[24][2].m_ofst = (0 as u32);
__init[24][3].construct = Some(ipareg_construct_dummy);
__init[24][3].parse = Some(ipareg_parse_dummy);
__init[24][3].offset = (((49168 as i32)) as u32);
__init[24][3].n_ofst = (((4096 as i32)) as u32);
__init[24][3].n_start = (0 as i32);
__init[24][3].n_end = (0 as i32);
__init[24][3].en_print = ((0 as i32)) != 0;
__init[24][3].m_ofst = (0 as u32);
__init[24][121].construct = Some(ipareg_construct_dummy);
__init[24][121].parse = Some(ipareg_parse_dummy);
__init[24][121].offset = (((49176 as i32)) as u32);
__init[24][121].n_ofst = (((4096 as i32)) as u32);
__init[24][121].n_start = (0 as i32);
__init[24][121].n_end = (0 as i32);
__init[24][121].en_print = ((0 as i32)) != 0;
__init[24][121].m_ofst = (0 as u32);
__init[24][4].construct = Some(ipareg_construct_dummy);
__init[24][4].parse = Some(ipareg_parse_dummy);
__init[24][4].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][4].n_ofst = (((4096 as i32)) as u32);
__init[24][4].n_start = (0 as i32);
__init[24][4].n_end = (0 as i32);
__init[24][4].en_print = ((0 as i32)) != 0;
__init[24][4].m_ofst = (0 as u32);
__init[24][135].construct = Some(ipareg_construct_dummy);
__init[24][135].parse = Some(ipareg_parse_dummy);
__init[24][135].offset = (((49200 as i32)) as u32);
__init[24][135].n_ofst = (((4096 as i32)) as u32);
__init[24][135].n_start = (0 as i32);
__init[24][135].n_end = (0 as i32);
__init[24][135].en_print = ((0 as i32)) != 0;
__init[24][135].m_ofst = (((4 as i32)) as u32);
__init[24][5].construct = Some(ipareg_construct_dummy);
__init[24][5].parse = Some(ipareg_parse_dummy);
__init[24][5].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][5].n_ofst = (((4096 as i32)) as u32);
__init[24][5].n_start = (0 as i32);
__init[24][5].n_end = (0 as i32);
__init[24][5].en_print = ((0 as i32)) != 0;
__init[24][5].m_ofst = (0 as u32);
__init[24][137].construct = Some(ipareg_construct_dummy);
__init[24][137].parse = Some(ipareg_parse_dummy);
__init[24][137].offset = (((49232 as i32)) as u32);
__init[24][137].n_ofst = (((4096 as i32)) as u32);
__init[24][137].n_start = (0 as i32);
__init[24][137].n_end = (0 as i32);
__init[24][137].en_print = ((0 as i32)) != 0;
__init[24][137].m_ofst = (((4 as i32)) as u32);
__init[24][6].construct = Some(ipareg_construct_dummy);
__init[24][6].parse = Some(ipareg_parse_dummy);
__init[24][6].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][6].n_ofst = (((4096 as i32)) as u32);
__init[24][6].n_start = (0 as i32);
__init[24][6].n_end = (0 as i32);
__init[24][6].en_print = ((0 as i32)) != 0;
__init[24][6].m_ofst = (0 as u32);
__init[24][136].construct = Some(ipareg_construct_dummy);
__init[24][136].parse = Some(ipareg_parse_dummy);
__init[24][136].offset = (((49264 as i32)) as u32);
__init[24][136].n_ofst = (((4096 as i32)) as u32);
__init[24][136].n_start = (0 as i32);
__init[24][136].n_end = (0 as i32);
__init[24][136].en_print = ((0 as i32)) != 0;
__init[24][136].m_ofst = (((4 as i32)) as u32);
__init[24][7].construct = Some(ipareg_construct_dummy);
__init[24][7].parse = Some(ipareg_parse_dummy);
__init[24][7].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][7].n_ofst = (((4096 as i32)) as u32);
__init[24][7].n_start = (0 as i32);
__init[24][7].n_end = (0 as i32);
__init[24][7].en_print = ((0 as i32)) != 0;
__init[24][7].m_ofst = (0 as u32);
__init[24][8].construct = Some(ipareg_construct_dummy);
__init[24][8].parse = Some(ipareg_parse_dummy);
__init[24][8].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][8].n_ofst = (((4096 as i32)) as u32);
__init[24][8].n_start = (0 as i32);
__init[24][8].n_end = (0 as i32);
__init[24][8].en_print = ((0 as i32)) != 0;
__init[24][8].m_ofst = (0 as u32);
__init[24][9].construct = Some(ipareg_construct_dummy);
__init[24][9].parse = Some(ipareg_parse_dummy);
__init[24][9].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][9].n_ofst = (((4096 as i32)) as u32);
__init[24][9].n_start = (0 as i32);
__init[24][9].n_end = (0 as i32);
__init[24][9].en_print = ((0 as i32)) != 0;
__init[24][9].m_ofst = (0 as u32);
__init[24][58].construct = Some(ipareg_construct_dummy);
__init[24][58].parse = Some(ipareg_parse_dummy);
__init[24][58].offset = (((49180 as i32)) as u32);
__init[24][58].n_ofst = (((4096 as i32)) as u32);
__init[24][58].n_start = (0 as i32);
__init[24][58].n_end = (0 as i32);
__init[24][58].en_print = ((1 as i32)) != 0;
__init[24][58].m_ofst = (0 as u32);
__init[24][122].construct = Some(ipareg_construct_dummy);
__init[24][122].parse = Some(ipareg_parse_dummy);
__init[24][122].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][122].n_ofst = (0 as u32);
__init[24][122].n_start = (0 as i32);
__init[24][122].n_end = (0 as i32);
__init[24][122].en_print = ((0 as i32)) != 0;
__init[24][122].m_ofst = (0 as u32);
__init[24][123].construct = Some(ipareg_construct_dummy);
__init[24][123].parse = Some(ipareg_parse_dummy);
__init[24][123].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][123].n_ofst = (0 as u32);
__init[24][123].n_start = (0 as i32);
__init[24][123].n_end = (0 as i32);
__init[24][123].en_print = ((0 as i32)) != 0;
__init[24][123].m_ofst = (0 as u32);
__init[24][124].construct = Some(ipareg_construct_dummy);
__init[24][124].parse = Some(ipareg_parse_dummy);
__init[24][124].offset = ((((1 as i32)).wrapping_neg()) as u32);
__init[24][124].n_ofst = (0 as u32);
__init[24][124].n_start = (0 as i32);
__init[24][124].n_end = (0 as i32);
__init[24][124].en_print = ((0 as i32)) != 0;
__init[24][124].m_ofst = (0 as u32);
__init } };
}
use __globals::ipareg_name_to_str;
use __globals::ipahal_reg_objs;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipahal_get_ep_bit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipahal_get_ep_bit ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipahal_get_ep_reg_idx: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipahal_get_ep_reg_idx ; .previous");

// source line 189
unsafe extern "C" fn ipareg_construct_dummy(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    {
        { {
}
_printk(((b"\x013ipahal %s:%d No construct function for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_dummy\0".as_ptr()) as *const u8), (193 as i32), ipahal_reg_name_str(reg)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No construct function for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_dummy\0".as_ptr()) as *const u8), (193 as i32), ipahal_reg_name_str(reg));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No construct function for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_dummy\0".as_ptr()) as *const u8), (193 as i32), ipahal_reg_name_str(reg));
            }
        }
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"invalid register operation\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_reg_137();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 197
unsafe extern "C" fn ipareg_parse_dummy(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    {
        { {
}
_printk(((b"\x013ipahal %s:%d No parse function for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_parse_dummy\0".as_ptr()) as *const u8), (201 as i32), ipahal_reg_name_str(reg)) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No parse function for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_parse_dummy\0".as_ptr()) as *const u8), (201 as i32), ipahal_reg_name_str(reg));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No parse function for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_parse_dummy\0".as_ptr()) as *const u8), (201 as i32), ipahal_reg_name_str(reg));
            }
        }
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"invalid register operation\0".as_ptr()) as *const u8));
    __kabi_asm_ipam_ipahal_reg_138();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 205
unsafe extern "C" fn ipareg_construct_rx_hps_clients_depth1(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut clients: *mut ipahal_reg_rx_hps_clients = ((fields) as *mut ipahal_reg_rx_hps_clients);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((127 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((8 as i32)) as u32))) & ((((32512 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 220
unsafe extern "C" fn ipareg_construct_rx_hps_clients_depth0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut clients: *mut ipahal_reg_rx_hps_clients = ((fields) as *mut ipahal_reg_rx_hps_clients);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((127 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((8 as i32)) as u32))) & ((((32512 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) << (((16 as i32)) as u32))) & ((((8323072 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) << (((24 as i32)) as u32))) & ((((2130706432 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 243
unsafe extern "C" fn ipareg_construct_rx_hps_clients_depth0_v3_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut clients: *mut ipahal_reg_rx_hps_clients = ((fields) as *mut ipahal_reg_rx_hps_clients);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((15 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((8 as i32)) as u32))) & ((((3840 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) << (((16 as i32)) as u32))) & ((((983040 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) << (((24 as i32)) as u32))) & ((((251658240 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 266
unsafe extern "C" fn ipareg_construct_rx_hps_clients_depth0_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut clients: *mut ipahal_reg_rx_hps_clients = ((fields) as *mut ipahal_reg_rx_hps_clients);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((15 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) << (((8 as i32)) as u32))) & ((((3840 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) << (((16 as i32)) as u32))) & ((((983040 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) << (((24 as i32)) as u32))) & ((((251658240 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*((((&raw mut (*(clients)).client_minmax)) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) << (((28 as i32)) as u32))) & ((4026531840 as u32))))); *__lp = __nv; __nv };
}

// source line 293
unsafe extern "C" fn ipareg_construct_rsrg_grp_xy(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut grp: *mut ipahal_reg_rsrc_grp_xy_cfg = ((fields) as *mut ipahal_reg_rsrc_grp_xy_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(grp)).x_min) & ((((255 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).x_max) << (((8 as i32)) as u32))) & ((((65280 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).y_min) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).y_max) << (((24 as i32)) as u32))) & ((4278190080 as u32))))); *__lp = __nv; __nv };
}

// source line 313
unsafe extern "C" fn ipareg_construct_rsrg_grp_xy_v3_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut grp: *mut ipahal_reg_rsrc_grp_xy_cfg = ((fields) as *mut ipahal_reg_rsrc_grp_xy_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(grp)).x_min) & ((((63 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).x_max) << (((8 as i32)) as u32))) & ((((16128 as i32)) as u32))))); *__lp = __nv; __nv };
    if ((reg) == ((((81 as i32)) as u32))) {
        return;
    }
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).y_min) << (((16 as i32)) as u32))) & ((((4128768 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).y_max) << (((24 as i32)) as u32))) & ((((1056964608 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 338
unsafe extern "C" fn ipareg_construct_rsrg_grp_xy_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut grp: *mut ipahal_reg_rsrc_grp_xy_cfg = ((fields) as *mut ipahal_reg_rsrc_grp_xy_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(grp)).x_min) & ((((63 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).x_max) << (((8 as i32)) as u32))) & ((((16128 as i32)) as u32))))); *__lp = __nv; __nv };
    if ((((reg) == ((((78 as i32)) as u32)))) || (((reg) == ((((82 as i32)) as u32))))) {
        return;
    }
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).y_min) << (((16 as i32)) as u32))) & ((((4128768 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).y_max) << (((24 as i32)) as u32))) & ((((1056964608 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 364
unsafe extern "C" fn ipareg_construct_rsrg_grp_xy_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut grp: *mut ipahal_reg_rsrc_grp_xy_cfg = ((fields) as *mut ipahal_reg_rsrc_grp_xy_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(grp)).x_min) & ((((63 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).x_max) << (((8 as i32)) as u32))) & ((((16128 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).y_min) << (((16 as i32)) as u32))) & ((((4128768 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(grp)).y_max) << (((24 as i32)) as u32))) & ((((1056964608 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 385
unsafe extern "C" fn ipareg_construct_rsrg_grp_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut cfg: *mut ipahal_reg_rsrc_grp_cfg = ((fields) as *mut ipahal_reg_rsrc_grp_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).src_grp_index) as i32)) << (((4 as i32)) as u32))) & ((112 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(cfg)).src_grp_valid) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).dst_pipe_index) as i32)) << (((12 as i32)) as u32))) & ((1044480 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).dst_pipe_valid) as i32)) << (((8 as i32)) as u32))) & ((256 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).dst_grp_index) as i32)) << (((24 as i32)) as u32))) & ((1056964608 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).dst_grp_valid) as i32)) << (((20 as i32)) as u32))) & ((1048576 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 412
unsafe extern "C" fn ipareg_construct_rsrg_grp_cfg_ext(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut cfg: *mut ipahal_reg_rsrc_grp_cfg_ext = ((fields) as *mut ipahal_reg_rsrc_grp_cfg_ext);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).index) as i32)) << (((4 as i32)) as u32))) & ((112 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).valid) as i32)) << (((1 as i32)) as u32))) & ((0 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 426
unsafe extern "C" fn ipareg_construct_hash_cfg_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut tuple: *mut ipahal_reg_fltrt_hash_tuple = ((fields) as *mut ipahal_reg_fltrt_hash_tuple);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*(tuple)).flt).src_id) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).flt).src_ip_addr) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).flt).dst_ip_addr) as i32)) << (((2 as i32)) as u32))) & ((4 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).flt).src_port) as i32)) << (((3 as i32)) as u32))) & ((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).flt).dst_port) as i32)) << (((4 as i32)) as u32))) & ((16 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).flt).protocol) as i32)) << (((5 as i32)) as u32))) & ((32 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).flt).meta_data) as i32)) << (((6 as i32)) as u32))) & ((64 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tuple)).undefined1) << (((7 as i32)) as u32))) & ((((65408 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).rt).src_id) as i32)) << (((16 as i32)) as u32))) & ((65536 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).rt).src_ip_addr) as i32)) << (((17 as i32)) as u32))) & ((131072 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).rt).dst_ip_addr) as i32)) << (((18 as i32)) as u32))) & ((262144 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).rt).src_port) as i32)) << (((19 as i32)) as u32))) & ((524288 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).rt).dst_port) as i32)) << (((20 as i32)) as u32))) & ((1048576 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).rt).protocol) as i32)) << (((21 as i32)) as u32))) & ((2097152 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).rt).meta_data) as i32)) << (((22 as i32)) as u32))) & ((4194304 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tuple)).undefined2) << (((23 as i32)) as u32))) & ((4286578688 as u32))))); *__lp = __nv; __nv };
}

// source line 482
unsafe extern "C" fn ipareg_construct_cache_cfg_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut tuple: *mut ipahal_reg_fltrt_cache_tuple = ((fields) as *mut ipahal_reg_fltrt_cache_tuple);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((*(tuple)).tuple).src_id) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).tuple).src_ip_addr) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).tuple).dst_ip_addr) as i32)) << (((2 as i32)) as u32))) & ((4 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).tuple).src_port) as i32)) << (((3 as i32)) as u32))) & ((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).tuple).dst_port) as i32)) << (((4 as i32)) as u32))) & ((16 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).tuple).protocol) as i32)) << (((5 as i32)) as u32))) & ((32 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((((*(tuple)).tuple).meta_data) as i32)) << (((6 as i32)) as u32))) & ((64 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tuple)).undefined) << (((7 as i32)) as u32))) & ((4294967168 as u32))))); *__lp = __nv; __nv };
}

// source line 513
unsafe extern "C" fn ipareg_parse_hash_cfg_n(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut tuple: *mut ipahal_reg_fltrt_hash_tuple = ((fields) as *mut ipahal_reg_fltrt_hash_tuple);
    ((*(tuple)).flt).src_id = (((val) & ((((1 as i32)) as u32)))) != 0;
    ((*(tuple)).flt).src_ip_addr = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    ((*(tuple)).flt).dst_ip_addr = (((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) != 0;
    ((*(tuple)).flt).src_port = (((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))) != 0;
    ((*(tuple)).flt).dst_port = (((((val) & ((((16 as i32)) as u32)))) >> (((4 as i32)) as u32))) != 0;
    ((*(tuple)).flt).protocol = (((((val) & ((((32 as i32)) as u32)))) >> (((5 as i32)) as u32))) != 0;
    ((*(tuple)).flt).meta_data = (((((val) & ((((64 as i32)) as u32)))) >> (((6 as i32)) as u32))) != 0;
    (*(tuple)).undefined1 = ((((val) & ((((65408 as i32)) as u32)))) >> (((7 as i32)) as u32));
    ((*(tuple)).rt).src_id = (((((val) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) != 0;
    ((*(tuple)).rt).src_ip_addr = (((((val) & ((((131072 as i32)) as u32)))) >> (((17 as i32)) as u32))) != 0;
    ((*(tuple)).rt).dst_ip_addr = (((((val) & ((((262144 as i32)) as u32)))) >> (((18 as i32)) as u32))) != 0;
    ((*(tuple)).rt).src_port = (((((val) & ((((524288 as i32)) as u32)))) >> (((19 as i32)) as u32))) != 0;
    ((*(tuple)).rt).dst_port = (((((val) & ((((1048576 as i32)) as u32)))) >> (((20 as i32)) as u32))) != 0;
    ((*(tuple)).rt).protocol = (((((val) & ((((2097152 as i32)) as u32)))) >> (((21 as i32)) as u32))) != 0;
    ((*(tuple)).rt).meta_data = (((((val) & ((((4194304 as i32)) as u32)))) >> (((22 as i32)) as u32))) != 0;
    (*(tuple)).undefined2 = ((((val) & ((4286578688 as u32)))) >> (((23 as i32)) as u32));
}

// source line 585
unsafe extern "C" fn ipareg_parse_cache_cfg_n(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut tuple: *mut ipahal_reg_fltrt_cache_tuple = ((fields) as *mut ipahal_reg_fltrt_cache_tuple);
    ((*(tuple)).tuple).src_id = (((val) & ((((1 as i32)) as u32)))) != 0;
    ((*(tuple)).tuple).src_ip_addr = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    ((*(tuple)).tuple).dst_ip_addr = (((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) != 0;
    ((*(tuple)).tuple).src_port = (((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))) != 0;
    ((*(tuple)).tuple).dst_port = (((((val) & ((((16 as i32)) as u32)))) >> (((4 as i32)) as u32))) != 0;
    ((*(tuple)).tuple).protocol = (((((val) & ((((32 as i32)) as u32)))) >> (((5 as i32)) as u32))) != 0;
    ((*(tuple)).tuple).meta_data = (((((val) & ((((64 as i32)) as u32)))) >> (((6 as i32)) as u32))) != 0;
    (*(tuple)).undefined = ((((val) & ((4294967168 as u32)))) >> (((7 as i32)) as u32));
}

// source line 625
unsafe extern "C" fn ipareg_construct_endp_status_n_common(mut ep_status: *const ipahal_reg_ep_cfg_status, mut val: *mut u32) {
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(ep_status)).status_en) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_status)).status_ep) as i32)) << (((1 as i32)) as u32))) & ((62 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 637
unsafe extern "C" fn ipareg_construct_endp_status_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_status: *const ipahal_reg_ep_cfg_status = ((fields) as *const ipahal_reg_ep_cfg_status);
    ipareg_construct_endp_status_n_common(ep_status, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_status)).status_location) as i32)) << (((8 as i32)) as u32))) & ((256 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 650
unsafe extern "C" fn ipareg_construct_endp_status_n_v4_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_status: *mut ipahal_reg_ep_cfg_status = ((fields) as *mut ipahal_reg_ep_cfg_status);
    ipareg_construct_endp_status_n_common(((ep_status) as *const ipahal_reg_ep_cfg_status), val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_status)).status_location) as i32)) << (((8 as i32)) as u32))) & ((256 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_status)).status_pkt_suppress) as i32)) << (((9 as i32)) as u32))) & ((512 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 667
unsafe extern "C" fn ipareg_construct_endp_status_n_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_status: *mut ipahal_reg_ep_cfg_status = ((fields) as *mut ipahal_reg_ep_cfg_status);
    ipareg_construct_endp_status_n_common(((ep_status) as *const ipahal_reg_ep_cfg_status), val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_status)).status_pkt_suppress) as i32)) << (((9 as i32)) as u32))) & ((512 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 680
unsafe extern "C" fn ipareg_construct_endp_status_n_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_status: *mut ipahal_reg_ep_cfg_status = ((fields) as *mut ipahal_reg_ep_cfg_status);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(ep_status)).status_en) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_status)).status_ep) as i32)) << (((1 as i32)) as u32))) & ((510 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_status)).status_pkt_suppress) as i32)) << (((9 as i32)) as u32))) & ((512 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 699
unsafe extern "C" fn ipareg_construct_clkon_cfg_common(mut clkon_cfg: *const ipahal_reg_clkon_cfg, mut val: *mut u32) {
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_global_2x_clk))))) as i32)) << (((29 as i32)) as u32))) & ((536870912 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_global))))) as i32)) << (((28 as i32)) as u32))) & ((268435456 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_gsi_if))))) as i32)) << (((27 as i32)) as u32))) & ((134217728 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_weight_arb))))) as i32)) << (((26 as i32)) as u32))) & ((67108864 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_qmb))))) as i32)) << (((25 as i32)) as u32))) & ((33554432 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_ram_slaveway))))) as i32)) << (((24 as i32)) as u32))) & ((16777216 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_aggr_wrapper))))) as i32)) << (((23 as i32)) as u32))) & ((8388608 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_qsb2axi_cmdq_l))))) as i32)) << (((22 as i32)) as u32))) & ((4194304 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_fnr))))) as i32)) << (((21 as i32)) as u32))) & ((2097152 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_tx_1))))) as i32)) << (((20 as i32)) as u32))) & ((1048576 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_tx_0))))) as i32)) << (((19 as i32)) as u32))) & ((524288 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_ntf_tx_cmdqs))))) as i32)) << (((18 as i32)) as u32))) & ((262144 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_h_dcph))))) as i32)) << (((16 as i32)) as u32))) & ((65536 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_d_dcph))))) as i32)) << (((15 as i32)) as u32))) & ((32768 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_ack_mngr))))) as i32)) << (((14 as i32)) as u32))) & ((16384 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_ctx_handler))))) as i32)) << (((13 as i32)) as u32))) & ((8192 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_rsrc_mngr))))) as i32)) << (((12 as i32)) as u32))) & ((4096 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_dps_tx_cmdqs))))) as i32)) << (((11 as i32)) as u32))) & ((2048 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_hps_dps_cmdqs))))) as i32)) << (((10 as i32)) as u32))) & ((1024 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_rx_hps_cmdqs))))) as i32)) << (((9 as i32)) as u32))) & ((512 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_dps))))) as i32)) << (((8 as i32)) as u32))) & ((256 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_hps))))) as i32)) << (((7 as i32)) as u32))) & ((128 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_ftch_dps))))) as i32)) << (((6 as i32)) as u32))) & ((64 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_ftch_hps))))) as i32)) << (((5 as i32)) as u32))) & ((32 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_ram_arb))))) as i32)) << (((4 as i32)) as u32))) & ((16 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_misc))))) as i32)) << (((3 as i32)) as u32))) & ((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_tx_wrapper))))) as i32)) << (((2 as i32)) as u32))) & ((4 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_proc))))) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!((*(clkon_cfg)).open_rx))))) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 819
unsafe extern "C" fn ipareg_construct_clkon_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut clkon_cfg: *mut ipahal_reg_clkon_cfg = ((fields) as *mut ipahal_reg_clkon_cfg);
    ipareg_construct_clkon_cfg_common(((clkon_cfg) as *const ipahal_reg_clkon_cfg), val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_dcmp))))) as i32)) << (((17 as i32)) as u32))) & ((131072 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 832
unsafe extern "C" fn ipareg_construct_clkon_cfg_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut clkon_cfg: *mut ipahal_reg_clkon_cfg = ((fields) as *mut ipahal_reg_clkon_cfg);
    ipareg_construct_clkon_cfg_common(((clkon_cfg) as *const ipahal_reg_clkon_cfg), val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(clkon_cfg)).open_dpl_fifo))))) as i32)) << (((30 as i32)) as u32))) & ((1073741824 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 845
unsafe extern "C" fn ipareg_parse_clkon_cfg_common(mut clkon_cfg: *mut ipahal_reg_clkon_cfg, mut val: u32) {
    memset(((clkon_cfg) as *mut core::ffi::c_void), (0 as i32), (31u64));
    (*(clkon_cfg)).open_global_2x_clk = (((((val) & ((((536870912 as i32)) as u32)))) >> (((29 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_global = (((((val) & ((((268435456 as i32)) as u32)))) >> (((28 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_gsi_if = (((((val) & ((((134217728 as i32)) as u32)))) >> (((27 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_weight_arb = (((((val) & ((((67108864 as i32)) as u32)))) >> (((26 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_qmb = (((((val) & ((((33554432 as i32)) as u32)))) >> (((25 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_ram_slaveway = (((((val) & ((((16777216 as i32)) as u32)))) >> (((24 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_aggr_wrapper = (((((val) & ((((8388608 as i32)) as u32)))) >> (((23 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_qsb2axi_cmdq_l = (((((val) & ((((4194304 as i32)) as u32)))) >> (((22 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_fnr = (((((val) & ((((2097152 as i32)) as u32)))) >> (((21 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_tx_1 = (((((val) & ((((1048576 as i32)) as u32)))) >> (((20 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_tx_0 = (((((val) & ((((524288 as i32)) as u32)))) >> (((19 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_ntf_tx_cmdqs = (((((val) & ((((262144 as i32)) as u32)))) >> (((18 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_h_dcph = (((((val) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_d_dcph = (((((val) & ((((32768 as i32)) as u32)))) >> (((15 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_ack_mngr = (((((val) & ((((16384 as i32)) as u32)))) >> (((14 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_ctx_handler = (((((val) & ((((8192 as i32)) as u32)))) >> (((13 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_rsrc_mngr = (((((val) & ((((4096 as i32)) as u32)))) >> (((12 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_dps_tx_cmdqs = (((((val) & ((((2048 as i32)) as u32)))) >> (((11 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_hps_dps_cmdqs = (((((val) & ((((1024 as i32)) as u32)))) >> (((10 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_rx_hps_cmdqs = (((((val) & ((((512 as i32)) as u32)))) >> (((9 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_dps = (((((val) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_hps = (((((val) & ((((128 as i32)) as u32)))) >> (((7 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_ftch_dps = (((((val) & ((((64 as i32)) as u32)))) >> (((6 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_ftch_hps = (((((val) & ((((32 as i32)) as u32)))) >> (((5 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_ram_arb = (((((val) & ((((16 as i32)) as u32)))) >> (((4 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_misc = (((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_tx_wrapper = (((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_proc = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    (*(clkon_cfg)).open_rx = (((val) & ((((1 as i32)) as u32)))) != 0;
}

// source line 967
unsafe extern "C" fn ipareg_parse_clkon_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut clkon_cfg: *mut ipahal_reg_clkon_cfg = ((fields) as *mut ipahal_reg_clkon_cfg);
    ipareg_parse_clkon_cfg_common(clkon_cfg, val);
    (*(clkon_cfg)).open_dcmp = (((((val) & ((((131072 as i32)) as u32)))) >> (((17 as i32)) as u32))) != 0;
}

// source line 980
unsafe extern "C" fn ipareg_parse_clkon_cfg_v4_5(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut clkon_cfg: *mut ipahal_reg_clkon_cfg = ((fields) as *mut ipahal_reg_clkon_cfg);
    ipareg_parse_clkon_cfg_common(clkon_cfg, val);
    (*(clkon_cfg)).open_dpl_fifo = (((((val) & ((((1073741824 as i32)) as u32)))) >> (((30 as i32)) as u32))) != 0;
}

// source line 993
unsafe extern "C" fn ipareg_construct_qtime_timestamp_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ts_cfg: *const ipahal_reg_qtime_timestamp_cfg = ((fields) as *const ipahal_reg_qtime_timestamp_cfg);
    if (((!((*(ts_cfg)).dpl_timestamp_sel))) && (((*(ts_cfg)).dpl_timestamp_lsb) != 0)) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d non zero DPL shift while legacy mode\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_qtime_timestamp_cfg\0".as_ptr()) as *const u8), (1001 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d non zero DPL shift while legacy mode\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_qtime_timestamp_cfg\0".as_ptr()) as *const u8), (1001 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d non zero DPL shift while legacy mode\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_qtime_timestamp_cfg\0".as_ptr()) as *const u8), (1001 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_139();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ts_cfg)).dpl_timestamp_lsb) & ((((31 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((if ((((*(ts_cfg)).dpl_timestamp_sel) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) << (((7 as i32)) as u32))) & ((128 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ts_cfg)).tag_timestamp_lsb) << (((8 as i32)) as u32))) & ((((7936 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ts_cfg)).nat_timestamp_lsb) << (((16 as i32)) as u32))) & ((((2031616 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1023
unsafe extern "C" fn ipareg_construct_qtime_timestamp_cfg_v5_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ts_cfg: *const ipahal_reg_qtime_timestamp_cfg = ((fields) as *const ipahal_reg_qtime_timestamp_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ts_cfg)).tag_timestamp_lsb) << (((8 as i32)) as u32))) & ((((7936 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ts_cfg)).nat_timestamp_lsb) << (((16 as i32)) as u32))) & ((((2031616 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1039
unsafe extern "C" fn ipareg_timers_pulse_gran_code(mut gran: u32) -> u8 {
    match ((gran) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u8);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u8);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u8);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u8);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u8);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u8);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid granularity %d\n\0".as_ptr()) as *const u8), ((b"ipareg_timers_pulse_gran_code\0".as_ptr()) as *const u8), (1052 as i32), gran) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid granularity %d\n\0".as_ptr()) as *const u8), ((b"ipareg_timers_pulse_gran_code\0".as_ptr()) as *const u8), (1052 as i32), gran);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid granularity %d\n\0".as_ptr()) as *const u8), ((b"ipareg_timers_pulse_gran_code\0".as_ptr()) as *const u8), (1052 as i32), gran);
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    return (((3 as i32)) as u8);
}

// source line 1060
unsafe extern "C" fn ipareg_timers_pulse_gran_decode(mut code: u8) -> u32 {
    match ((((code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid coded granularity %d\n\0".as_ptr()) as *const u8), ((b"ipareg_timers_pulse_gran_decode\0".as_ptr()) as *const u8), (1072 as i32), ((code) as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid coded granularity %d\n\0".as_ptr()) as *const u8), ((b"ipareg_timers_pulse_gran_decode\0".as_ptr()) as *const u8), (1072 as i32), ((code) as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid coded granularity %d\n\0".as_ptr()) as *const u8), ((b"ipareg_timers_pulse_gran_decode\0".as_ptr()) as *const u8), (1072 as i32), ((code) as i32));
                    }
                }
            }
            break '__kf_sw_1;
        },
    }
    return (((3 as i32)) as u32);
}

// source line 1079
unsafe extern "C" fn ipareg_construct_timers_pulse_gran_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut gran_cfg: *const ipahal_reg_timers_pulse_gran_cfg = ((fields) as *const ipahal_reg_timers_pulse_gran_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((ipareg_timers_pulse_gran_code((*(gran_cfg)).gran_0)) as i32)) & ((7 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((ipareg_timers_pulse_gran_code((*(gran_cfg)).gran_1)) as i32)) << (((3 as i32)) as u32))) & ((56 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((ipareg_timers_pulse_gran_code((*(gran_cfg)).gran_2)) as i32)) << (((6 as i32)) as u32))) & ((448 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 1101
unsafe extern "C" fn ipareg_construct_timers_pulse_gran_cfg_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut gran_cfg: *const ipahal_reg_timers_pulse_gran_cfg = ((fields) as *const ipahal_reg_timers_pulse_gran_cfg);
    ipareg_construct_timers_pulse_gran_cfg(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((ipareg_timers_pulse_gran_code((*(gran_cfg)).gran_3)) as i32)) << (((9 as i32)) as u32))) & ((3584 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 1115
unsafe extern "C" fn ipareg_parse_timers_pulse_gran_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut code: u8 = 0 as u8;
    let mut gran_cfg: *mut ipahal_reg_timers_pulse_gran_cfg = ((fields) as *mut ipahal_reg_timers_pulse_gran_cfg);
    code = ((((val) & ((((7 as i32)) as u32)))) as u8);
    (*(gran_cfg)).gran_0 = ipareg_timers_pulse_gran_decode(code);
    code = ((((((val) & ((((56 as i32)) as u32)))) >> (((3 as i32)) as u32))) as u8);
    (*(gran_cfg)).gran_1 = ipareg_timers_pulse_gran_decode(code);
    code = ((((((val) & ((((448 as i32)) as u32)))) >> (((6 as i32)) as u32))) as u8);
    (*(gran_cfg)).gran_2 = ipareg_timers_pulse_gran_decode(code);
}

// source line 1138
unsafe extern "C" fn ipareg_parse_timers_pulse_gran_cfg_v5_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut code: u8 = 0 as u8;
    let mut gran_cfg: *mut ipahal_reg_timers_pulse_gran_cfg = ((fields) as *mut ipahal_reg_timers_pulse_gran_cfg);
    ipareg_parse_timers_pulse_gran_cfg(reg, fields, val);
    code = ((((((val) & ((((3584 as i32)) as u32)))) >> (((9 as i32)) as u32))) as u8);
    (*(gran_cfg)).gran_3 = ipareg_timers_pulse_gran_decode(code);
}

// source line 1153
unsafe extern "C" fn ipareg_construct_timers_xo_clk_div_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut div_cfg: *const ipahal_reg_timers_xo_clk_div_cfg = ((fields) as *const ipahal_reg_timers_xo_clk_div_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((if ((((*(div_cfg)).enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) << (((31 as i32)) as u32))) as u32)) & ((2147483648 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(div_cfg)).value) & ((((511 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1170
unsafe extern "C" fn ipareg_parse_timers_xo_clk_div_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut div_cfg: *mut ipahal_reg_timers_xo_clk_div_cfg = ((fields) as *mut ipahal_reg_timers_xo_clk_div_cfg);
    (*(div_cfg)).enable = (((((val) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) != 0;
    (*(div_cfg)).value = ((val) & ((((511 as i32)) as u32)));
}

// source line 1187
unsafe extern "C" fn ipareg_construct_comp_cfg_comon(mut comp_cfg: *const ipahal_reg_comp_cfg, mut val: *mut u32) {
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).ipa_qmb_select_by_address_global_en))))) as i32)) << (((16 as i32)) as u32))) & ((65536 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gsi_multi_axi_masters_dis))))) as i32)) << (((15 as i32)) as u32))) & ((32768 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gsi_snoc_cnoc_loop_protection_disable))))) as i32)) << (((14 as i32)) as u32))) & ((16384 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_0_snoc_cnoc_loop_protection_disable))))) as i32)) << (((13 as i32)) as u32))) & ((8192 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_1_multi_inorder_wr_dis))))) as i32)) << (((12 as i32)) as u32))) & ((4096 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_0_multi_inorder_wr_dis))))) as i32)) << (((11 as i32)) as u32))) & ((2048 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_1_multi_inorder_rd_dis))))) as i32)) << (((10 as i32)) as u32))) & ((1024 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_0_multi_inorder_rd_dis))))) as i32)) << (((9 as i32)) as u32))) & ((512 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gsi_multi_inorder_wr_dis))))) as i32)) << (((8 as i32)) as u32))) & ((256 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gsi_multi_inorder_rd_dis))))) as i32)) << (((7 as i32)) as u32))) & ((128 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).ipa_qmb_select_by_address_prod_en))))) as i32)) << (((6 as i32)) as u32))) & ((64 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).ipa_qmb_select_by_address_cons_en))))) as i32)) << (((5 as i32)) as u32))) & ((32 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_1_snoc_bypass_dis))))) as i32)) << (((3 as i32)) as u32))) & ((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_0_snoc_bypass_dis))))) as i32)) << (((2 as i32)) as u32))) & ((4 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gsi_snoc_bypass_dis))))) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 1267
unsafe extern "C" fn ipareg_construct_comp_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut comp_cfg: *mut ipahal_reg_comp_cfg = ((fields) as *mut ipahal_reg_comp_cfg);
    ipareg_construct_comp_cfg_comon(((comp_cfg) as *const ipahal_reg_comp_cfg), val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(comp_cfg)).ipa_atomic_fetcher_arb_lock_dis) as i32)) << (((17 as i32)) as u32))) & ((1966080 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!((*(comp_cfg)).enable))))) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).ipa_dcmp_fast_clk_en))))) as i32)) << (((4 as i32)) as u32))) & ((16 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 1291
unsafe extern "C" fn ipareg_construct_comp_cfg_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut comp_cfg: *mut ipahal_reg_comp_cfg = ((fields) as *mut ipahal_reg_comp_cfg);
    ipareg_construct_comp_cfg_comon(((comp_cfg) as *const ipahal_reg_comp_cfg), val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(comp_cfg)).ipa_atomic_fetcher_arb_lock_dis) as i32)) << (((17 as i32)) as u32))) & ((1966080 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).ipa_full_flush_wait_rsc_closure_en))))) as i32)) << (((21 as i32)) as u32))) & ((2097152 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 1310
unsafe extern "C" fn ipareg_construct_comp_cfg_v4_9(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut comp_cfg: *mut ipahal_reg_comp_cfg = ((fields) as *mut ipahal_reg_comp_cfg);
    ipareg_construct_comp_cfg_comon(((comp_cfg) as *const ipahal_reg_comp_cfg), val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_0_dynamic_asize))))) as i32)) << (((31 as i32)) as u32))) as u32)) & ((2147483648 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_1_dynamic_asize))))) as i32)) << (((30 as i32)) as u32))) & ((1073741824 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(comp_cfg)).ipa_atomic_fetcher_arb_lock_dis) != 0))))) as i32)) << (((22 as i32)) as u32))) & ((29360128 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gsi_if_out_of_buf_stop_reset_mask_enable))))) as i32)) << (((21 as i32)) as u32))) & ((2097152 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).genqmb_aooowr))))) as i32)) << (((20 as i32)) as u32))) & ((1048576 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).qmb_ram_rd_cache_disable))))) as i32)) << (((19 as i32)) as u32))) & ((524288 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).ipa_full_flush_wait_rsc_closure_en))))) as i32)) << (((17 as i32)) as u32))) & ((131072 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!((*(comp_cfg)).ram_arb_priority_client_samp_fix_disable))))) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 1361
unsafe extern "C" fn ipareg_construct_comp_cfg_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut comp_cfg: *mut ipahal_reg_comp_cfg = ((fields) as *mut ipahal_reg_comp_cfg);
    ipareg_construct_comp_cfg_comon(((comp_cfg) as *const ipahal_reg_comp_cfg), val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_0_dynamic_asize))))) as i32)) << (((31 as i32)) as u32))) as u32)) & ((2147483648 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gen_qmb_1_dynamic_asize))))) as i32)) << (((30 as i32)) as u32))) & ((1073741824 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!(((*(comp_cfg)).ipa_atomic_fetcher_arb_lock_dis) != 0))))) as i32)) << (((22 as i32)) as u32))) & ((264241152 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).gsi_if_out_of_buf_stop_reset_mask_enable))))) as i32)) << (((21 as i32)) as u32))) & ((2097152 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).genqmb_aooowr))))) as i32)) << (((20 as i32)) as u32))) & ((1048576 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).qmb_ram_rd_cache_disable))))) as i32)) << (((19 as i32)) as u32))) & ((524288 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((!((!((*(comp_cfg)).ipa_full_flush_wait_rsc_closure_en))))) as i32)) << (((17 as i32)) as u32))) & ((131072 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((!((!((*(comp_cfg)).ram_arb_priority_client_samp_fix_disable))))) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 1410
unsafe extern "C" fn ipareg_parse_comp_cfg_common(mut comp_cfg: *mut ipahal_reg_comp_cfg, mut val: u32) {
    memset(((comp_cfg) as *mut core::ffi::c_void), (0 as i32), (25u64));
    (*(comp_cfg)).ipa_qmb_select_by_address_global_en = (((((val) & ((((65536 as i32)) as u32)))) >> (((16 as i32)) as u32))) != 0;
    (*(comp_cfg)).gsi_multi_axi_masters_dis = (((((val) & ((((32768 as i32)) as u32)))) >> (((15 as i32)) as u32))) != 0;
    (*(comp_cfg)).gsi_snoc_cnoc_loop_protection_disable = (((((val) & ((((16384 as i32)) as u32)))) >> (((14 as i32)) as u32))) != 0;
    (*(comp_cfg)).gen_qmb_0_snoc_cnoc_loop_protection_disable = (((((val) & ((((8192 as i32)) as u32)))) >> (((13 as i32)) as u32))) != 0;
    (*(comp_cfg)).gen_qmb_1_multi_inorder_wr_dis = (((((val) & ((((4096 as i32)) as u32)))) >> (((12 as i32)) as u32))) != 0;
    (*(comp_cfg)).gen_qmb_0_multi_inorder_wr_dis = (((((val) & ((((2048 as i32)) as u32)))) >> (((11 as i32)) as u32))) != 0;
    (*(comp_cfg)).gen_qmb_1_multi_inorder_rd_dis = (((((val) & ((((1024 as i32)) as u32)))) >> (((10 as i32)) as u32))) != 0;
    (*(comp_cfg)).gen_qmb_0_multi_inorder_rd_dis = (((((val) & ((((512 as i32)) as u32)))) >> (((9 as i32)) as u32))) != 0;
    (*(comp_cfg)).gsi_multi_inorder_wr_dis = (((((val) & ((((256 as i32)) as u32)))) >> (((8 as i32)) as u32))) != 0;
    (*(comp_cfg)).gsi_multi_inorder_rd_dis = (((((val) & ((((128 as i32)) as u32)))) >> (((7 as i32)) as u32))) != 0;
    (*(comp_cfg)).ipa_qmb_select_by_address_prod_en = (((((val) & ((((64 as i32)) as u32)))) >> (((6 as i32)) as u32))) != 0;
    (*(comp_cfg)).ipa_qmb_select_by_address_cons_en = (((((val) & ((((32 as i32)) as u32)))) >> (((5 as i32)) as u32))) != 0;
    (*(comp_cfg)).gen_qmb_1_snoc_bypass_dis = (((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))) != 0;
    (*(comp_cfg)).gen_qmb_0_snoc_bypass_dis = (((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) != 0;
    (*(comp_cfg)).gsi_snoc_bypass_dis = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
}

// source line 1492
unsafe extern "C" fn ipareg_parse_comp_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut comp_cfg: *mut ipahal_reg_comp_cfg = ((fields) as *mut ipahal_reg_comp_cfg);
    ipareg_parse_comp_cfg_common(comp_cfg, val);
    (*(comp_cfg)).ipa_atomic_fetcher_arb_lock_dis = ((((((val) & ((((1966080 as i32)) as u32)))) >> (((17 as i32)) as u32))) as u8);
    (*(comp_cfg)).enable = (((val) & ((((1 as i32)) as u32)))) != 0;
    (*(comp_cfg)).ipa_dcmp_fast_clk_en = (((((val) & ((((16 as i32)) as u32)))) >> (((4 as i32)) as u32))) != 0;
}

// source line 1516
unsafe extern "C" fn ipareg_parse_comp_cfg_v4_5(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut comp_cfg: *mut ipahal_reg_comp_cfg = ((fields) as *mut ipahal_reg_comp_cfg);
    ipareg_parse_comp_cfg_common(comp_cfg, val);
    (*(comp_cfg)).ipa_atomic_fetcher_arb_lock_dis = ((((((val) & ((((1966080 as i32)) as u32)))) >> (((17 as i32)) as u32))) as u8);
    (*(comp_cfg)).ipa_full_flush_wait_rsc_closure_en = (((((val) & ((((2097152 as i32)) as u32)))) >> (((21 as i32)) as u32))) != 0;
}

// source line 1535
unsafe extern "C" fn ipareg_parse_comp_cfg_v4_9(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut comp_cfg: *mut ipahal_reg_comp_cfg = ((fields) as *mut ipahal_reg_comp_cfg);
    ipareg_parse_comp_cfg_common(comp_cfg, val);
    (*(comp_cfg)).gen_qmb_0_dynamic_asize = (((((val) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) != 0;
    (*(comp_cfg)).gen_qmb_1_dynamic_asize = (((((val) & ((((1073741824 as i32)) as u32)))) >> (((30 as i32)) as u32))) != 0;
    (*(comp_cfg)).ipa_atomic_fetcher_arb_lock_dis = ((((((val) & ((((29360128 as i32)) as u32)))) >> (((22 as i32)) as u32))) as u8);
    (*(comp_cfg)).gsi_if_out_of_buf_stop_reset_mask_enable = (((((val) & ((((2097152 as i32)) as u32)))) >> (((21 as i32)) as u32))) != 0;
    (*(comp_cfg)).genqmb_aooowr = (((((val) & ((((1048576 as i32)) as u32)))) >> (((20 as i32)) as u32))) != 0;
    (*(comp_cfg)).qmb_ram_rd_cache_disable = (((((val) & ((((524288 as i32)) as u32)))) >> (((19 as i32)) as u32))) != 0;
    (*(comp_cfg)).ipa_full_flush_wait_rsc_closure_en = (((((val) & ((((131072 as i32)) as u32)))) >> (((17 as i32)) as u32))) != 0;
    (*(comp_cfg)).ram_arb_priority_client_samp_fix_disable = (((val) & ((((1 as i32)) as u32)))) != 0;
}

// source line 1585
unsafe extern "C" fn ipareg_parse_comp_cfg_v5_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut comp_cfg: *mut ipahal_reg_comp_cfg = ((fields) as *mut ipahal_reg_comp_cfg);
    ipareg_parse_comp_cfg_common(comp_cfg, val);
    (*(comp_cfg)).gen_qmb_0_dynamic_asize = (((((val) & ((2147483648 as u32)))) >> (((31 as i32)) as u32))) != 0;
    (*(comp_cfg)).gen_qmb_1_dynamic_asize = (((((val) & ((((1073741824 as i32)) as u32)))) >> (((30 as i32)) as u32))) != 0;
    (*(comp_cfg)).ipa_atomic_fetcher_arb_lock_dis = ((((((val) & ((((264241152 as i32)) as u32)))) >> (((22 as i32)) as u32))) as u8);
    (*(comp_cfg)).gsi_if_out_of_buf_stop_reset_mask_enable = (((((val) & ((((2097152 as i32)) as u32)))) >> (((21 as i32)) as u32))) != 0;
    (*(comp_cfg)).genqmb_aooowr = (((((val) & ((((1048576 as i32)) as u32)))) >> (((20 as i32)) as u32))) != 0;
    (*(comp_cfg)).qmb_ram_rd_cache_disable = (((((val) & ((((524288 as i32)) as u32)))) >> (((19 as i32)) as u32))) != 0;
    (*(comp_cfg)).ipa_full_flush_wait_rsc_closure_en = (((((val) & ((((131072 as i32)) as u32)))) >> (((17 as i32)) as u32))) != 0;
    (*(comp_cfg)).ram_arb_priority_client_samp_fix_disable = (((val) & ((((1 as i32)) as u32)))) != 0;
}

// source line 1635
unsafe extern "C" fn ipareg_parse_state_tx_wrapper_v4_5(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut tx: *mut ipahal_reg_tx_wrapper = ((fields) as *mut ipahal_reg_tx_wrapper);
    (*(tx)).tx0_idle = (((val) & ((((1 as i32)) as u32)))) != 0;
    (*(tx)).tx1_idle = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    (*(tx)).ipa_prod_ackmngr_db_empty = (((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) != 0;
    (*(tx)).ipa_prod_ackmngr_state_idle = (((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))) != 0;
    (*(tx)).ipa_prod_prod_bresp_empty = (((((val) & ((((16 as i32)) as u32)))) >> (((4 as i32)) as u32))) != 0;
    (*(tx)).ipa_prod_prod_bresp_toggle_idle = (((((val) & ((((16 as i32)) as u32)))) >> (((4 as i32)) as u32))) != 0;
    (*(tx)).ipa_mbim_pkt_fms_idle = (((((val) & ((((64 as i32)) as u32)))) >> (((6 as i32)) as u32))) != 0;
    (*(tx)).mbim_direct_dma = ((((((val) & ((((384 as i32)) as u32)))) >> (((7 as i32)) as u32))) as u8);
    (*(tx)).trnseq_force_valid = (((((val) & ((((512 as i32)) as u32)))) >> (((9 as i32)) as u32))) != 0;
    (*(tx)).pkt_drop_cnt_idle = (((((val) & ((((1024 as i32)) as u32)))) >> (((10 as i32)) as u32))) != 0;
    (*(tx)).nlo_direct_dma = ((((((val) & ((((6144 as i32)) as u32)))) >> (((11 as i32)) as u32))) as u8);
    (*(tx)).coal_direct_dma = ((((((val) & ((((24576 as i32)) as u32)))) >> (((13 as i32)) as u32))) as u8);
    (*(tx)).coal_slave_idle = (((((val) & ((((32768 as i32)) as u32)))) >> (((15 as i32)) as u32))) != 0;
    (*(tx)).coal_slave_ctx_idle = (((((val) & ((((1048576 as i32)) as u32)))) >> (((16 as i32)) as u32))) != 0;
    (*(tx)).coal_slave_open_frame = ((((((val) & ((4026531840 as u32)))) >> (((31 as i32)) as u32))) as u8);
}

// source line 1702
unsafe extern "C" fn ipareg_parse_state_tx_wrapper_v4_7(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut tx: *mut ipahal_reg_tx_wrapper = ((fields) as *mut ipahal_reg_tx_wrapper);
    (*(tx)).tx0_idle = (((val) & ((((1 as i32)) as u32)))) != 0;
    (*(tx)).tx1_idle = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    (*(tx)).ipa_prod_ackmngr_db_empty = (((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) != 0;
    (*(tx)).ipa_prod_ackmngr_state_idle = (((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))) != 0;
    (*(tx)).ipa_prod_prod_bresp_empty = (((((val) & ((((16 as i32)) as u32)))) >> (((4 as i32)) as u32))) != 0;
    (*(tx)).coal_slave_idle = (((((val) & ((((262144 as i32)) as u32)))) >> (((18 as i32)) as u32))) != 0;
    (*(tx)).coal_slave_ctx_idle = (((((val) & ((((524288 as i32)) as u32)))) >> (((19 as i32)) as u32))) != 0;
    (*(tx)).coal_slave_open_frame = ((((((val) & ((4026531840 as u32)))) >> (((28 as i32)) as u32))) as u8);
}

// source line 1741
unsafe extern "C" fn ipareg_construct_qcncm(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut qcncm: *mut ipahal_reg_qcncm = ((fields) as *mut ipahal_reg_qcncm);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((*(qcncm)).mode_en) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(qcncm)).mode_val) << (((4 as i32)) as u32))) & ((((268435440 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(qcncm)).undefined) & ((((268435440 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1757
unsafe extern "C" fn ipareg_parse_qcncm(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut qcncm: *mut ipahal_reg_qcncm = ((fields) as *mut ipahal_reg_qcncm);
    memset(((qcncm) as *mut core::ffi::c_void), (0 as i32), (12u64));
    (*(qcncm)).mode_en = (((val) & ((((1 as i32)) as u32)))) != 0;
    (*(qcncm)).mode_val = ((((val) & ((((268435440 as i32)) as u32)))) >> (((4 as i32)) as u32));
    (*(qcncm)).undefined = ((val) & ((((14 as i32)) as u32)));
    { let __lp = ((&raw mut (*(qcncm)).undefined)) as *mut u32; let __old = *__lp; let __nv = (__old | (((val) & ((4026531840 as u32))))); *__lp = __nv; __nv };
}

// source line 1776
unsafe extern "C" fn ipareg_construct_single_ndp_mode(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut mode: *mut ipahal_reg_single_ndp_mode = ((fields) as *mut ipahal_reg_single_ndp_mode);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((*(mode)).single_ndp_en) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(mode)).undefined) << (((1 as i32)) as u32))) & ((4294967294 as u32))))); *__lp = __nv; __nv };
}

// source line 1791
unsafe extern "C" fn ipareg_parse_single_ndp_mode(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut mode: *mut ipahal_reg_single_ndp_mode = ((fields) as *mut ipahal_reg_single_ndp_mode);
    memset(((mode) as *mut core::ffi::c_void), (0 as i32), (8u64));
    (*(mode)).single_ndp_en = (((val) & ((((1 as i32)) as u32)))) != 0;
    (*(mode)).undefined = ((((val) & ((4294967294 as u32)))) >> (((1 as i32)) as u32));
}

// source line 1806
unsafe extern "C" fn ipareg_construct_debug_cnt_ctrl_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut dbg_cnt_ctrl: *mut ipahal_reg_debug_cnt_ctrl = ((fields) as *mut ipahal_reg_debug_cnt_ctrl);
    let mut r#type: u8 = 0 as u8;
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((*(dbg_cnt_ctrl)).en) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    match (((*(dbg_cnt_ctrl)).r#type) as i128) {
        0 => '__kf_sw_1: {
            r#type = (0 as u8);
            if (!((*(dbg_cnt_ctrl)).rule_idx_pipe_rule)) {
                {
                    { {
}
_printk(((b"\x013ipahal %s:%d No FLT global rules\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_debug_cnt_ctrl_n\0".as_ptr()) as *const u8), (1821 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No FLT global rules\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_debug_cnt_ctrl_n\0".as_ptr()) as *const u8), (1821 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No FLT global rules\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_debug_cnt_ctrl_n\0".as_ptr()) as *const u8), (1821 as i32));
                        }
                    }
                }
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_140();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            r#type = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            r#type = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            r#type = (((4 as i32)) as u8);
            if (!((*(dbg_cnt_ctrl)).rule_idx_pipe_rule)) {
                {
                    { {
}
_printk(((b"\x013ipahal %s:%d No FLT global rules\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_debug_cnt_ctrl_n\0".as_ptr()) as *const u8), (1834 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No FLT global rules\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_debug_cnt_ctrl_n\0".as_ptr()) as *const u8), (1834 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No FLT global rules\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_debug_cnt_ctrl_n\0".as_ptr()) as *const u8), (1834 as i32));
                        }
                    }
                }
                { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_141();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            r#type = (((5 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid dbg_cnt_ctrl type (%d) for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_debug_cnt_ctrl_n\0".as_ptr()) as *const u8), (1843 as i32), (*(dbg_cnt_ctrl)).r#type, ipahal_reg_name_str(reg)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid dbg_cnt_ctrl type (%d) for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_debug_cnt_ctrl_n\0".as_ptr()) as *const u8), (1843 as i32), (*(dbg_cnt_ctrl)).r#type, ipahal_reg_name_str(reg));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid dbg_cnt_ctrl type (%d) for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_debug_cnt_ctrl_n\0".as_ptr()) as *const u8), (1843 as i32), (*(dbg_cnt_ctrl)).r#type, ipahal_reg_name_str(reg));
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_142();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return;
        },
    }
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((((r#type) as i32)) << (((4 as i32)) as u32))) & ((112 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((if ((((*(dbg_cnt_ctrl)).product) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) << (((8 as i32)) as u32))) & ((256 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(dbg_cnt_ctrl)).src_pipe) as i32)) << (((12 as i32)) as u32))) & ((126976 as i32)))) as u32))); *__lp = __nv; __nv };
    if (((*(ipahal_ctx)).hw_type) <= ((((11 as i32)) as u32))) {
        { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(dbg_cnt_ctrl)).rule_idx) as i32)) << (((20 as i32)) as u32))) & ((267386880 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(dbg_cnt_ctrl)).rule_idx_pipe_rule) as i32)) << (((28 as i32)) as u32))) & ((268435456 as i32)))) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(dbg_cnt_ctrl)).rule_idx) as i32)) << (((20 as i32)) as u32))) & ((535822336 as i32)))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 1876
unsafe extern "C" fn ipareg_parse_shared_mem_size(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut smem_sz: *mut ipahal_reg_shared_mem_size = ((fields) as *mut ipahal_reg_shared_mem_size);
    memset(((smem_sz) as *mut core::ffi::c_void), (0 as i32), (8u64));
    (*(smem_sz)).shared_mem_sz = ((val) & ((((65535 as i32)) as u32)));
    (*(smem_sz)).shared_mem_baddr = ((((val) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
}

// source line 1892
unsafe extern "C" fn ipareg_construct_endp_init_rsrc_grp_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut rsrc_grp: *mut ipahal_reg_endp_init_rsrc_grp = ((fields) as *mut ipahal_reg_endp_init_rsrc_grp);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rsrc_grp)).rsrc_grp) & ((((7 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1903
unsafe extern "C" fn ipareg_construct_endp_init_rsrc_grp_n_v3_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut rsrc_grp: *mut ipahal_reg_endp_init_rsrc_grp = ((fields) as *mut ipahal_reg_endp_init_rsrc_grp);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rsrc_grp)).rsrc_grp) & ((((3 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1914
unsafe extern "C" fn ipareg_construct_endp_init_rsrc_grp_n_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut rsrc_grp: *mut ipahal_reg_endp_init_rsrc_grp = ((fields) as *mut ipahal_reg_endp_init_rsrc_grp);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rsrc_grp)).rsrc_grp) & ((((7 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1925
unsafe extern "C" fn ipareg_construct_endp_init_rsrc_grp_n_v4_9(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut rsrc_grp: *mut ipahal_reg_endp_init_rsrc_grp = ((fields) as *mut ipahal_reg_endp_init_rsrc_grp);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rsrc_grp)).rsrc_grp) & ((((3 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1936
unsafe extern "C" fn ipareg_construct_endp_init_rsrc_grp_n_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut rsrc_grp: *mut ipahal_reg_endp_init_rsrc_grp = ((fields) as *mut ipahal_reg_endp_init_rsrc_grp);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(rsrc_grp)).rsrc_grp) & ((((7 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 1947
unsafe extern "C" fn ipareg_construct_endp_init_hdr_metadata_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut metadata: *mut ipa_ep_cfg_metadata = ((fields) as *mut ipa_ep_cfg_metadata);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(metadata)).qmap_id) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 1958
unsafe extern "C" fn ipareg_construct_endp_init_hdr_metadata_mask_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut metadata_mask: *mut ipa_ep_cfg_metadata_mask = ((fields) as *mut ipa_ep_cfg_metadata_mask);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(metadata_mask)).metadata_mask) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 1969
unsafe extern "C" fn ipareg_construct_endp_init_cfg_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut cfg: *mut ipa_ep_cfg_cfg = ((fields) as *mut ipa_ep_cfg_cfg);
    let mut cs_offload_en: u32 = 0 as u32;
    match (((*(cfg)).cs_offload_en) as i128) {
        0 => '__kf_sw_1: {
            cs_offload_en = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            cs_offload_en = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            cs_offload_en = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipahal %s:%d Invalid cs_offload_en value for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_endp_init_cfg_n\0".as_ptr()) as *const u8), (1988 as i32), ipahal_reg_name_str(reg)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid cs_offload_en value for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_endp_init_cfg_n\0".as_ptr()) as *const u8), (1988 as i32), ipahal_reg_name_str(reg));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid cs_offload_en value for %s\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_endp_init_cfg_n\0".as_ptr()) as *const u8), (1988 as i32), ipahal_reg_name_str(reg));
                    }
                }
            }
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_143();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            return;
        },
    }
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((*(cfg)).frag_offload_en) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((cs_offload_en) << (((1 as i32)) as u32))) & ((((6 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).cs_metadata_hdr_offset) as i32)) << (((3 as i32)) as u32))) & ((120 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).gen_qmb_master_sel) as i32)) << (((8 as i32)) as u32))) & ((256 as i32)))) as u32))); *__lp = __nv; __nv };
    if (((*(ipahal_ctx)).hw_type) >= ((((24 as i32)) as u32))) {
        { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).pipe_replicate_en) as i32)) << (((9 as i32)) as u32))) & ((512 as i32)))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 2011
unsafe extern "C" fn ipareg_construct_endp_init_prod_cfg_n_v5_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut cfg: *mut ipa_ep_cfg_prod_cfg = ((fields) as *mut ipa_ep_cfg_prod_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((*(cfg)).tx_instance) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((if ((((*(cfg)).tsp_enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((if ((((*(cfg)).max_output_size_drop_enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) << (((2 as i32)) as u32))) & ((4 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).tsp_idx) as i32)) << (((3 as i32)) as u32))) & ((240 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).max_output_size) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).egress_tc_lowest) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(cfg)).egress_tc_highest) as i32)) << (((24 as i32)) as u32))) as u32)) & ((4278190080 as u32))))); *__lp = __nv; __nv };
}

// source line 2040
unsafe extern "C" fn ipareg_parse_endp_init_prod_cfg_n_v5_5(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut cfg: *mut ipa_ep_cfg_prod_cfg = ((fields) as *mut ipa_ep_cfg_prod_cfg);
    (*(cfg)).tx_instance = ((((val) & ((((1 as i32)) as u32)))) as u8);
    (*(cfg)).tsp_enable = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    (*(cfg)).max_output_size_drop_enable = (((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) != 0;
    (*(cfg)).tsp_idx = ((((((val) & ((((240 as i32)) as u32)))) >> (((3 as i32)) as u32))) as u8);
    (*(cfg)).max_output_size = ((((((val) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    (*(cfg)).egress_tc_lowest = ((((((val) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    (*(cfg)).egress_tc_highest = ((((((val) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
}

// source line 2069
unsafe extern "C" fn ipareg_construct_endp_init_deaggr_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_deaggr: *mut ipa_ep_cfg_deaggr = ((fields) as *mut ipa_ep_cfg_deaggr);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_deaggr)).deaggr_hdr_len) & ((((63 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_deaggr)).packet_offset_valid) as i32)) << (((7 as i32)) as u32))) & ((128 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_deaggr)).packet_offset_location) << (((8 as i32)) as u32))) & ((((16128 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_deaggr)).max_packet_len) << (((16 as i32)) as u32))) & ((4294901760 as u32))))); *__lp = __nv; __nv };
}

// source line 2092
unsafe extern "C" fn ipareg_construct_endp_init_deaggr_n_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_deaggr: *mut ipa_ep_cfg_deaggr = ((fields) as *mut ipa_ep_cfg_deaggr);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_deaggr)).deaggr_hdr_len) & ((((63 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_deaggr)).syspipe_err_detection) as i32)) << (((6 as i32)) as u32))) & ((64 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_deaggr)).packet_offset_valid) as i32)) << (((7 as i32)) as u32))) & ((128 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_deaggr)).packet_offset_location) << (((8 as i32)) as u32))) & ((((16128 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_deaggr)).ignore_min_pkt_err) as i32)) << (((14 as i32)) as u32))) & ((16384 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_deaggr)).max_packet_len) << (((16 as i32)) as u32))) & ((4294901760 as u32))))); *__lp = __nv; __nv };
}

// source line 2123
unsafe extern "C" fn ipareg_construct_endp_init_hol_block_en_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_holb: *mut ipa_ep_cfg_holb = ((fields) as *mut ipa_ep_cfg_holb);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(ep_holb)).en) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 2134
unsafe extern "C" fn ipareg_construct_endp_init_hol_block_timer_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_holb: *mut ipa_ep_cfg_holb = ((fields) as *mut ipa_ep_cfg_holb);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_holb)).tmr_val) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 2146
unsafe extern "C" fn ipareg_construct_endp_init_hol_block_timer_n_v4_2(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_holb: *mut ipa_ep_cfg_holb = ((fields) as *mut ipa_ep_cfg_holb);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_holb)).scale) << (((8 as i32)) as u32))) & ((((7936 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_holb)).base_val) & ((((31 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2160
unsafe extern "C" fn ipareg_construct_endp_init_hol_block_timer_n_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_holb: *mut ipa_ep_cfg_holb = ((fields) as *mut ipa_ep_cfg_holb);
    if (((((*(ep_holb)).pulse_generator) as i32)) != ((((!((!(((*(ep_holb)).pulse_generator) != 0))))) as i32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Pulse generator is not 0 or 1 %d\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_endp_init_hol_block_timer_n_v4_5\0".as_ptr()) as *const u8), (2168 as i32), (((*(ep_holb)).pulse_generator) as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Pulse generator is not 0 or 1 %d\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_endp_init_hol_block_timer_n_v4_5\0".as_ptr()) as *const u8), (2168 as i32), (((*(ep_holb)).pulse_generator) as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Pulse generator is not 0 or 1 %d\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_endp_init_hol_block_timer_n_v4_5\0".as_ptr()) as *const u8), (2168 as i32), (((*(ep_holb)).pulse_generator) as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_144();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(ep_holb)).scaled_time) as i32)) & ((31 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_holb)).pulse_generator) as i32)) << (((8 as i32)) as u32))) & ((256 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 2181
unsafe extern "C" fn ipareg_construct_endp_init_hol_block_timer_n_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_holb: *mut ipa_ep_cfg_holb = ((fields) as *mut ipa_ep_cfg_holb);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(ep_holb)).scaled_time) as i32)) & ((31 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_holb)).pulse_generator) as i32)) << (((8 as i32)) as u32))) & ((768 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 2196
unsafe extern "C" fn ipareg_construct_endp_init_ctrl_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_ctrl: *mut ipa_ep_cfg_ctrl = ((fields) as *mut ipa_ep_cfg_ctrl);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(ep_ctrl)).ipa_ep_suspend) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_ctrl)).ipa_ep_delay) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 2211
unsafe extern "C" fn ipareg_parse_endp_init_ctrl_n(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ep_ctrl: *mut ipa_ep_cfg_ctrl = ((fields) as *mut ipa_ep_cfg_ctrl);
    (*(ep_ctrl)).ipa_ep_suspend = (((val) & ((((1 as i32)) as u32)))) != 0;
    (*(ep_ctrl)).ipa_ep_delay = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
}

// source line 2226
unsafe extern "C" fn ipareg_construct_endp_init_ctrl_n_v4_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_ctrl: *mut ipa_ep_cfg_ctrl = ((fields) as *mut ipa_ep_cfg_ctrl);
    { let mut __ret_warn_on: i32 = (((!((!((*(ep_ctrl)).ipa_ep_suspend))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_145();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_ctrl)).ipa_ep_delay) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 2239
unsafe extern "C" fn ipareg_construct_endp_init_ctrl_scnd_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_ctrl_scnd: *mut ipahal_ep_cfg_ctrl_scnd = ((fields) as *mut ipahal_ep_cfg_ctrl_scnd);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_ctrl_scnd)).endp_delay) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 2250
unsafe extern "C" fn ipareg_construct_endp_init_nat_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_nat: *mut ipa_ep_cfg_nat = ((fields) as *mut ipa_ep_cfg_nat);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_nat)).nat_en) & ((((3 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2261
unsafe extern "C" fn ipareg_construct_endp_init_nat_exc_suppress_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_nat: *mut ipa_ep_cfg_nat = ((fields) as *mut ipa_ep_cfg_nat);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((if ((((*(ep_nat)).nat_exc_suppress) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 2275
unsafe extern "C" fn ipareg_construct_endp_init_conn_track_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_ipv6ct: *mut ipa_ep_cfg_conn_track = ((fields) as *mut ipa_ep_cfg_conn_track);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_ipv6ct)).conn_track_en) & ((((1 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2286
unsafe extern "C" fn ipareg_construct_endp_init_mode_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut init_mode: *mut ipahal_reg_endp_init_mode = ((fields) as *mut ipahal_reg_endp_init_mode);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(init_mode)).ep_mode).mode) & ((((7 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(init_mode)).dst_pipe_number) << (((4 as i32)) as u32))) & ((((496 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2301
unsafe extern "C" fn ipareg_construct_endp_init_mode_n_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut init_mode: *mut ipahal_reg_endp_init_mode = ((fields) as *mut ipahal_reg_endp_init_mode);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(init_mode)).ep_mode).mode) & ((((7 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(init_mode)).dst_pipe_number) << (((4 as i32)) as u32))) & ((((496 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2316
unsafe extern "C" fn ipareg_construct_endp_init_mode_n_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut init_mode: *mut ipahal_reg_endp_init_mode = ((fields) as *mut ipahal_reg_endp_init_mode);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((*(init_mode)).ep_mode).mode) & ((((7 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(init_mode)).dst_pipe_number) << (((4 as i32)) as u32))) & ((((4080 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2331
unsafe extern "C" fn ipareg_construct_endp_init_route_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_init_rt: *mut ipahal_reg_endp_init_route = ((fields) as *mut ipahal_reg_endp_init_route);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_init_rt)).route_table_index) & ((((31 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2343
unsafe extern "C" fn ipareg_parse_endp_init_aggr_n(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ep_aggr: *mut ipa_ep_cfg_aggr = ((fields) as *mut ipa_ep_cfg_aggr);
    memset(((ep_aggr) as *mut core::ffi::c_void), (0 as i32), (28u64));
    (*(ep_aggr)).aggr_en = ((((((val) & ((((3 as i32)) as u32)))) == ((((1 as i32)) as u32)))) as u32);
    (*(ep_aggr)).aggr = ((((val) & ((((28 as i32)) as u32)))) >> (((2 as i32)) as u32));
    (*(ep_aggr)).aggr_byte_limit = ((((val) & ((((992 as i32)) as u32)))) >> (((5 as i32)) as u32));
    (*(ep_aggr)).aggr_time_limit = ((((val) & ((((31744 as i32)) as u32)))) >> (((10 as i32)) as u32));
    { let __lp = ((&raw mut (*(ep_aggr)).aggr_time_limit)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((1000 as i32)) as u32)); *__lp = __nv; __nv };
    (*(ep_aggr)).aggr_pkt_limit = ((((val) & ((((2064384 as i32)) as u32)))) >> (((15 as i32)) as u32));
    (*(ep_aggr)).aggr_sw_eof_active = (((((val) & ((((2097152 as i32)) as u32)))) >> (((21 as i32)) as u32))) != 0;
    (*(ep_aggr)).aggr_hard_byte_limit_en = ((((val) & ((((16777216 as i32)) as u32)))) >> (((24 as i32)) as u32));
}

// source line 2377
unsafe extern "C" fn ipareg_parse_endp_init_aggr_n_v4_5(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ep_aggr: *mut ipa_ep_cfg_aggr = ((fields) as *mut ipa_ep_cfg_aggr);
    memset(((ep_aggr) as *mut core::ffi::c_void), (0 as i32), (28u64));
    (*(ep_aggr)).aggr_en = ((((((val) & ((((3 as i32)) as u32)))) == ((((1 as i32)) as u32)))) as u32);
    (*(ep_aggr)).aggr = ((((val) & ((((28 as i32)) as u32)))) >> (((2 as i32)) as u32));
    (*(ep_aggr)).aggr_byte_limit = ((((val) & ((((2016 as i32)) as u32)))) >> (((5 as i32)) as u32));
    (*(ep_aggr)).scaled_time = ((((((val) & ((((126976 as i32)) as u32)))) >> (((12 as i32)) as u32))) as u8);
    (*(ep_aggr)).aggr_pkt_limit = ((((val) & ((((8257536 as i32)) as u32)))) >> (((17 as i32)) as u32));
    (*(ep_aggr)).aggr_sw_eof_active = (((((val) & ((((8388608 as i32)) as u32)))) >> (((23 as i32)) as u32))) != 0;
    (*(ep_aggr)).aggr_hard_byte_limit_en = ((((val) & ((((67108864 as i32)) as u32)))) >> (((26 as i32)) as u32));
    (*(ep_aggr)).pulse_generator = ((((((val) & ((((134217728 as i32)) as u32)))) >> (((27 as i32)) as u32))) as u8);
    if (((*(ipahal_ctx)).hw_type) >= ((((24 as i32)) as u32))) {
        (*(ep_aggr)).aggr_coal_l2 = (((((val) & ((((268435456 as i32)) as u32)))) >> (((28 as i32)) as u32))) != 0;
    }
}

// source line 2419
unsafe extern "C" fn ipareg_construct_endp_init_aggr_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_aggr: *mut ipa_ep_cfg_aggr = ((fields) as *mut ipa_ep_cfg_aggr);
    let mut byte_limit: u32 = 0 as u32;
    let mut pkt_limit: u32 = 0 as u32;
    let mut max_byte_limit: u32 = 0 as u32;
    let mut max_pkt_limit: u32 = 0 as u32;
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_aggr)).aggr_en) & ((((3 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_aggr)).aggr) << (((2 as i32)) as u32))) & ((((28 as i32)) as u32))))); *__lp = __nv; __nv };
    max_byte_limit = (((31 as i32)) as u32);
    byte_limit = (if (((*(ep_aggr)).aggr_byte_limit) > (max_byte_limit)) { max_byte_limit } else { (*(ep_aggr)).aggr_byte_limit });
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((byte_limit) << (((5 as i32)) as u32))) & ((((992 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((({ let __a: u32 = (*(ep_aggr)).aggr_time_limit; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) << (((10 as i32)) as u32))) & ((((31744 as i32)) as u32))))); *__lp = __nv; __nv };
    max_pkt_limit = (((63 as i32)) as u32);
    pkt_limit = (if (((*(ep_aggr)).aggr_pkt_limit) > (max_pkt_limit)) { max_pkt_limit } else { (*(ep_aggr)).aggr_pkt_limit });
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((pkt_limit) << (((15 as i32)) as u32))) & ((((2064384 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_aggr)).aggr_sw_eof_active) as i32)) << (((21 as i32)) as u32))) & ((2097152 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_aggr)).aggr_hard_byte_limit_en) << (((24 as i32)) as u32))) & ((((16777216 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2470
unsafe extern "C" fn ipareg_construct_endp_init_aggr_n_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_aggr: *mut ipa_ep_cfg_aggr = ((fields) as *mut ipa_ep_cfg_aggr);
    let mut byte_limit: u32 = 0 as u32;
    let mut pkt_limit: u32 = 0 as u32;
    let mut max_byte_limit: u32 = 0 as u32;
    let mut max_pkt_limit: u32 = 0 as u32;
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_aggr)).aggr_en) & ((((3 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_aggr)).aggr) << (((2 as i32)) as u32))) & ((((28 as i32)) as u32))))); *__lp = __nv; __nv };
    max_byte_limit = (((63 as i32)) as u32);
    byte_limit = (if (((*(ep_aggr)).aggr_byte_limit) > (max_byte_limit)) { max_byte_limit } else { (*(ep_aggr)).aggr_byte_limit });
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((byte_limit) << (((5 as i32)) as u32))) & ((((2016 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_aggr)).scaled_time) as i32)) << (((12 as i32)) as u32))) & ((126976 as i32)))) as u32))); *__lp = __nv; __nv };
    max_pkt_limit = (((63 as i32)) as u32);
    pkt_limit = (if (((*(ep_aggr)).aggr_pkt_limit) > (max_pkt_limit)) { max_pkt_limit } else { (*(ep_aggr)).aggr_pkt_limit });
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_aggr)).aggr_pkt_limit) << (((17 as i32)) as u32))) & ((((8257536 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_aggr)).aggr_sw_eof_active) as i32)) << (((23 as i32)) as u32))) & ((8388608 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_aggr)).aggr_hard_byte_limit_en) << (((26 as i32)) as u32))) & ((((67108864 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_aggr)).pulse_generator) as i32)) << (((27 as i32)) as u32))) & ((134217728 as i32)))) as u32))); *__lp = __nv; __nv };
    if (((*(ipahal_ctx)).hw_type) >= ((((24 as i32)) as u32))) {
        { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_aggr)).aggr_coal_l2) as i32)) << (((28 as i32)) as u32))) & ((268435456 as i32)))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 2528
unsafe extern "C" fn ipareg_construct_endp_init_hdr_ext_n_common(mut ep_hdr_ext: *const ipa_ep_cfg_hdr_ext, mut val: *mut u32) {
    let mut hdr_endianness: u8 = (((if ((((*(ep_hdr_ext)).hdr_little_endian) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u8);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr_ext)).hdr_pad_to_alignment) << (((10 as i32)) as u32))) & ((((15360 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr_ext)).hdr_total_len_or_pad_offset) << (((4 as i32)) as u32))) & ((((1008 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_hdr_ext)).hdr_payload_len_inc_padding) as i32)) << (((3 as i32)) as u32))) & ((8 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr_ext)).hdr_total_len_or_pad) << (((2 as i32)) as u32))) & ((((4 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_hdr_ext)).hdr_total_len_or_pad_valid) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((hdr_endianness) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 2559
unsafe extern "C" fn ipareg_construct_endp_init_hdr_ext_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    ipareg_construct_endp_init_hdr_ext_n_common(((fields) as *const ipa_ep_cfg_hdr_ext), val);
}

// source line 2565
unsafe extern "C" fn ipareg_construct_endp_init_hdr_ext_n_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_hdr_ext: *const ipa_ep_cfg_hdr_ext = ((fields) as *const ipa_ep_cfg_hdr_ext);
    let mut msb: u32 = 0 as u32;
    ipareg_construct_endp_init_hdr_ext_n_common(ep_hdr_ext, val);
    msb = (((*(ep_hdr_ext)).hdr_total_len_or_pad_offset) >> ((hweight_long((((1008 as i32)) as u64))) as u32));
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((msb) << (((16 as i32)) as u32))) & ((((196608 as i32)) as u32))))); *__lp = __nv; __nv };
    if (!(!((*(ep_hdr_ext)).hdr).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d No header info, skipping it.\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_endp_init_hdr_ext_n_v4_5\0".as_ptr()) as *const u8), (2582 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d No header info, skipping it.\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_endp_init_hdr_ext_n_v4_5\0".as_ptr()) as *const u8), (2582 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d No header info, skipping it.\n\0".as_ptr()) as *const u8), ((b"ipareg_construct_endp_init_hdr_ext_n_v4_5\0".as_ptr()) as *const u8), (2582 as i32));
                }
            }
        }
        return;
    }
    msb = (((*((*(ep_hdr_ext)).hdr)).hdr_ofst_pkt_size) >> ((hweight_long((((66060288 as i32)) as u64))) as u32));
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((msb) << (((18 as i32)) as u32))) & ((((786432 as i32)) as u32))))); *__lp = __nv; __nv };
    msb = (((*((*(ep_hdr_ext)).hdr)).hdr_additional_const_len) >> ((hweight_long((((516096 as i32)) as u64))) as u32));
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((msb) << (((20 as i32)) as u32))) & ((((3145728 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2601
unsafe extern "C" fn ipareg_construct_endp_init_hdr_ext_n_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_hdr_ext: *const ipa_ep_cfg_hdr_ext = ((fields) as *const ipa_ep_cfg_hdr_ext);
    ipareg_construct_endp_init_hdr_ext_n_v4_5(reg, fields, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(ep_hdr_ext)).hdr_bytes_to_remove_valid) as i32)) << (((22 as i32)) as u32))) & ((4194304 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr_ext)).hdr_bytes_to_remove) << (((24 as i32)) as u32))) & ((4278190080 as u32))))); *__lp = __nv; __nv };
}

// source line 2618
unsafe extern "C" fn ipareg_construct_endp_init_hdr_n(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_hdr: *mut ipa_ep_cfg_hdr = ((fields) as *mut ipa_ep_cfg_hdr);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_metadata_reg_valid) << (((28 as i32)) as u32))) & ((((268435456 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_remove_additional) << (((27 as i32)) as u32))) & ((((134217728 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_a5_mux) << (((26 as i32)) as u32))) & ((((67108864 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_ofst_pkt_size) << (((20 as i32)) as u32))) & ((((66060288 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_ofst_pkt_size_valid) << (((19 as i32)) as u32))) & ((((524288 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_additional_const_len) << (((13 as i32)) as u32))) & ((((516096 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_ofst_metadata) << (((7 as i32)) as u32))) & ((((8064 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_ofst_metadata_valid) << (((6 as i32)) as u32))) & ((((64 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_hdr)).hdr_len) & ((((63 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2662
unsafe extern "C" fn ipareg_construct_endp_init_hdr_n_common(mut ep_hdr: *mut ipa_ep_cfg_hdr, mut val: *mut u32) {
    let mut msb: u32 = (((*(ep_hdr)).hdr_ofst_metadata) >> ((hweight_long((((8064 as i32)) as u64))) as u32));
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((msb) << (((30 as i32)) as u32))) & ((3221225472 as u32))))); *__lp = __nv; __nv };
    msb = (((*(ep_hdr)).hdr_len) >> ((hweight_long((((63 as i32)) as u64))) as u32));
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | (((((msb) << (((28 as i32)) as u32))) & ((((805306368 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_remove_additional) << (((27 as i32)) as u32))) & ((((134217728 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_ofst_pkt_size) << (((20 as i32)) as u32))) & ((((66060288 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_ofst_pkt_size_valid) << (((19 as i32)) as u32))) & ((((524288 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_additional_const_len) << (((13 as i32)) as u32))) & ((((516096 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_ofst_metadata) << (((7 as i32)) as u32))) & ((((8064 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_ofst_metadata_valid) << (((6 as i32)) as u32))) & ((((64 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(ep_hdr)).hdr_len) & ((((63 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2708
unsafe extern "C" fn ipareg_construct_endp_init_hdr_n_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_hdr: *mut ipa_ep_cfg_hdr = ((fields) as *mut ipa_ep_cfg_hdr);
    ipareg_construct_endp_init_hdr_n_common(ep_hdr, val);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(ep_hdr)).hdr_a5_mux) << (((26 as i32)) as u32))) & ((((67108864 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2723
unsafe extern "C" fn ipareg_construct_endp_init_hdr_n_v4_9(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut ep_hdr: *mut ipa_ep_cfg_hdr = ((fields) as *mut ipa_ep_cfg_hdr);
    ipareg_construct_endp_init_hdr_n_common(ep_hdr, val);
}

// source line 2734
unsafe extern "C" fn ipareg_construct_route(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut route: *mut ipahal_reg_route = ((fields) as *mut ipahal_reg_route);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(route)).route_dis) & ((((1 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(route)).route_def_pipe) << (((1 as i32)) as u32))) & ((((62 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(route)).route_def_hdr_table) << (((6 as i32)) as u32))) & ((((64 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(route)).route_def_hdr_ofst) << (((7 as i32)) as u32))) & ((((130944 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(route)).route_frag_def_pipe) as i32)) << (((17 as i32)) as u32))) & ((4063232 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(route)).route_def_retain_hdr) << (((24 as i32)) as u32))) & ((((16777216 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2766
unsafe extern "C" fn ipareg_construct_route_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut route: *mut ipahal_reg_route = ((fields) as *mut ipahal_reg_route);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(route)).route_dis) << (((28 as i32)) as u32))) & ((((268435456 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(route)).route_def_pipe) & ((((255 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(route)).route_def_hdr_table) << (((26 as i32)) as u32))) & ((((67108864 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(route)).route_def_hdr_ofst) << (((16 as i32)) as u32))) & ((((261888 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(route)).route_frag_def_pipe) as i32)) << (((8 as i32)) as u32))) & ((65280 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(route)).route_def_retain_hdr) << (((27 as i32)) as u32))) & ((((134217728 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2798
unsafe extern "C" fn ipareg_construct_qsb_max_writes(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut max_writes: *mut ipahal_reg_qsb_max_writes = ((fields) as *mut ipahal_reg_qsb_max_writes);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(max_writes)).qmb_0_max_writes) & ((((15 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(max_writes)).qmb_1_max_writes) << (((4 as i32)) as u32))) & ((((240 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2813
unsafe extern "C" fn ipareg_construct_qsb_max_reads(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut max_reads: *mut ipahal_reg_qsb_max_reads = ((fields) as *mut ipahal_reg_qsb_max_reads);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(max_reads)).qmb_0_max_reads) & ((((15 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(max_reads)).qmb_1_max_reads) << (((4 as i32)) as u32))) & ((((240 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 2828
unsafe extern "C" fn ipareg_construct_qsb_max_reads_v4_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut max_reads: *mut ipahal_reg_qsb_max_reads = ((fields) as *mut ipahal_reg_qsb_max_reads);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(max_reads)).qmb_0_max_reads) & ((((15 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(max_reads)).qmb_1_max_reads) << (((4 as i32)) as u32))) & ((((240 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(max_reads)).qmb_0_max_read_beats) << (((16 as i32)) as u32))) & ((((16711680 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(max_reads)).qmb_1_max_read_beats) << (((24 as i32)) as u32))) & ((4278190080 as u32))))); *__lp = __nv; __nv };
}

// source line 2849
unsafe extern "C" fn ipareg_parse_qsb_max_reads(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut max_reads: *mut ipahal_reg_qsb_max_reads = ((fields) as *mut ipahal_reg_qsb_max_reads);
    (*(max_reads)).qmb_0_max_reads = ((val) & ((((15 as i32)) as u32)));
    (*(max_reads)).qmb_1_max_reads = ((((val) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32));
    (*(max_reads)).qmb_0_max_read_beats = ((((val) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(max_reads)).qmb_1_max_read_beats = ((((val) & ((4278190080 as u32)))) >> (((24 as i32)) as u32));
}

// source line 2870
unsafe extern "C" fn ipareg_parse_qsb_max_writes(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut max_writes: *mut ipahal_reg_qsb_max_writes = ((fields) as *mut ipahal_reg_qsb_max_writes);
    (*(max_writes)).qmb_0_max_writes = ((val) & ((((15 as i32)) as u32)));
    (*(max_writes)).qmb_1_max_writes = ((((val) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32));
}

// source line 2885
unsafe extern "C" fn ipareg_parse_tx_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    (*(tx_cfg)).tx0_prefetch_disable = (((val) & ((((1 as i32)) as u32)))) != 0;
    (*(tx_cfg)).tx1_prefetch_disable = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    (*(tx_cfg)).tx0_prefetch_almost_empty_size = ((((val) & ((((28 as i32)) as u32)))) >> (((2 as i32)) as u32));
    (*(tx_cfg)).tx1_prefetch_almost_empty_size = (*(tx_cfg)).tx0_prefetch_almost_empty_size;
}

// source line 2908
unsafe extern "C" fn ipareg_parse_tx_cfg_v4_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    (*(tx_cfg)).tx0_prefetch_almost_empty_size = ((((val) & ((((60 as i32)) as u32)))) >> (((2 as i32)) as u32));
    (*(tx_cfg)).tx1_prefetch_almost_empty_size = ((((val) & ((((122880 as i32)) as u32)))) >> (((13 as i32)) as u32));
    (*(tx_cfg)).dmaw_scnd_outsd_pred_en = ((((val) & ((((2048 as i32)) as u32)))) >> (((11 as i32)) as u32));
    (*(tx_cfg)).dmaw_scnd_outsd_pred_threshold = ((((val) & ((((960 as i32)) as u32)))) >> (((6 as i32)) as u32));
    (*(tx_cfg)).dmaw_max_beats_256_dis = ((((val) & ((((1024 as i32)) as u32)))) >> (((10 as i32)) as u32));
    (*(tx_cfg)).pa_mask_en = ((((val) & ((((4096 as i32)) as u32)))) >> (((12 as i32)) as u32));
}

// source line 2940
unsafe extern "C" fn ipareg_parse_tx_cfg_v4_5(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_reg_tx_cfg);
    ipareg_parse_tx_cfg_v4_0(reg, fields, val);
    tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    (*(tx_cfg)).dual_tx_enable = (((((val) & ((((131072 as i32)) as u32)))) >> (((17 as i32)) as u32))) != 0;
}

// source line 2954
unsafe extern "C" fn ipareg_parse_tx_cfg_v4_9(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_reg_tx_cfg);
    ipareg_parse_tx_cfg_v4_5(reg, fields, val);
    tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    (*(tx_cfg)).sspnd_pa_no_start_state = (((((val) & ((((262144 as i32)) as u32)))) >> (((18 as i32)) as u32))) != 0;
}

// source line 2968
unsafe extern "C" fn ipareg_parse_tx_cfg_v5_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_reg_tx_cfg);
    ipareg_parse_tx_cfg_v4_9(reg, fields, val);
    tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    (*(tx_cfg)).holb_sticky_drop_en = (((((val) & ((((1048576 as i32)) as u32)))) >> (((20 as i32)) as u32))) != 0;
}

// source line 2982
unsafe extern "C" fn ipareg_construct_tx_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    if (((*(tx_cfg)).tx0_prefetch_almost_empty_size) != ((*(tx_cfg)).tx1_prefetch_almost_empty_size)) {
        ipa_assert();
    }
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(tx_cfg)).tx0_prefetch_disable) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(tx_cfg)).tx1_prefetch_disable) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tx_cfg)).tx0_prefetch_almost_empty_size) << (((2 as i32)) as u32))) & ((((28 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 3006
unsafe extern "C" fn ipareg_construct_tx_cfg_v4_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tx_cfg)).tx0_prefetch_almost_empty_size) << (((2 as i32)) as u32))) & ((((60 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tx_cfg)).tx1_prefetch_almost_empty_size) << (((13 as i32)) as u32))) & ((((122880 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tx_cfg)).dmaw_scnd_outsd_pred_threshold) << (((6 as i32)) as u32))) & ((((960 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tx_cfg)).dmaw_max_beats_256_dis) << (((10 as i32)) as u32))) & ((((1024 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tx_cfg)).dmaw_scnd_outsd_pred_en) << (((11 as i32)) as u32))) & ((((2048 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(tx_cfg)).pa_mask_en) << (((12 as i32)) as u32))) & ((((4096 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 3038
unsafe extern "C" fn ipareg_construct_tx_cfg_v4_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_reg_tx_cfg);
    ipareg_construct_tx_cfg_v4_0(reg, fields, val);
    tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(tx_cfg)).dual_tx_enable) as i32)) << (((17 as i32)) as u32))) & ((131072 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 3052
unsafe extern "C" fn ipareg_construct_tx_cfg_v4_9(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_reg_tx_cfg);
    ipareg_construct_tx_cfg_v4_5(reg, fields, val);
    tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(tx_cfg)).sspnd_pa_no_start_state) as i32)) << (((18 as i32)) as u32))) & ((262144 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 3066
unsafe extern "C" fn ipareg_construct_tx_cfg_v5_0(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut tx_cfg: *mut ipahal_reg_tx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_reg_tx_cfg);
    ipareg_construct_tx_cfg_v4_9(reg, fields, val);
    tx_cfg = ((fields) as *mut ipahal_reg_tx_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(tx_cfg)).holb_sticky_drop_en) as i32)) << (((20 as i32)) as u32))) & ((1048576 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 3080
unsafe extern "C" fn ipareg_construct_idle_indication_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut idle_indication_cfg: *mut ipahal_reg_idle_indication_cfg = ((fields) as *mut ipahal_reg_idle_indication_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(idle_indication_cfg)).enter_idle_debounce_thresh) as i32)) & ((65535 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(idle_indication_cfg)).const_non_idle_enable) as i32)) << (((16 as i32)) as u32))) & ((65536 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 3098
unsafe extern "C" fn ipareg_construct_hps_queue_weights(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut hps_weights: *mut ipahal_reg_rx_hps_weights = ((fields) as *mut ipahal_reg_rx_hps_weights);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(hps_weights)).hps_queue_weight_0) & ((((15 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(hps_weights)).hps_queue_weight_1) << (((4 as i32)) as u32))) & ((((240 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(hps_weights)).hps_queue_weight_2) << (((8 as i32)) as u32))) & ((((3840 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(hps_weights)).hps_queue_weight_3) << (((12 as i32)) as u32))) & ((((61440 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 3126
unsafe extern "C" fn ipareg_parse_hps_queue_weights(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut hps_weights: *mut ipahal_reg_rx_hps_weights = ((fields) as *mut ipahal_reg_rx_hps_weights);
    memset(((hps_weights) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (*(hps_weights)).hps_queue_weight_0 = ((val) & ((((15 as i32)) as u32)));
    (*(hps_weights)).hps_queue_weight_1 = ((((val) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32));
    (*(hps_weights)).hps_queue_weight_2 = ((((val) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(hps_weights)).hps_queue_weight_3 = ((((val) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32));
}

// source line 3151
unsafe extern "C" fn ipareg_construct_counter_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut counter_cfg: *mut ipahal_reg_counter_cfg = ((fields) as *mut ipahal_reg_counter_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(counter_cfg)).aggr_granularity) << (((4 as i32)) as u32))) & ((((496 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 3162
unsafe extern "C" fn ipareg_parse_counter_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut counter_cfg: *mut ipahal_reg_counter_cfg = ((fields) as *mut ipahal_reg_counter_cfg);
    memset(((counter_cfg) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(counter_cfg)).aggr_granularity = ((((val) & ((((496 as i32)) as u32)))) >> (((4 as i32)) as u32));
}

// source line 3175
unsafe extern "C" fn ipareg_parse_state_coal_master(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut state_coal_master: *mut ipahal_reg_state_coal_master = ((fields) as *mut ipahal_reg_state_coal_master);
    memset(((state_coal_master) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (*(state_coal_master)).vp_timer_expired = ((((val) & ((4026531840 as u32)))) >> (((28 as i32)) as u32));
    (*(state_coal_master)).lru_vp = ((((val) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32));
    (*(state_coal_master)).init_vp_fsm_state = ((((val) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32));
    (*(state_coal_master)).check_fir_fsm_state = ((((val) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32));
    (*(state_coal_master)).hash_calc_fsm_state = ((((val) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32));
    (*(state_coal_master)).find_open_fsm_state = ((((val) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32));
    (*(state_coal_master)).main_fsm_state = ((((val) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32));
    (*(state_coal_master)).vp_vld = ((val) & ((((240 as i32)) as u32)));
}

// source line 3216
unsafe extern "C" fn ipareg_construct_coal_evict_lru(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut evict_lru: *mut ipahal_reg_coal_evict_lru = ((fields) as *mut ipahal_reg_coal_evict_lru);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(evict_lru)).coal_vp_lru_thrshld) << (((1 as i32)) as u32))) & ((((62 as i32)) as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(evict_lru)).coal_eviction_en) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 3229
unsafe extern "C" fn ipareg_construct_coal_evict_lru_v5_5(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut evict_lru: *mut ipahal_reg_coal_evict_lru = ((fields) as *mut ipahal_reg_coal_evict_lru);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(evict_lru)).coal_eviction_en) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(evict_lru)).coal_vp_lru_gran_sel) as i32)) << (((1 as i32)) as u32))) & ((6 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(evict_lru)).coal_vp_lru_udp_thrshld) as i32)) << (((3 as i32)) as u32))) & ((248 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(evict_lru)).coal_vp_lru_tcp_thrshld) as i32)) << (((8 as i32)) as u32))) & ((7936 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(evict_lru)).coal_vp_lru_udp_thrshld_en) as i32)) << (((13 as i32)) as u32))) & ((8192 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(evict_lru)).coal_vp_lru_tcp_thrshld_en) as i32)) << (((14 as i32)) as u32))) & ((16384 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(evict_lru)).coal_vp_lru_tcp_num) as i32)) << (((15 as i32)) as u32))) & ((1015808 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 3264
unsafe extern "C" fn ipareg_parse_coal_evict_lru(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut evict_lru: *mut ipahal_reg_coal_evict_lru = ((fields) as *mut ipahal_reg_coal_evict_lru);
    memset(((evict_lru) as *mut core::ffi::c_void), (0 as i32), (12u64));
    (*(evict_lru)).coal_vp_lru_thrshld = ((((val) & ((((62 as i32)) as u32)))) >> (((1 as i32)) as u32));
    (*(evict_lru)).coal_eviction_en = (((val) & ((((1 as i32)) as u32)))) != 0;
}

// source line 3279
unsafe extern "C" fn ipareg_parse_coal_evict_lru_v5_5(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut evict_lru: *mut ipahal_reg_coal_evict_lru = ((fields) as *mut ipahal_reg_coal_evict_lru);
    memset(((evict_lru) as *mut core::ffi::c_void), (0 as i32), (12u64));
    (*(evict_lru)).coal_eviction_en = (((val) & ((((1 as i32)) as u32)))) != 0;
    (*(evict_lru)).coal_vp_lru_gran_sel = ((((((val) & ((((6 as i32)) as u32)))) >> (((1 as i32)) as u32))) as u8);
    (*(evict_lru)).coal_vp_lru_udp_thrshld = ((((((val) & ((((248 as i32)) as u32)))) >> (((3 as i32)) as u32))) as u8);
    (*(evict_lru)).coal_vp_lru_tcp_thrshld = ((((((val) & ((((7936 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    (*(evict_lru)).coal_vp_lru_udp_thrshld_en = (((((val) & ((((8192 as i32)) as u32)))) >> (((13 as i32)) as u32))) != 0;
    (*(evict_lru)).coal_vp_lru_tcp_thrshld_en = (((((val) & ((((16384 as i32)) as u32)))) >> (((14 as i32)) as u32))) != 0;
    (*(evict_lru)).coal_vp_lru_tcp_num = (((((val) & ((((1015808 as i32)) as u32)))) >> (((15 as i32)) as u32))) != 0;
}

// source line 3316
unsafe extern "C" fn ipareg_construct_coal_qmap_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut qmap_cfg: *mut ipahal_reg_coal_qmap_cfg = ((fields) as *mut ipahal_reg_coal_qmap_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(qmap_cfg)).mux_id_byte_sel) & ((((3 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 3326
unsafe extern "C" fn ipareg_parse_coal_qmap_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut qmap_cfg: *mut ipahal_reg_coal_qmap_cfg = ((fields) as *mut ipahal_reg_coal_qmap_cfg);
    memset(((qmap_cfg) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(qmap_cfg)).mux_id_byte_sel = ((val) & ((((3 as i32)) as u32)));
}

// source line 3338
unsafe extern "C" fn ipareg_construct_coal_master_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut master_cfg: *mut ipahal_reg_coal_master_cfg = ((fields) as *mut ipahal_reg_coal_master_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(master_cfg)).coal_ipv4_id_ignore) as i32)) << (((2 as i32)) as u32))) & ((4 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(master_cfg)).coal_enhanced_ipv4_id_en) as i32)) << (((1 as i32)) as u32))) & ((2 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(master_cfg)).coal_force_to_default) as i32)) & ((1 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 3357
unsafe extern "C" fn ipareg_parse_coal_master_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut master_cfg: *mut ipahal_reg_coal_master_cfg = ((fields) as *mut ipahal_reg_coal_master_cfg);
    memset(((master_cfg) as *mut core::ffi::c_void), (0 as i32), (3u64));
    (*(master_cfg)).coal_ipv4_id_ignore = (((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) != 0;
    (*(master_cfg)).coal_enhanced_ipv4_id_en = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    (*(master_cfg)).coal_force_to_default = (((val) & ((((1 as i32)) as u32)))) != 0;
}

// source line 3378
unsafe extern "C" fn ipareg_parse_ipa_flavor_0(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ipa_flavor: *mut ipahal_ipa_flavor_0 = ((fields) as *mut ipahal_ipa_flavor_0);
    memset(((ipa_flavor) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(ipa_flavor)).ipa_pipes = ((((val) & ((((255 as i32)) as u32)))) as u8);
    (*(ipa_flavor)).ipa_cons_pipes = ((((((val) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    (*(ipa_flavor)).ipa_prod_pipes = ((((((val) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    (*(ipa_flavor)).ipa_prod_lowest = ((((((val) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
}

// source line 3400
unsafe extern "C" fn ipareg_parse_ipa_flavor_9(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut ipa_flavor: *mut ipahal_ipa_flavor_9 = ((fields) as *mut ipahal_ipa_flavor_9);
    memset(((ipa_flavor) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(ipa_flavor)).ipa_tsp_max_ingr_tc = ((((val) & ((((255 as i32)) as u32)))) as u8);
    (*(ipa_flavor)).ipa_tsp_max_egr_tc = ((((((val) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    (*(ipa_flavor)).ipa_tsp_max_prod = ((((((val) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
}

// source line 3419
unsafe extern "C" fn ipareg_parse_state_tsp(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut state_tsp: *mut ipahal_ipa_state_tsp = ((fields) as *mut ipahal_ipa_state_tsp);
    memset(((state_tsp) as *mut core::ffi::c_void), (0 as i32), (7u64));
    (*(state_tsp)).traffic_shaper_idle = (((val) & ((((1 as i32)) as u32)))) != 0;
    (*(state_tsp)).traffic_shaper_fifo_empty = (((((val) & ((((2 as i32)) as u32)))) >> (((1 as i32)) as u32))) != 0;
    (*(state_tsp)).queue_mngr_idle = (((((val) & ((((4 as i32)) as u32)))) >> (((2 as i32)) as u32))) != 0;
    (*(state_tsp)).queue_mngr_head_idle = (((((val) & ((((8 as i32)) as u32)))) >> (((3 as i32)) as u32))) != 0;
    (*(state_tsp)).queue_mngr_shared_idle = (((((val) & ((((16 as i32)) as u32)))) >> (((4 as i32)) as u32))) != 0;
    (*(state_tsp)).queue_mngr_tail_idle = (((((val) & ((((32 as i32)) as u32)))) >> (((6 as i32)) as u32))) != 0;
    (*(state_tsp)).queue_mngr_block_ctrl_idle = (((((val) & ((((64 as i32)) as u32)))) >> (((7 as i32)) as u32))) != 0;
}

// source line 3450
unsafe extern "C" fn ipareg_construct_nat_uc_external_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut nat_uc_external_cfg: *mut ipahal_reg_nat_uc_external_cfg = ((fields) as *mut ipahal_reg_nat_uc_external_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(nat_uc_external_cfg)).nat_uc_external_table_addr_lsb) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 3461
unsafe extern "C" fn ipareg_parse_nat_uc_external_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut nat_uc_external_cfg: *mut ipahal_reg_nat_uc_external_cfg = ((fields) as *mut ipahal_reg_nat_uc_external_cfg);
    memset(((nat_uc_external_cfg) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(nat_uc_external_cfg)).nat_uc_external_table_addr_lsb = ((val) & ((4294967295 as u32)));
}

// source line 3474
unsafe extern "C" fn ipareg_construct_nat_uc_local_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut nat_uc_local_cfg: *mut ipahal_reg_nat_uc_local_cfg = ((fields) as *mut ipahal_reg_nat_uc_local_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(nat_uc_local_cfg)).nat_uc_local_table_addr_lsb) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 3484
unsafe extern "C" fn ipareg_parse_nat_uc_local_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut nat_uc_local_cfg: *mut ipahal_reg_nat_uc_local_cfg = ((fields) as *mut ipahal_reg_nat_uc_local_cfg);
    memset(((nat_uc_local_cfg) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(nat_uc_local_cfg)).nat_uc_local_table_addr_lsb = ((val) & ((4294967295 as u32)));
}

// source line 3497
unsafe extern "C" fn ipareg_construct_nat_uc_shared_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut nat_uc_shared_cfg: *mut ipahal_reg_nat_uc_shared_cfg = ((fields) as *mut ipahal_reg_nat_uc_shared_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((*(nat_uc_shared_cfg)).nat_uc_local_table_addr_msb) << (((16 as i32)) as u32))) & ((4294901760 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(nat_uc_shared_cfg)).nat_uc_external_table_addr_msb) & ((((65535 as i32)) as u32))))); *__lp = __nv; __nv };
}

// source line 3514
unsafe extern "C" fn ipareg_parse_nat_uc_shared_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut nat_uc_shared_cfg: *mut ipahal_reg_nat_uc_shared_cfg = ((fields) as *mut ipahal_reg_nat_uc_shared_cfg);
    memset(((nat_uc_shared_cfg) as *mut core::ffi::c_void), (0 as i32), (8u64));
    (*(nat_uc_shared_cfg)).nat_uc_local_table_addr_msb = ((((val) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
    (*(nat_uc_shared_cfg)).nat_uc_external_table_addr_msb = ((val) & ((((65535 as i32)) as u32)));
}

// source line 3533
unsafe extern "C" fn ipareg_construct_conn_track_uc_external_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut conn_track_uc_external_cfg: *mut ipahal_reg_conn_track_uc_external_cfg = ((fields) as *mut ipahal_reg_conn_track_uc_external_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(conn_track_uc_external_cfg)).conn_track_uc_external_table_addr_lsb) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 3545
unsafe extern "C" fn ipareg_parse_conn_track_uc_external_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut conn_track_uc_external_cfg: *mut ipahal_reg_conn_track_uc_external_cfg = ((fields) as *mut ipahal_reg_conn_track_uc_external_cfg);
    memset(((conn_track_uc_external_cfg) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(conn_track_uc_external_cfg)).conn_track_uc_external_table_addr_lsb = ((val) & ((4294967295 as u32)));
}

// source line 3559
unsafe extern "C" fn ipareg_construct_conn_track_uc_local_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut conn_track_uc_local_cfg: *mut ipahal_reg_conn_track_uc_local_cfg = ((fields) as *mut ipahal_reg_conn_track_uc_local_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((*(conn_track_uc_local_cfg)).conn_track_uc_local_table_addr_lsb) & ((4294967295 as u32))))); *__lp = __nv; __nv };
}

// source line 3571
unsafe extern "C" fn ipareg_parse_conn_track_uc_local_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut conn_track_uc_local_cfg: *mut ipahal_reg_conn_track_uc_local_cfg = ((fields) as *mut ipahal_reg_conn_track_uc_local_cfg);
    memset(((conn_track_uc_local_cfg) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(conn_track_uc_local_cfg)).conn_track_uc_local_table_addr_lsb = ((val) & ((4294967295 as u32)));
}

// source line 3584
unsafe extern "C" fn ipareg_construct_conn_track_uc_shared_cfg(mut reg: u32, mut fields: *const core::ffi::c_void, mut val: *mut u32) {
    let mut conn_track_uc_shared_cfg: *mut ipahal_reg_conn_track_uc_shared_cfg = ((fields) as *mut ipahal_reg_conn_track_uc_shared_cfg);
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((*(conn_track_uc_shared_cfg)).conn_track_uc_local_table_addr_msb) as i32)) << (((16 as i32)) as u32))) as u32)) & ((4294901760 as u32))))); *__lp = __nv; __nv };
    { let __lp = (val) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((*(conn_track_uc_shared_cfg)).conn_track_uc_external_table_addr_msb) as i32)) & ((65535 as i32)))) as u32))); *__lp = __nv; __nv };
}

// source line 3601
unsafe extern "C" fn ipareg_parse_conn_track_uc_shared_cfg(mut reg: u32, mut fields: *mut core::ffi::c_void, mut val: u32) {
    let mut conn_track_uc_shared_cfg: *mut ipahal_reg_conn_track_uc_shared_cfg = ((fields) as *mut ipahal_reg_conn_track_uc_shared_cfg);
    memset(((conn_track_uc_shared_cfg) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (*(conn_track_uc_shared_cfg)).conn_track_uc_local_table_addr_msb = ((((((val) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) as u16);
    (*(conn_track_uc_shared_cfg)).conn_track_uc_external_table_addr_msb = ((((val) & ((((65535 as i32)) as u32)))) as u16);
}

// source line 5328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_print_all_regs(mut print_to_dmesg: bool) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut reg: *mut ipahal_reg_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_reg_obj);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Printing all registers for ipa_hw_type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_print_all_regs\0".as_ptr()) as *const u8), (5334 as i32), (*(ipahal_ctx)).hw_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Printing all registers for ipa_hw_type %d\n\0".as_ptr()) as *const u8), ((b"ipahal_print_all_regs\0".as_ptr()) as *const u8), (5334 as i32), (*(ipahal_ctx)).hw_type);
            }
        }
    }
    if (((((*(ipahal_ctx)).hw_type) < ((((14 as i32)) as u32)))) || ((((*(ipahal_ctx)).hw_type) >= ((((26 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_print_all_regs\0".as_ptr()) as *const u8), (5338 as i32), (*(ipahal_ctx)).hw_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_print_all_regs\0".as_ptr()) as *const u8), (5338 as i32), (*(ipahal_ctx)).hw_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_print_all_regs\0".as_ptr()) as *const u8), (5338 as i32), (*(ipahal_ctx)).hw_type);
                }
            }
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((166 as i32)))) { break '__kf_loop_1; }
            reg = (((((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((i) as isize))) as *mut ipahal_reg_obj);
            if (((*(reg)).offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
                continue '__kf_loop_1;
            }
            if (!((*(reg)).en_print)) {
                continue '__kf_loop_1;
            }
            j = (*(reg)).n_start;
            if ((((j) == ((*(reg)).n_end))) && ((((*(reg)).n_ofst) == ((0 as u32))))) {
                if print_to_dmesg {
                    { {
}
_printk(((b"\x013%s=0x%x\n\0".as_ptr()) as *const u8), ipahal_reg_name_str(((i) as u32)), ipahal_read_reg_n(((i) as u32), ((j) as u32))) };
                    {
                        if !((*(ipahal_ctx)).regdumpbuf).is_null() {
                            ipc_log_string((*(ipahal_ctx)).regdumpbuf, ((b" %s:%d %s=0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_print_all_regs\0".as_ptr()) as *const u8), (5358 as i32), ipahal_reg_name_str(((i) as u32)), ipahal_read_reg_n(((i) as u32), ((j) as u32)));
                        }
                    }
                } else {
                    if !((*(ipahal_ctx)).regdumpbuf).is_null() {
                        ipc_log_string((*(ipahal_ctx)).regdumpbuf, ((b" %s:%d %s=0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_print_all_regs\0".as_ptr()) as *const u8), (5362 as i32), ipahal_reg_name_str(((i) as u32)), ipahal_read_reg_n(((i) as u32), ((j) as u32)));
                    }
                }
            } else {
                {
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) <= ((*(reg)).n_end))) { break '__kf_loop_2; }
                        if print_to_dmesg {
                            { {
}
_printk(((b"\x013%s_%u=0x%x\n\0".as_ptr()) as *const u8), ipahal_reg_name_str(((i) as u32)), j, ipahal_read_reg_n(((i) as u32), ((j) as u32))) };
                            {
                                if !((*(ipahal_ctx)).regdumpbuf).is_null() {
                                    ipc_log_string((*(ipahal_ctx)).regdumpbuf, ((b" %s:%d %s_%u=0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_print_all_regs\0".as_ptr()) as *const u8), (5368 as i32), ipahal_reg_name_str(((i) as u32)), j, ipahal_read_reg_n(((i) as u32), ((j) as u32)));
                                }
                            }
                        } else {
                            if !((*(ipahal_ctx)).regdumpbuf).is_null() {
                                ipc_log_string((*(ipahal_ctx)).regdumpbuf, ((b" %s:%d %s_%u=0x%x\n\0".as_ptr()) as *const u8), ((b"ipahal_print_all_regs\0".as_ptr()) as *const u8), (5372 as i32), ipahal_reg_name_str(((i) as u32)), j, ipahal_read_reg_n(((i) as u32), ((j) as u32)));
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 5385
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_reg_init(mut ipa_hw_type: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut zero_obj: ipahal_reg_obj = core::mem::zeroed::<ipahal_reg_obj>();
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Entry - HW_TYPE=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5391 as i32), ipa_hw_type);
            }
        }
    }
    if ((((ipa_hw_type) < ((0 as u32)))) || (((ipa_hw_type) >= ((((26 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5394 as i32), ipa_hw_type) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5394 as i32), ipa_hw_type);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d invalid IPA HW type (%d)\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5394 as i32), ipa_hw_type);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (zero_obj))) as *mut ipahal_reg_obj)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    {
        i = (10 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (ipa_hw_type))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((166 as i32)))) { break '__kf_loop_2; }
                    if (!((memcmp((((((((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((j) as isize))) as *mut ipahal_reg_obj)) as *const core::ffi::c_void), (((((&raw mut (zero_obj))) as *mut ipahal_reg_obj)) as *const core::ffi::c_void), (40u64))) != 0)) {
                        memcpy((((((((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((j) as isize))) as *mut ipahal_reg_obj)) as *mut core::ffi::c_void), (((((((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset((i) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((j) as isize))) as *mut ipahal_reg_obj)) as *const core::ffi::c_void), (40u64));
                    } else {
                        if (((!((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((j) as isize))).offset) != 0))) && (((((((i).wrapping_add((1 as i32)))) < ((21 as i32)))) || (((j) != ((130 as i32))))))) {
                            {
                                { {
}
_printk(((b"\x013ipahal %s:%d reg=%s with zero offset ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5415 as i32), ipahal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32)))) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d reg=%s with zero offset ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5415 as i32), ipahal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d reg=%s with zero offset ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5415 as i32), ipahal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_146();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                        if (!((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((j) as isize))).construct).is_some())) {
                            {
                                { {
}
_printk(((b"\x013ipahal %s:%d reg=%s with NULL construct func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5421 as i32), ipahal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32)))) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d reg=%s with NULL construct func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5421 as i32), ipahal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d reg=%s with NULL construct func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5421 as i32), ipahal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_147();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                        }
                        if (!((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((j) as isize))).parse).is_some())) {
                            {
                                { {
}
_printk(((b"\x013ipahal %s:%d reg=%s with NULL parse func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5427 as i32), ipahal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32)))) };
                                {
                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d reg=%s with NULL parse func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5427 as i32), ipahal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                                {
                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d reg=%s with NULL parse func ipa_ver=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_init\0".as_ptr()) as *const u8), (5427 as i32), ipahal_reg_name_str(((j) as u32)), ((i).wrapping_add((1 as i32))));
                                    }
                                }
                            }
                            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_148();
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

// source line 5441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_reg_name_str(mut reg_name: u32) -> *const u8 {
    if ((((reg_name) < ((0 as u32)))) || (((reg_name) >= ((((166 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d requested name of invalid reg=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_name_str\0".as_ptr()) as *const u8), (5444 as i32), reg_name) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d requested name of invalid reg=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_name_str\0".as_ptr()) as *const u8), (5444 as i32), reg_name);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d requested name of invalid reg=%d\n\0".as_ptr()) as *const u8), ((b"ipahal_reg_name_str\0".as_ptr()) as *const u8), (5444 as i32), reg_name);
                }
            }
        }
        return ((b"Invalid Register\0".as_ptr()) as *const u8);
    }
    return (*((((&raw mut (ipareg_name_to_str))) as *mut *const u8)).wrapping_offset((reg_name) as isize));
}

// source line 5454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_read_reg_n(mut reg: u32, mut n: u32) -> u32 {
    let mut offset: u32 = 0 as u32;
    if ((reg) >= ((((166 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n\0".as_ptr()) as *const u8), (5459 as i32), reg) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n\0".as_ptr()) as *const u8), (5459 as i32), reg);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n\0".as_ptr()) as *const u8), (5459 as i32), reg);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_149();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d read from %s n=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n\0".as_ptr()) as *const u8), (5465 as i32), ipahal_reg_name_str(reg), n);
            }
        }
    }
    offset = ((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n\0".as_ptr()) as *const u8), (5470 as i32), ipahal_reg_name_str(reg)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n\0".as_ptr()) as *const u8), (5470 as i32), ipahal_reg_name_str(reg));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n\0".as_ptr()) as *const u8), (5470 as i32), ipahal_reg_name_str(reg));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_150();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    return ioread32(((((((*(ipahal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 5481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_read_ep_reg(mut reg: u32, mut ep_num: u32) -> u32 {
    return ipahal_read_reg_n(reg, ((ep_num) >> (((5 as i32)) as u32)));
}

// source line 5489
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_test_ep_bit(mut reg_val: u32, mut ep_num: u32) -> bool {
    return (!((!((((reg_val) & ((((((1 as i32)) << ((((ep_num).wrapping_sub(((((ep_num) >> (((5 as i32)) as u32))) << (((5 as i32)) as u32))))) as u32))) as u32)))) != 0))));
}

// source line 5497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_ep_bit(mut ep_num: u32) -> u32 {
    return (((((1 as i32)) << ((((ep_num).wrapping_sub(((((ep_num) >> (((5 as i32)) as u32))) << (((5 as i32)) as u32))))) as u32))) as u32);
}

// source line 5506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_ep_reg_idx(mut ep_num: u32) -> u32 {
    return ((ep_num) >> (((5 as i32)) as u32));
}

// source line 5515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_read_reg_mn(mut reg: u32, mut m: u32, mut n: u32) -> u32 {
    let mut offset: u32 = 0 as u32;
    if ((reg) >= ((((166 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_mn\0".as_ptr()) as *const u8), (5520 as i32), reg) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_mn\0".as_ptr()) as *const u8), (5520 as i32), reg);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_mn\0".as_ptr()) as *const u8), (5520 as i32), reg);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_151();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d read %s m=%u n=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_mn\0".as_ptr()) as *const u8), (5526 as i32), ipahal_reg_name_str(reg), m, n);
            }
        }
    }
    offset = ((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_mn\0".as_ptr()) as *const u8), (5530 as i32), ipahal_reg_name_str(reg)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_mn\0".as_ptr()) as *const u8), (5530 as i32), ipahal_reg_name_str(reg));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_mn\0".as_ptr()) as *const u8), (5530 as i32), ipahal_reg_name_str(reg));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_152();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).m_ofst).wrapping_mul(m))); offset = __nv; __nv };
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    return ioread32(((((((*(ipahal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 5543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_read_ep_reg_n(mut reg: u32, mut n: u32, mut ep_num: u32) -> u32 {
    return ipahal_read_reg_mn(reg, ((ep_num) >> (((5 as i32)) as u32)), n);
}

// source line 5551
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_write_reg_mn(mut reg: u32, mut m: u32, mut n: u32, mut val: u32) {
    let mut offset: u32 = 0 as u32;
    if ((reg) >= ((((166 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_mn\0".as_ptr()) as *const u8), (5556 as i32), reg) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_mn\0".as_ptr()) as *const u8), (5556 as i32), reg);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_mn\0".as_ptr()) as *const u8), (5556 as i32), reg);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_153();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d write to %s m=%u n=%u val=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_mn\0".as_ptr()) as *const u8), (5562 as i32), ipahal_reg_name_str(reg), m, n, val);
            }
        }
    }
    offset = ((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_mn\0".as_ptr()) as *const u8), (5566 as i32), ipahal_reg_name_str(reg)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_mn\0".as_ptr()) as *const u8), (5566 as i32), ipahal_reg_name_str(reg));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_mn\0".as_ptr()) as *const u8), (5566 as i32), ipahal_reg_name_str(reg));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_154();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).m_ofst).wrapping_mul(m))); offset = __nv; __nv };
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    iowrite32(val, ((((((*(ipahal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 5579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_write_ep_reg(mut reg: u32, mut ep_num: u32, mut val: u32) {
    ipahal_write_reg_n(reg, ((ep_num) >> (((5 as i32)) as u32)), val);
    return;
}

// source line 5587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_write_ep_reg_n(mut reg: u32, mut n: u32, mut ep_num: u32, mut val: u32) {
    ipahal_write_reg_mn(reg, ((ep_num) >> (((5 as i32)) as u32)), n, val);
    return;
}

// source line 5595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_read_reg_n_fields(mut reg: u32, mut n: u32, mut fields: *mut core::ffi::c_void) -> u32 {
    let mut val: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    if (!(!(fields).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5601 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5601 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input error fields\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5601 as i32));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_155();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    if ((reg) >= ((((166 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5607 as i32), reg) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5607 as i32), reg);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5607 as i32), reg);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_156();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d read from %s n=%u and parse it\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5613 as i32), ipahal_reg_name_str(reg), n);
            }
        }
    }
    offset = ((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5617 as i32), ipahal_reg_name_str(reg)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5617 as i32), ipahal_reg_name_str(reg));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Read access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_read_reg_n_fields\0".as_ptr()) as *const u8), (5617 as i32), ipahal_reg_name_str(reg));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_157();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    val = ioread32(((((((*(ipahal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    ((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).parse).unwrap_unchecked())(reg, fields, val);
    return val;
}

// source line 5631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_write_reg_n_fields(mut reg: u32, mut n: u32, mut fields: *const core::ffi::c_void) {
    let mut val: u32 = (0 as u32);
    let mut offset: u32 = 0 as u32;
    if (!(!(fields).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5638 as i32), fields) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5638 as i32), fields);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input error fields=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5638 as i32), fields);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_158();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    if ((reg) >= ((((166 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5644 as i32), reg) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5644 as i32), reg);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5644 as i32), reg);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_159();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d write to %s n=%u after constructing it\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5650 as i32), ipahal_reg_name_str(reg), n);
            }
        }
    }
    offset = ((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5654 as i32), ipahal_reg_name_str(reg)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5654 as i32), ipahal_reg_name_str(reg));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Write access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_write_reg_n_fields\0".as_ptr()) as *const u8), (5654 as i32), ipahal_reg_name_str(reg));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_160();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return;
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    ((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).construct).unwrap_unchecked())(reg, fields, (((&raw mut (val))) as *mut u32));
    iowrite32(val, ((((((*(ipahal_ctx)).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 5667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_reg_mn_ofst(mut reg: u32, mut m: u32, mut n: u32) -> u32 {
    let mut offset: u32 = 0 as u32;
    if ((reg) >= ((((166 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_get_reg_mn_ofst\0".as_ptr()) as *const u8), (5672 as i32), reg) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_get_reg_mn_ofst\0".as_ptr()) as *const u8), (5672 as i32), reg);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Invalid register reg=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_get_reg_mn_ofst\0".as_ptr()) as *const u8), (5672 as i32), reg);
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_161();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d get offset of %s m=%u n=%u\n\0".as_ptr()) as *const u8), ((b"ipahal_get_reg_mn_ofst\0".as_ptr()) as *const u8), (5678 as i32), ipahal_reg_name_str(reg), m, n);
            }
        }
    }
    offset = ((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).offset;
    if ((offset) == (((((1 as i32)).wrapping_neg()) as u32))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_get_reg_mn_ofst\0".as_ptr()) as *const u8), (5682 as i32), ipahal_reg_name_str(reg)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_get_reg_mn_ofst\0".as_ptr()) as *const u8), (5682 as i32), ipahal_reg_name_str(reg));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Access to obsolete reg=%s\n\0".as_ptr()) as *const u8), ((b"ipahal_get_reg_mn_ofst\0".as_ptr()) as *const u8), (5682 as i32), ipahal_reg_name_str(reg));
                }
            }
        }
        { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipahal_reg_162();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        return ((((1 as i32)).wrapping_neg()) as u32);
    }
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).m_ofst).wrapping_mul(m))); offset = __nv; __nv };
    { let __old = offset; let __nv = __old.wrapping_add(((((*((((((((&raw mut (ipahal_reg_objs))) as *mut [ipahal_reg_obj; 166])).wrapping_offset(((*(ipahal_ctx)).hw_type) as isize))) as *mut ipahal_reg_obj)).wrapping_offset((reg) as isize))).n_ofst).wrapping_mul(n))); offset = __nv; __nv };
    return offset;
}

// source line 5696
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_ep_reg_offset(mut reg: u32, mut ep_num: u32) -> u32 {
    return ipahal_get_reg_mn_ofst(reg, (0 as u32), ((ep_num) >> (((5 as i32)) as u32)));
}

// source line 5704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_reg_nk_offset(mut reg: u32, mut n: u32, mut k: u32) -> u32 {
    return ipahal_get_reg_mn_ofst(reg, k, n);
}

// source line 5709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_reg_base() -> u32 {
    if (((!(!(ipahal_ctx).is_null()))) || ((((*(ipahal_ctx)).ipa_cfg_offset) == ((0 as u32))))) {
        return (((262144 as i32)) as u32);
    } else {
        return (*(ipahal_ctx)).ipa_cfg_offset;
    }
    0 as u32
}

// source line 5728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_aggr_force_close_valmask(mut ep_idx: i32, mut valmask: *mut ipahal_reg_valmask) {
    let mut shft: u32 = (0 as u32);
    let mut bmsk: u32 = (0 as u32);
    if (!(!(valmask).is_null())) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input error\n\0".as_ptr()) as *const u8), ((b"ipahal_get_aggr_force_close_valmask\0".as_ptr()) as *const u8), (5735 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input error\n\0".as_ptr()) as *const u8), ((b"ipahal_get_aggr_force_close_valmask\0".as_ptr()) as *const u8), (5735 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input error\n\0".as_ptr()) as *const u8), ((b"ipahal_get_aggr_force_close_valmask\0".as_ptr()) as *const u8), (5735 as i32));
                }
            }
        }
        return;
    }
    memset(((valmask) as *mut core::ffi::c_void), (0 as i32), (8u64));
    if (((*(ipahal_ctx)).hw_type) <= ((((11 as i32)) as u32))) {
        shft = (0 as u32);
        bmsk = (((1073741823 as i32)) as u32);
    } else {
        if (((*(ipahal_ctx)).hw_type) <= ((((13 as i32)) as u32))) {
            shft = (0 as u32);
            bmsk = (((1048575 as i32)) as u32);
        } else {
            if (((*(ipahal_ctx)).hw_type) <= ((((15 as i32)) as u32))) {
                shft = (0 as u32);
                bmsk = (((8388607 as i32)) as u32);
            } else {
                if (((*(ipahal_ctx)).hw_type) <= ((((16 as i32)) as u32))) {
                    shft = (0 as u32);
                    bmsk = (((131071 as i32)) as u32);
                } else {
                    if (((*(ipahal_ctx)).hw_type) <= ((((17 as i32)) as u32))) {
                        shft = (0 as u32);
                        bmsk = (((2147483647 as i32)) as u32);
                    } else {
                        if (((*(ipahal_ctx)).hw_type) <= ((((19 as i32)) as u32))) {
                            shft = (0 as u32);
                            bmsk = (((8388607 as i32)) as u32);
                        } else {
                            if (((*(ipahal_ctx)).hw_type) <= ((((24 as i32)) as u32))) {
                                let mut reg_idx: u8 = 0 as u8;
                                shft = (0 as u32);
                                reg_idx = ((((ep_idx) >> (((5 as i32)) as u32))) as u8);
                                bmsk = (if (((reg_idx) as i32)) != 0 { (((15 as i32)) as u32) } else { (4294967295 as u32) });
                            } else {
                                {
                                    { {
}
_printk(((b"\x013ipahal %s:%d unknown ipa ver %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_aggr_force_close_valmask\0".as_ptr()) as *const u8), (5780 as i32), (*(ipahal_ctx)).hw_type) };
                                    {
                                        if !(ipa3_get_ipc_logbuf()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d unknown ipa ver %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_aggr_force_close_valmask\0".as_ptr()) as *const u8), (5780 as i32), (*(ipahal_ctx)).hw_type);
                                        }
                                    }
                                    {
                                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d unknown ipa ver %d\n\0".as_ptr()) as *const u8), ((b"ipahal_get_aggr_force_close_valmask\0".as_ptr()) as *const u8), (5780 as i32), (*(ipahal_ctx)).hw_type);
                                        }
                                    }
                                }
                                ipa_assert();
                                return;
                            }
                        }
                    }
                }
            }
        }
    }
    { let __lp = ((&raw mut (*(valmask)).val)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((((((1 as i32)) << ((((ep_idx).wrapping_sub(((((ep_idx) >> (((5 as i32)) as u32))) << (((5 as i32)) as u32))))) as u32))) << ((shft) as u32))) as u32)) & (bmsk)))); *__lp = __nv; __nv };
    (*(valmask)).mask = bmsk;
}

// source line 5791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_fltrt_hash_flush_valmask(mut flush: *mut ipahal_reg_fltrt_hash_flush, mut valmask: *mut ipahal_reg_valmask) {
    if (((!(!(flush).is_null()))) || ((!(!(valmask).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input error: flush=%pK ; valmask=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_get_fltrt_hash_flush_valmask\0".as_ptr()) as *const u8), (5797 as i32), flush, valmask) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input error: flush=%pK ; valmask=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_get_fltrt_hash_flush_valmask\0".as_ptr()) as *const u8), (5797 as i32), flush, valmask);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input error: flush=%pK ; valmask=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_get_fltrt_hash_flush_valmask\0".as_ptr()) as *const u8), (5797 as i32), flush, valmask);
                }
            }
        }
        return;
    }
    memset(((valmask) as *mut core::ffi::c_void), (0 as i32), (8u64));
    if (*(flush)).v6_rt {
        { let __lp = ((&raw mut (*(valmask)).val)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (*(flush)).v6_flt {
        { let __lp = ((&raw mut (*(valmask)).val)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (*(flush)).v4_rt {
        { let __lp = ((&raw mut (*(valmask)).val)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (*(flush)).v4_flt {
        { let __lp = ((&raw mut (*(valmask)).val)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
    }
    (*(valmask)).mask = (*(valmask)).val;
}

// source line 5819
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipahal_get_fltrt_cache_flush_valmask(mut flush: *mut ipahal_reg_fltrt_cache_flush, mut valmask: *mut ipahal_reg_valmask) {
    if (((!(!(flush).is_null()))) || ((!(!(valmask).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipahal %s:%d Input error: flush=%pK ; valmask=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_get_fltrt_cache_flush_valmask\0".as_ptr()) as *const u8), (5825 as i32), flush, valmask) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipahal %s:%d Input error: flush=%pK ; valmask=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_get_fltrt_cache_flush_valmask\0".as_ptr()) as *const u8), (5825 as i32), flush, valmask);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipahal %s:%d Input error: flush=%pK ; valmask=%pK\n\0".as_ptr()) as *const u8), ((b"ipahal_get_fltrt_cache_flush_valmask\0".as_ptr()) as *const u8), (5825 as i32), flush, valmask);
                }
            }
        }
        return;
    }
    memset(((valmask) as *mut core::ffi::c_void), (0 as i32), (8u64));
    if (*(flush)).rt {
        { let __lp = ((&raw mut (*(valmask)).val)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (*(flush)).flt {
        { let __lp = ((&raw mut (*(valmask)).val)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    }
    (*(valmask)).mask = (*(valmask)).val;
}

