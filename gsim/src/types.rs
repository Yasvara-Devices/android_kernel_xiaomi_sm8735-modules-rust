// Auto-generated types (Clang-verified ABI layouts + compile-time layout oracle)
#![allow(unused_imports, dead_code)]
use core::ffi::c_void;

// enum gsi_ch_cmd_opcode
pub const GSI_CH_ALLOCATE: u32 = 0 as u32;
pub const GSI_CH_START: u32 = 1 as u32;
pub const GSI_CH_STOP: u32 = 2 as u32;
pub const GSI_CH_RESET: u32 = 9 as u32;
pub const GSI_CH_DE_ALLOC: u32 = 10 as u32;
pub const GSI_CH_DB_STOP: u32 = 11 as u32;

// enum gsi_chan_err
pub const GSI_CHAN_INVALID_TRE_ERR: u32 = 0 as u32;
pub const GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR: u32 = 1 as u32;
pub const GSI_CHAN_OUT_OF_BUFFERS_ERR: u32 = 2 as u32;
pub const GSI_CHAN_OUT_OF_RESOURCES_ERR: u32 = 3 as u32;
pub const GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR: u32 = 4 as u32;
pub const GSI_CHAN_HWO_1_ERR: u32 = 5 as u32;

// enum gsi_chan_evt
pub const GSI_CHAN_EVT_INVALID: u32 = 0 as u32;
pub const GSI_CHAN_EVT_SUCCESS: u32 = 1 as u32;
pub const GSI_CHAN_EVT_EOT: u32 = 2 as u32;
pub const GSI_CHAN_EVT_OVERFLOW: u32 = 3 as u32;
pub const GSI_CHAN_EVT_EOB: u32 = 4 as u32;
pub const GSI_CHAN_EVT_OOB: u32 = 5 as u32;
pub const GSI_CHAN_EVT_DB_MODE: u32 = 6 as u32;
pub const GSI_CHAN_EVT_UNDEFINED: u32 = 16 as u32;
pub const GSI_CHAN_EVT_RE_ERROR: u32 = 17 as u32;

// enum gsi_chan_mode
pub const GSI_CHAN_MODE_CALLBACK: u32 = 0 as u32;
pub const GSI_CHAN_MODE_POLL: u32 = 1 as u32;

// enum gsi_chan_prot
pub const GSI_CHAN_PROT_MHI: u32 = 0 as u32;
pub const GSI_CHAN_PROT_XHCI: u32 = 1 as u32;
pub const GSI_CHAN_PROT_GPI: u32 = 2 as u32;
pub const GSI_CHAN_PROT_XDCI: u32 = 3 as u32;
pub const GSI_CHAN_PROT_WDI2: u32 = 4 as u32;
pub const GSI_CHAN_PROT_GCI: u32 = 5 as u32;
pub const GSI_CHAN_PROT_WDI3: u32 = 6 as u32;
pub const GSI_CHAN_PROT_MHIP: u32 = 7 as u32;
pub const GSI_CHAN_PROT_AQC: u32 = 8 as u32;
pub const GSI_CHAN_PROT_11AD: u32 = 9 as u32;
pub const GSI_CHAN_PROT_MHIC: u32 = 10 as u32;
pub const GSI_CHAN_PROT_QDSS: u32 = 11 as u32;
pub const GSI_CHAN_PROT_RTK: u32 = 12 as u32;
pub const GSI_CHAN_PROT_NTN: u32 = 13 as u32;
pub const GSI_CHAN_PROT_WDI3_V2: u32 = 15 as u32;

// enum gsi_chan_ring_elem_size
pub const GSI_CHAN_RE_SIZE_4B: u32 = 4 as u32;
pub const GSI_CHAN_RE_SIZE_8B: u32 = 8 as u32;
pub const GSI_CHAN_RE_SIZE_16B: u32 = 16 as u32;
pub const GSI_CHAN_RE_SIZE_32B: u32 = 32 as u32;
pub const GSI_CHAN_RE_SIZE_64B: u32 = 64 as u32;

// enum gsi_chan_state
pub const GSI_CHAN_STATE_NOT_ALLOCATED: u32 = 0 as u32;
pub const GSI_CHAN_STATE_ALLOCATED: u32 = 1 as u32;
pub const GSI_CHAN_STATE_STARTED: u32 = 2 as u32;
pub const GSI_CHAN_STATE_STOPPED: u32 = 3 as u32;
pub const GSI_CHAN_STATE_STOP_IN_PROC: u32 = 4 as u32;
pub const GSI_CHAN_STATE_FLOW_CONTROL: u32 = 5 as u32;
pub const GSI_CHAN_STATE_ERROR: u32 = 15 as u32;

// enum gsi_chan_use_db_eng
pub const GSI_CHAN_DIRECT_MODE: u32 = 0 as u32;
pub const GSI_CHAN_DB_MODE: u32 = 1 as u32;

// enum gsi_err_type
pub const GSI_ERR_TYPE_GLOB: u32 = 1 as u32;
pub const GSI_ERR_TYPE_CHAN: u32 = 2 as u32;
pub const GSI_ERR_TYPE_EVT: u32 = 3 as u32;

// enum gsi_evt_ch_cmd_opcode
pub const GSI_EVT_ALLOCATE: u32 = 0 as u32;
pub const GSI_EVT_RESET: u32 = 9 as u32;
pub const GSI_EVT_DE_ALLOC: u32 = 10 as u32;

// enum gsi_evt_chtype
pub const GSI_EVT_CHTYPE_MHI_EV: u32 = 0 as u32;
pub const GSI_EVT_CHTYPE_XHCI_EV: u32 = 1 as u32;
pub const GSI_EVT_CHTYPE_GPI_EV: u32 = 2 as u32;
pub const GSI_EVT_CHTYPE_XDCI_EV: u32 = 3 as u32;
pub const GSI_EVT_CHTYPE_WDI2_EV: u32 = 4 as u32;
pub const GSI_EVT_CHTYPE_GCI_EV: u32 = 5 as u32;
pub const GSI_EVT_CHTYPE_WDI3_EV: u32 = 6 as u32;
pub const GSI_EVT_CHTYPE_MHIP_EV: u32 = 7 as u32;
pub const GSI_EVT_CHTYPE_AQC_EV: u32 = 8 as u32;
pub const GSI_EVT_CHTYPE_11AD_EV: u32 = 9 as u32;
pub const GSI_EVT_CHTYPE_RTK_EV: u32 = 12 as u32;
pub const GSI_EVT_CHTYPE_NTN_EV: u32 = 13 as u32;
pub const GSI_EVT_CHTYPE_WDI3_V2_EV: u32 = 15 as u32;

// enum gsi_evt_err
pub const GSI_EVT_OUT_OF_BUFFERS_ERR: u32 = 0 as u32;
pub const GSI_EVT_OUT_OF_RESOURCES_ERR: u32 = 1 as u32;
pub const GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR: u32 = 2 as u32;
pub const GSI_EVT_EVT_RING_EMPTY_ERR: u32 = 3 as u32;

// enum gsi_evt_ring_elem_size
pub const GSI_EVT_RING_RE_SIZE_4B: u32 = 4 as u32;
pub const GSI_EVT_RING_RE_SIZE_8B: u32 = 8 as u32;
pub const GSI_EVT_RING_RE_SIZE_16B: u32 = 16 as u32;
pub const GSI_EVT_RING_RE_SIZE_32B: u32 = 32 as u32;

// enum gsi_evt_ring_state
pub const GSI_EVT_RING_STATE_NOT_ALLOCATED: u32 = 0 as u32;
pub const GSI_EVT_RING_STATE_ALLOCATED: u32 = 1 as u32;
pub const GSI_EVT_RING_STATE_ERROR: u32 = 15 as u32;

// enum gsi_generic_ee_cmd_opcode
pub const GSI_GEN_EE_CMD_HALT_CHANNEL: u32 = 1 as u32;
pub const GSI_GEN_EE_CMD_ALLOC_CHANNEL: u32 = 2 as u32;
pub const GSI_GEN_EE_CMD_ENABLE_FLOW_CHANNEL: u32 = 3 as u32;
pub const GSI_GEN_EE_CMD_DISABLE_FLOW_CHANNEL: u32 = 4 as u32;
pub const GSI_GEN_EE_CMD_QUERY_FLOW_CHANNEL: u32 = 5 as u32;

// enum gsi_intr_type
pub const GSI_INTR_MSI: u32 = 0 as u32;
pub const GSI_INTR_IRQ: u32 = 1 as u32;

// enum gsi_max_prefetch
pub const GSI_ONE_PREFETCH_SEG: u32 = 0 as u32;
pub const GSI_TWO_PREFETCH_SEG: u32 = 1 as u32;

// enum gsi_per_evt
pub const GSI_PER_EVT_GLOB_ERROR: u32 = 0 as u32;
pub const GSI_PER_EVT_GLOB_GP1: u32 = 1 as u32;
pub const GSI_PER_EVT_GLOB_GP2: u32 = 2 as u32;
pub const GSI_PER_EVT_GLOB_GP3: u32 = 3 as u32;
pub const GSI_PER_EVT_GENERAL_BREAK_POINT: u32 = 4 as u32;
pub const GSI_PER_EVT_GENERAL_BUS_ERROR: u32 = 5 as u32;
pub const GSI_PER_EVT_GENERAL_CMD_FIFO_OVERFLOW: u32 = 6 as u32;
pub const GSI_PER_EVT_GENERAL_MCS_STACK_OVERFLOW: u32 = 7 as u32;

// enum gsi_prefetch_mode
pub const GSI_USE_PREFETCH_BUFS: u32 = 0 as u32;
pub const GSI_ESCAPE_BUF_ONLY: u32 = 1 as u32;
pub const GSI_SMART_PRE_FETCH: u32 = 2 as u32;
pub const GSI_FREE_PRE_FETCH: u32 = 3 as u32;

// enum gsi_ver
pub const GSI_VER_ERR: u32 = 0 as u32;
pub const GSI_VER_1_0: u32 = 1 as u32;
pub const GSI_VER_1_2: u32 = 2 as u32;
pub const GSI_VER_1_3: u32 = 3 as u32;
pub const GSI_VER_2_0: u32 = 4 as u32;
pub const GSI_VER_2_2: u32 = 5 as u32;
pub const GSI_VER_2_5: u32 = 6 as u32;
pub const GSI_VER_2_7: u32 = 7 as u32;
pub const GSI_VER_2_9: u32 = 8 as u32;
pub const GSI_VER_2_11: u32 = 9 as u32;
pub const GSI_VER_3_0: u32 = 10 as u32;
pub const GSI_VER_5_2: u32 = 11 as u32;
pub const GSI_VER_5_5: u32 = 12 as u32;
pub const GSI_VER_6_0: u32 = 13 as u32;
pub const GSI_VER_MAX: u32 = 14 as u32;

// enum gsi_xfer_elem_type
pub const GSI_XFER_ELEM_DATA: u32 = 0 as u32;
pub const GSI_XFER_ELEM_IMME_CMD: u32 = 1 as u32;
pub const GSI_XFER_ELEM_NOP: u32 = 2 as u32;

// enum gsihal_reg_name
pub const GSI_EE_n_CNTXT_TYPE_IRQ_MSK: u32 = 0 as u32;
pub const GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_MSK: u32 = 1 as u32;
pub const GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_MSK: u32 = 2 as u32;
pub const GSI_EE_n_CNTXT_SRC_IEOB_IRQ_MSK: u32 = 3 as u32;
pub const GSI_EE_n_CNTXT_GLOB_IRQ_EN: u32 = 4 as u32;
pub const GSI_EE_n_CNTXT_GSI_IRQ_EN: u32 = 5 as u32;
pub const GSI_EE_n_CNTXT_TYPE_IRQ: u32 = 6 as u32;
pub const GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ: u32 = 7 as u32;
pub const GSI_EE_n_GSI_CH_k_CNTXT_0: u32 = 8 as u32;
pub const GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_CLR: u32 = 9 as u32;
pub const GSI_EE_n_CNTXT_SRC_EV_CH_IRQ: u32 = 10 as u32;
pub const GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_CLR: u32 = 11 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_0: u32 = 12 as u32;
pub const GSI_EE_n_CNTXT_GLOB_IRQ_STTS: u32 = 13 as u32;
pub const GSI_EE_n_ERROR_LOG: u32 = 14 as u32;
pub const GSI_EE_n_ERROR_LOG_CLR: u32 = 15 as u32;
pub const GSI_EE_n_CNTXT_GLOB_IRQ_CLR: u32 = 16 as u32;
pub const GSI_EE_n_EV_CH_k_DOORBELL_0: u32 = 17 as u32;
pub const GSI_EE_n_GSI_CH_k_DOORBELL_0: u32 = 18 as u32;
pub const GSI_EE_n_CNTXT_SRC_IEOB_IRQ: u32 = 19 as u32;
pub const GSI_EE_n_CNTXT_SRC_IEOB_IRQ_CLR: u32 = 20 as u32;
pub const GSI_INTER_EE_n_SRC_GSI_CH_IRQ: u32 = 21 as u32;
pub const GSI_INTER_EE_n_SRC_GSI_CH_IRQ_CLR: u32 = 22 as u32;
pub const GSI_INTER_EE_n_SRC_EV_CH_IRQ: u32 = 23 as u32;
pub const GSI_INTER_EE_n_SRC_EV_CH_IRQ_CLR: u32 = 24 as u32;
pub const GSI_EE_n_CNTXT_GSI_IRQ_STTS: u32 = 25 as u32;
pub const GSI_EE_n_CNTXT_GSI_IRQ_CLR: u32 = 26 as u32;
pub const GSI_EE_n_GSI_HW_PARAM: u32 = 27 as u32;
pub const GSI_EE_n_GSI_HW_PARAM_0: u32 = 28 as u32;
pub const GSI_EE_n_GSI_HW_PARAM_2: u32 = 29 as u32;
pub const GSI_EE_n_GSI_HW_PARAM_4: u32 = 30 as u32;
pub const GSI_EE_n_GSI_SW_VERSION: u32 = 31 as u32;
pub const GSI_EE_n_CNTXT_INTSET: u32 = 32 as u32;
pub const GSI_EE_n_CNTXT_MSI_BASE_LSB: u32 = 33 as u32;
pub const GSI_EE_n_CNTXT_MSI_BASE_MSB: u32 = 34 as u32;
pub const GSI_EE_n_GSI_STATUS: u32 = 35 as u32;
pub const GSI_EE_n_CNTXT_SCRATCH_0: u32 = 36 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_1: u32 = 37 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_2: u32 = 38 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_3: u32 = 39 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_8: u32 = 40 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_9: u32 = 41 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_10: u32 = 42 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_11: u32 = 43 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_12: u32 = 44 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_13: u32 = 45 as u32;
pub const GSI_EE_n_EV_CH_k_DOORBELL_1: u32 = 46 as u32;
pub const GSI_EE_n_EV_CH_CMD: u32 = 47 as u32;
pub const GSI_EE_n_EV_CH_k_SCRATCH_0: u32 = 48 as u32;
pub const GSI_EE_n_EV_CH_k_SCRATCH_1: u32 = 49 as u32;
pub const GSI_EE_n_GSI_CH_k_DOORBELL_1: u32 = 50 as u32;
pub const GSI_EE_n_GSI_CH_k_QOS: u32 = 51 as u32;
pub const GSI_EE_n_GSI_CH_k_CNTXT_1: u32 = 52 as u32;
pub const GSI_EE_n_GSI_CH_k_CNTXT_2: u32 = 53 as u32;
pub const GSI_EE_n_GSI_CH_k_CNTXT_3: u32 = 54 as u32;
pub const GSI_EE_n_GSI_CH_CMD: u32 = 55 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_0: u32 = 56 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_1: u32 = 57 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_2: u32 = 58 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_3: u32 = 59 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_4: u32 = 60 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_5: u32 = 61 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_6: u32 = 62 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_7: u32 = 63 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_8: u32 = 64 as u32;
pub const GSI_EE_n_GSI_CH_k_SCRATCH_9: u32 = 65 as u32;
pub const GSI_EE_n_GSI_CH_k_CNTXT_4: u32 = 66 as u32;
pub const GSI_EE_n_GSI_CH_k_CNTXT_5: u32 = 67 as u32;
pub const GSI_EE_n_GSI_CH_k_CNTXT_6: u32 = 68 as u32;
pub const GSI_EE_n_GSI_CH_k_CNTXT_7: u32 = 69 as u32;
pub const GSI_EE_n_GSI_CH_k_CNTXT_8: u32 = 70 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_4: u32 = 71 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_5: u32 = 72 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_6: u32 = 73 as u32;
pub const GSI_EE_n_EV_CH_k_CNTXT_7: u32 = 74 as u32;
pub const GSI_GSI_IRAM_PTR_CH_CMD: u32 = 75 as u32;
pub const GSI_GSI_IRAM_PTR_CH_DB: u32 = 76 as u32;
pub const GSI_GSI_IRAM_PTR_CH_DIS_COMP: u32 = 77 as u32;
pub const GSI_GSI_IRAM_PTR_CH_EMPTY: u32 = 78 as u32;
pub const GSI_GSI_IRAM_PTR_EE_GENERIC_CMD: u32 = 79 as u32;
pub const GSI_GSI_IRAM_PTR_EVENT_GEN_COMP: u32 = 80 as u32;
pub const GSI_GSI_IRAM_PTR_INT_MOD_STOPPED: u32 = 81 as u32;
pub const GSI_GSI_IRAM_PTR_PERIPH_IF_TLV_IN_0: u32 = 82 as u32;
pub const GSI_GSI_IRAM_PTR_PERIPH_IF_TLV_IN_2: u32 = 83 as u32;
pub const GSI_GSI_IRAM_PTR_PERIPH_IF_TLV_IN_1: u32 = 84 as u32;
pub const GSI_GSI_IRAM_PTR_NEW_RE: u32 = 85 as u32;
pub const GSI_GSI_IRAM_PTR_READ_ENG_COMP: u32 = 86 as u32;
pub const GSI_GSI_IRAM_PTR_TIMER_EXPIRED: u32 = 87 as u32;
pub const GSI_GSI_IRAM_PTR_EV_DB: u32 = 88 as u32;
pub const GSI_GSI_IRAM_PTR_UC_GP_INT: u32 = 89 as u32;
pub const GSI_GSI_IRAM_PTR_WRITE_ENG_COMP: u32 = 90 as u32;
pub const GSI_GSI_IRAM_PTR_TLV_CH_NOT_FULL: u32 = 91 as u32;
pub const GSI_IC_DISABLE_CHNL_BCK_PRS_LSB: u32 = 92 as u32;
pub const GSI_IC_DISABLE_CHNL_BCK_PRS_MSB: u32 = 93 as u32;
pub const GSI_IC_GEN_EVNT_BCK_PRS_LSB: u32 = 94 as u32;
pub const GSI_IC_GEN_EVNT_BCK_PRS_MSB: u32 = 95 as u32;
pub const GSI_IC_GEN_INT_BCK_PRS_LSB: u32 = 96 as u32;
pub const GSI_IC_GEN_INT_BCK_PRS_MSB: u32 = 97 as u32;
pub const GSI_IC_STOP_INT_MOD_BCK_PRS_LSB: u32 = 98 as u32;
pub const GSI_IC_STOP_INT_MOD_BCK_PRS_MSB: u32 = 99 as u32;
pub const GSI_IC_PROCESS_DESC_BCK_PRS_LSB: u32 = 100 as u32;
pub const GSI_IC_PROCESS_DESC_BCK_PRS_MSB: u32 = 101 as u32;
pub const GSI_IC_TLV_STOP_BCK_PRS_LSB: u32 = 102 as u32;
pub const GSI_IC_TLV_STOP_BCK_PRS_MSB: u32 = 103 as u32;
pub const GSI_IC_TLV_RESET_BCK_PRS_LSB: u32 = 104 as u32;
pub const GSI_IC_TLV_RESET_BCK_PRS_MSB: u32 = 105 as u32;
pub const GSI_IC_RGSTR_TIMER_BCK_PRS_LSB: u32 = 106 as u32;
pub const GSI_IC_RGSTR_TIMER_BCK_PRS_MSB: u32 = 107 as u32;
pub const GSI_IC_READ_BCK_PRS_LSB: u32 = 108 as u32;
pub const GSI_IC_READ_BCK_PRS_MSB: u32 = 109 as u32;
pub const GSI_IC_WRITE_BCK_PRS_LSB: u32 = 110 as u32;
pub const GSI_IC_WRITE_BCK_PRS_MSB: u32 = 111 as u32;
pub const GSI_IC_UCONTROLLER_GPR_BCK_PRS_LSB: u32 = 112 as u32;
pub const GSI_IC_UCONTROLLER_GPR_BCK_PRS_MSB: u32 = 113 as u32;
pub const GSI_GSI_PERIPH_BASE_ADDR_MSB: u32 = 114 as u32;
pub const GSI_GSI_PERIPH_BASE_ADDR_LSB: u32 = 115 as u32;
pub const GSI_GSI_MCS_CFG: u32 = 116 as u32;
pub const GSI_GSI_CFG: u32 = 117 as u32;
pub const GSI_EE_n_GSI_EE_GENERIC_CMD: u32 = 118 as u32;
pub const GSI_MAP_EE_n_CH_k_VP_TABLE: u32 = 119 as u32;
pub const GSI_EE_n_GSI_CH_k_RE_FETCH_READ_PTR: u32 = 120 as u32;
pub const GSI_EE_n_GSI_CH_k_RE_FETCH_WRITE_PTR: u32 = 121 as u32;
pub const GSI_GSI_INST_RAM_n: u32 = 122 as u32;
pub const GSI_GSI_IRAM_PTR_MSI_DB: u32 = 123 as u32;
pub const GSI_GSI_IRAM_PTR_INT_NOTIFY_MCS: u32 = 124 as u32;
pub const GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_k: u32 = 125 as u32;
pub const GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_k: u32 = 126 as u32;
pub const GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_MSK_k: u32 = 127 as u32;
pub const GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_MSK_k: u32 = 128 as u32;
pub const GSI_EE_n_CNTXT_SRC_GSI_CH_IRQ_CLR_k: u32 = 129 as u32;
pub const GSI_EE_n_CNTXT_SRC_EV_CH_IRQ_CLR_k: u32 = 130 as u32;
pub const GSI_EE_n_CNTXT_SRC_IEOB_IRQ_k: u32 = 131 as u32;
pub const GSI_EE_n_CNTXT_SRC_IEOB_IRQ_MSK_k: u32 = 132 as u32;
pub const GSI_EE_n_CNTXT_SRC_IEOB_IRQ_CLR_k: u32 = 133 as u32;
pub const GSI_INTER_EE_n_SRC_GSI_CH_IRQ_k: u32 = 134 as u32;
pub const GSI_INTER_EE_n_SRC_GSI_CH_IRQ_CLR_k: u32 = 135 as u32;
pub const GSI_INTER_EE_n_SRC_EV_CH_IRQ_k: u32 = 136 as u32;
pub const GSI_INTER_EE_n_SRC_EV_CH_IRQ_CLR_k: u32 = 137 as u32;
pub const GSI_GSI_SHRAM_n: u32 = 138 as u32;
pub const GSI_GSI_MCS_PROFILING_BP_CNT_LSB: u32 = 139 as u32;
pub const GSI_GSI_MCS_PROFILING_BP_CNT_MSB: u32 = 140 as u32;
pub const GSI_GSI_MCS_PROFILING_BP_AND_PENDING_CNT_LSB: u32 = 141 as u32;
pub const GSI_GSI_MCS_PROFILING_BP_AND_PENDING_CNT_MSB: u32 = 142 as u32;
pub const GSI_GSI_MCS_PROFILING_MCS_BUSY_CNT_LSB: u32 = 143 as u32;
pub const GSI_GSI_MCS_PROFILING_MCS_BUSY_CNT_MSB: u32 = 144 as u32;
pub const GSI_GSI_MCS_PROFILING_MCS_IDLE_CNT_LSB: u32 = 145 as u32;
pub const GSI_GSI_MCS_PROFILING_MCS_IDLE_CNT_MSB: u32 = 146 as u32;
pub const GSI_EE_n_CH_k_CH_ALMST_EMPTY_THRSHOLD: u32 = 147 as u32;
pub const GSI_EE_n_GSI_DEBUG_PC_FOR_DEBUG: u32 = 148 as u32;
pub const GSI_EE_n_GSI_DEBUG_BUSY_REG: u32 = 149 as u32;
pub const GSI_REG_MAX: u32 = 150 as u32;

// enum ipa_usb_gsi_chan_dir
pub const CHAN_DIR_FROM_GSI: u32 = 0 as u32;
pub const CHAN_DIR_TO_GSI: u32 = 1 as u32;

// enum irqreturn
pub const IRQ_NONE: u32 = 0 as u32;
pub const IRQ_HANDLED: u32 = 1 as u32;
pub const IRQ_WAKE_THREAD: u32 = 2 as u32;

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __anon_rec_0dca295237c2 {
    pub word1: u32, // offset=0
    pub word2: u32, // offset=4
    pub word3: u32, // offset=8
    pub word4: u32, // offset=12
}
unsafe impl Sync for __anon_rec_0dca295237c2 {}
const _: [(); 16] = [(); core::mem::size_of::<__anon_rec_0dca295237c2>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_0dca295237c2>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_0dca295237c2, word1)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_0dca295237c2, word2)];
const _: [(); 8] = [(); core::mem::offset_of!(__anon_rec_0dca295237c2, word3)];
const _: [(); 12] = [(); core::mem::offset_of!(__anon_rec_0dca295237c2, word4)];

// module-local | clang sizeof=2 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_246be69e9a0a {
    pub err_desc: u16,
    pub _kforge_size_pad: [u8; 2],
}
unsafe impl Sync for __anon_rec_246be69e9a0a {}
const _: [(); 2] = [(); core::mem::size_of::<__anon_rec_246be69e9a0a>()];
const _: [(); 2] = [(); core::mem::align_of::<__anon_rec_246be69e9a0a>()];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __anon_rec_2bdd2144bd9e {
    pub word1: u32, // offset=0
    pub word2: u32, // offset=4
}
unsafe impl Sync for __anon_rec_2bdd2144bd9e {}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_2bdd2144bd9e>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_2bdd2144bd9e>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_2bdd2144bd9e, word1)];
const _: [(); 4] = [(); core::mem::offset_of!(__anon_rec_2bdd2144bd9e, word2)];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_61e3b2622122 {
    pub xfer_ptr: u64,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for __anon_rec_61e3b2622122 {}
impl __anon_rec_61e3b2622122 {
    #[inline(always)]
    pub const unsafe fn __bf_get_cookie(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 5 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 40) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cookie(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 5 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 40) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 40) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 5 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<__anon_rec_61e3b2622122>()];
const _: [(); 8] = [(); core::mem::align_of::<__anon_rec_61e3b2622122>()];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __anon_rec_6478c160841a {
    pub word1: u32, // offset=0
}
unsafe impl Sync for __anon_rec_6478c160841a {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_6478c160841a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_6478c160841a>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_6478c160841a, word1)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C)]
#[derive(Copy, Clone)]
pub union __anon_rec_8aec22c6d3f6 {
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for __anon_rec_8aec22c6d3f6 {}
impl __anon_rec_8aec22c6d3f6 {
    #[inline(always)]
    pub const unsafe fn __fld_ptr_s(this: *mut Self) -> *mut __anon_rec_f9cded972df7 {
        (this as *mut u8).add(0) as *mut __anon_rec_f9cded972df7
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_s(this: *const Self) -> __anon_rec_f9cded972df7 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const __anon_rec_f9cded972df7)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_s(this: *mut Self, __val: __anon_rec_f9cded972df7) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut __anon_rec_f9cded972df7, __val);
    }
    #[inline(always)]
    pub const unsafe fn __fld_ptr_val(this: *mut Self) -> *mut u32 {
        (this as *mut u8).add(0) as *mut u32
    }
    #[inline(always)]
    pub const unsafe fn __fld_get_val(this: *const Self) -> u32 {
        core::ptr::read_unaligned((this as *const u8).add(0) as *const u32)
    }
    #[inline(always)]
    pub const unsafe fn __fld_set_val(this: *mut Self, __val: u32) {
        core::ptr::write_unaligned((this as *mut u8).add(0) as *mut u32, __val);
    }
}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_8aec22c6d3f6>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8aec22c6d3f6>()];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __anon_rec_8cf07c1ed0be {
    pub word1: u32, // offset=0
}
unsafe impl Sync for __anon_rec_8cf07c1ed0be {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_8cf07c1ed0be>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_8cf07c1ed0be>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_8cf07c1ed0be, word1)];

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

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct __anon_rec_942bb1ef0f7a {
    pub word1: u32, // offset=0
}
unsafe impl Sync for __anon_rec_942bb1ef0f7a {}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_942bb1ef0f7a>()];
const _: [(); 1] = [(); core::mem::align_of::<__anon_rec_942bb1ef0f7a>()];
const _: [(); 0] = [(); core::mem::offset_of!(__anon_rec_942bb1ef0f7a, word1)];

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

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C, align(4))]
#[derive(Copy, Clone)]
pub struct __anon_rec_f9cded972df7 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for __anon_rec_f9cded972df7 {}
impl __anon_rec_f9cded972df7 {
    #[inline(always)]
    pub const unsafe fn __bf_get_generic_ee_cmd_return_code(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_generic_ee_cmd_return_code(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_generic_ee_cmd_return_val(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_generic_ee_cmd_return_val(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_inter_ee_cmd_return_code(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_inter_ee_cmd_return_code(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_max_usb_pkt_size(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_max_usb_pkt_size(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_mhi_base_chan_idx(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_mhi_base_chan_idx(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 2) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd4(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 2) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd4(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<__anon_rec_f9cded972df7>()];
const _: [(); 4] = [(); core::mem::align_of::<__anon_rec_f9cded972df7>()];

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

// module-local | clang sizeof=56 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ch_debug_stats {
    pub ch_allocate: u64, // offset=0
    pub ch_start: u64, // offset=8
    pub ch_stop: u64, // offset=16
    pub ch_reset: u64, // offset=24
    pub ch_de_alloc: u64, // offset=32
    pub ch_db_stop: u64, // offset=40
    pub cmd_completed: u64, // offset=48
}
unsafe impl Sync for ch_debug_stats {}
const _: [(); 56] = [(); core::mem::size_of::<ch_debug_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<ch_debug_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(ch_debug_stats, ch_allocate)];
const _: [(); 8] = [(); core::mem::offset_of!(ch_debug_stats, ch_start)];
const _: [(); 16] = [(); core::mem::offset_of!(ch_debug_stats, ch_stop)];
const _: [(); 24] = [(); core::mem::offset_of!(ch_debug_stats, ch_reset)];
const _: [(); 32] = [(); core::mem::offset_of!(ch_debug_stats, ch_de_alloc)];
const _: [(); 40] = [(); core::mem::offset_of!(ch_debug_stats, ch_db_stop)];
const _: [(); 48] = [(); core::mem::offset_of!(ch_debug_stats, cmd_completed)];

// kernel-abi | clang sizeof=32 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct completion {
    _pad_0: [u8; 32],
}
unsafe impl Sync for completion {}
const _: [(); 32] = [(); core::mem::size_of::<completion>()];
const _: [(); 8] = [(); core::mem::align_of::<completion>()];

// kernel-abi | clang sizeof=88 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct delayed_work {
    pub work: work_struct, // offset=0
    pub timer: timer_list, // offset=32
    _pad_0: [u8; 16],
}
unsafe impl Sync for delayed_work {}
const _: [(); 88] = [(); core::mem::size_of::<delayed_work>()];
const _: [(); 8] = [(); core::mem::align_of::<delayed_work>()];
const _: [(); 0] = [(); core::mem::offset_of!(delayed_work, work)];
const _: [(); 32] = [(); core::mem::offset_of!(delayed_work, timer)];

// kernel-abi | clang sizeof=192 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct dentry {
    _pad_0: [u8; 192],
}
unsafe impl Sync for dentry {}
const _: [(); 192] = [(); core::mem::size_of::<dentry>()];
const _: [(); 8] = [(); core::mem::align_of::<dentry>()];

// kernel-abi | clang sizeof=824 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device {
    _pad_0: [u8; 712],
    pub of_node: *mut device_node, // offset=712
    _pad_1: [u8; 104],
}
unsafe impl Sync for device {}
const _: [(); 824] = [(); core::mem::size_of::<device>()];
const _: [(); 8] = [(); core::mem::align_of::<device>()];
const _: [(); 712] = [(); core::mem::offset_of!(device, of_node)];

// kernel-abi | clang sizeof=152 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct device_driver {
    pub name: *const u8, // offset=0
    _pad_0: [u8; 32],
    pub of_match_table: *const of_device_id, // offset=40
    _pad_1: [u8; 104],
}
unsafe impl Sync for device_driver {}
const _: [(); 152] = [(); core::mem::size_of::<device_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<device_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(device_driver, name)];
const _: [(); 40] = [(); core::mem::offset_of!(device_driver, of_match_table)];

// kernel-abi | clang sizeof=208 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct device_node {
    _pad_0: [u8; 208],
}
unsafe impl Sync for device_node {}
const _: [(); 208] = [(); core::mem::size_of::<device_node>()];
const _: [(); 8] = [(); core::mem::align_of::<device_node>()];

// kernel-abi | clang sizeof=176 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct file {
    _pad_0: [u8; 176],
}
unsafe impl Sync for file {}
const _: [(); 176] = [(); core::mem::size_of::<file>()];
const _: [(); 8] = [(); core::mem::align_of::<file>()];

// kernel-abi | clang sizeof=280 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct file_operations {
    _pad_0: [u8; 24],
    pub read: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>, // offset=24
    pub write: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>, // offset=32
    _pad_1: [u8; 240],
}
unsafe impl Sync for file_operations {}
const _: [(); 280] = [(); core::mem::size_of::<file_operations>()];
const _: [(); 8] = [(); core::mem::align_of::<file_operations>()];
const _: [(); 24] = [(); core::mem::offset_of!(file_operations, read)];
const _: [(); 32] = [(); core::mem::offset_of!(file_operations, write)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_11ad_evt_scratch {
    _pad_0: [u8; 4],
    pub resvd3: u32, // offset=4
}
unsafe impl Sync for gsi_11ad_evt_scratch {}
impl gsi_11ad_evt_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_status_hwtail_mod_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_status_hwtail_mod_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<gsi_11ad_evt_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_11ad_evt_scratch>()];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_11ad_evt_scratch, resvd3)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_11ad_rx_channel_scratch {
    pub status_ring_hwtail_address_lsb: u32, // offset=0
    pub status_ring_hwtail_address_msb: u32, // offset=4
    pub data_buffers_base_address_lsb: u32, // offset=8
    _pad_0: [u8; 4],
}
unsafe impl Sync for gsi_11ad_rx_channel_scratch {}
impl gsi_11ad_rx_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_data_buffers_base_address_msb(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_data_buffers_base_address_msb(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_fixed_data_buffer_size_pow_2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_fixed_data_buffer_size_pow_2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_11ad_rx_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_11ad_rx_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_11ad_rx_channel_scratch, status_ring_hwtail_address_lsb)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_11ad_rx_channel_scratch, status_ring_hwtail_address_msb)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_11ad_rx_channel_scratch, data_buffers_base_address_lsb)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_11ad_tx_channel_scratch {
    pub status_ring_hwtail_address_lsb: u32, // offset=0
    pub status_ring_hwhead_address_lsb: u32, // offset=4
    _pad_0: [u8; 8],
}
unsafe impl Sync for gsi_11ad_tx_channel_scratch {}
impl gsi_11ad_tx_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_fixed_data_buffer_size_pow_2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_fixed_data_buffer_size_pow_2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_status_ring_hwhead_hwtail_8_msb(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_status_ring_hwhead_hwtail_8_msb(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_status_ring_num_elem(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_status_ring_num_elem(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_status_hwtail_mod_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_status_hwtail_mod_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_11ad_tx_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_11ad_tx_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_11ad_tx_channel_scratch, status_ring_hwtail_address_lsb)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_11ad_tx_channel_scratch, status_ring_hwhead_address_lsb)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_aqc_channel_scratch {
    pub buff_addr_lsb: u32, // offset=0
    _pad_0: [u8; 4],
    pub head_ptr_lsb: u32, // offset=8
    _pad_1: [u8; 4],
}
unsafe impl Sync for gsi_aqc_channel_scratch {}
impl gsi_aqc_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_buff_addr_msb(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_buff_addr_msb(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_fix_buff_size(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_fix_buff_size(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_head_ptr_msb(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 9) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_head_ptr_msb(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 9) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 9) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 23) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 23) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 23) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_aqc_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_aqc_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_aqc_channel_scratch, buff_addr_lsb)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_aqc_channel_scratch, head_ptr_lsb)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_aqc_evt_scratch {
    pub head_ptr_wrb_mod_threshold: u8, // offset=0
    pub reserved1: u8, // offset=1
    pub reserved2: u16, // offset=2
    pub reserved3: u32, // offset=4
}
unsafe impl Sync for gsi_aqc_evt_scratch {}
const _: [(); 8] = [(); core::mem::size_of::<gsi_aqc_evt_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_aqc_evt_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_aqc_evt_scratch, head_ptr_wrb_mod_threshold)];
const _: [(); 1] = [(); core::mem::offset_of!(gsi_aqc_evt_scratch, reserved1)];
const _: [(); 2] = [(); core::mem::offset_of!(gsi_aqc_evt_scratch, reserved2)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_aqc_evt_scratch, reserved3)];

// module-local | clang sizeof=424 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_chan_ctx {
    pub props: gsi_chan_props, // offset=0
    pub state: u32, // offset=120
    _pad_0: [u8; 4],
    pub ring: gsi_ring_ctx, // offset=128
    pub user_data: *mut gsi_user_data, // offset=200
    pub evtr: *mut gsi_evt_ctx, // offset=208
    pub mlock: mutex, // offset=216
    pub compl: completion, // offset=240
    pub allocated: bool, // offset=272
    _pad_1: [u8; 3],
    pub poll_mode: atomic_t, // offset=276
    pub scratch: gsi_channel_scratch, // offset=280
    pub stats: gsi_chan_stats, // offset=304
    pub enable_dp_stats: bool, // offset=416
    pub print_dp_stats: bool, // offset=417
    _pad_2: [u8; 6],
}
unsafe impl Sync for gsi_chan_ctx {}
const _: [(); 424] = [(); core::mem::size_of::<gsi_chan_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_chan_ctx, props)];
const _: [(); 120] = [(); core::mem::offset_of!(gsi_chan_ctx, state)];
const _: [(); 128] = [(); core::mem::offset_of!(gsi_chan_ctx, ring)];
const _: [(); 200] = [(); core::mem::offset_of!(gsi_chan_ctx, user_data)];
const _: [(); 208] = [(); core::mem::offset_of!(gsi_chan_ctx, evtr)];
const _: [(); 216] = [(); core::mem::offset_of!(gsi_chan_ctx, mlock)];
const _: [(); 240] = [(); core::mem::offset_of!(gsi_chan_ctx, compl)];
const _: [(); 272] = [(); core::mem::offset_of!(gsi_chan_ctx, allocated)];
const _: [(); 276] = [(); core::mem::offset_of!(gsi_chan_ctx, poll_mode)];
const _: [(); 280] = [(); core::mem::offset_of!(gsi_chan_ctx, scratch)];
const _: [(); 304] = [(); core::mem::offset_of!(gsi_chan_ctx, stats)];
const _: [(); 416] = [(); core::mem::offset_of!(gsi_chan_ctx, enable_dp_stats)];
const _: [(); 417] = [(); core::mem::offset_of!(gsi_chan_ctx, print_dp_stats)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_chan_dp_stats {
    pub ch_below_lo: u64, // offset=0
    pub ch_below_hi: u64, // offset=8
    pub ch_above_hi: u64, // offset=16
    pub empty_time: u64, // offset=24
    pub last_timestamp: u64, // offset=32
}
unsafe impl Sync for gsi_chan_dp_stats {}
const _: [(); 40] = [(); core::mem::size_of::<gsi_chan_dp_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_dp_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_chan_dp_stats, ch_below_lo)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_chan_dp_stats, ch_below_hi)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_chan_dp_stats, ch_above_hi)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_chan_dp_stats, empty_time)];
const _: [(); 32] = [(); core::mem::offset_of!(gsi_chan_dp_stats, last_timestamp)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_chan_err_notify {
    pub chan_user_data: *mut core::ffi::c_void, // offset=0
    pub evt_id: u32, // offset=8
    pub err_desc: u16, // offset=12
    _pad_0: [u8; 2],
}
unsafe impl Sync for gsi_chan_err_notify {}
const _: [(); 16] = [(); core::mem::size_of::<gsi_chan_err_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_err_notify>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_chan_err_notify, chan_user_data)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_chan_err_notify, evt_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_chan_err_notify, err_desc)];

// module-local | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_chan_info {
    pub wp: u64, // offset=0
    pub rp: u64, // offset=8
    pub evt_valid: bool, // offset=16
    _pad_0: [u8; 7],
    pub evt_wp: u64, // offset=24
    pub evt_rp: u64, // offset=32
}
unsafe impl Sync for gsi_chan_info {}
const _: [(); 40] = [(); core::mem::size_of::<gsi_chan_info>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_chan_info, wp)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_chan_info, rp)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_chan_info, evt_valid)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_chan_info, evt_wp)];
const _: [(); 32] = [(); core::mem::offset_of!(gsi_chan_info, evt_rp)];

// module-local | clang sizeof=120 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_chan_props {
    pub prot: u32, // offset=0
    pub dir: u32, // offset=4
    pub ch_id: u8, // offset=8
    _pad_0: [u8; 7],
    pub evt_ring_hdl: u64, // offset=16
    pub re_size: u32, // offset=24
    pub ring_len: u32, // offset=28
    pub max_re_expected: u16, // offset=32
    _pad_1: [u8; 6],
    pub ring_base_addr: u64, // offset=40
    pub db_in_bytes: u8, // offset=48
    pub low_latency_en: u8, // offset=49
    _pad_2: [u8; 6],
    pub ring_base_vaddr: *mut core::ffi::c_void, // offset=56
    pub use_db_eng: u32, // offset=64
    pub max_prefetch: u32, // offset=68
    pub low_weight: u8, // offset=72
    _pad_3: [u8; 3],
    pub prefetch_mode: u32, // offset=76
    pub empty_lvl_threshold: u8, // offset=80
    pub tx_poll: bool, // offset=81
    _pad_4: [u8; 6],
    pub xfer_cb: Option<unsafe extern "C" fn(*mut gsi_chan_xfer_notify)>, // offset=88
    pub err_cb: Option<unsafe extern "C" fn(*mut gsi_chan_err_notify)>, // offset=96
    pub cleanup_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>, // offset=104
    pub chan_user_data: *mut core::ffi::c_void, // offset=112
}
unsafe impl Sync for gsi_chan_props {}
const _: [(); 120] = [(); core::mem::size_of::<gsi_chan_props>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_props>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_chan_props, prot)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_chan_props, dir)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_chan_props, ch_id)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_chan_props, evt_ring_hdl)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_chan_props, re_size)];
const _: [(); 28] = [(); core::mem::offset_of!(gsi_chan_props, ring_len)];
const _: [(); 32] = [(); core::mem::offset_of!(gsi_chan_props, max_re_expected)];
const _: [(); 40] = [(); core::mem::offset_of!(gsi_chan_props, ring_base_addr)];
const _: [(); 48] = [(); core::mem::offset_of!(gsi_chan_props, db_in_bytes)];
const _: [(); 49] = [(); core::mem::offset_of!(gsi_chan_props, low_latency_en)];
const _: [(); 56] = [(); core::mem::offset_of!(gsi_chan_props, ring_base_vaddr)];
const _: [(); 64] = [(); core::mem::offset_of!(gsi_chan_props, use_db_eng)];
const _: [(); 68] = [(); core::mem::offset_of!(gsi_chan_props, max_prefetch)];
const _: [(); 72] = [(); core::mem::offset_of!(gsi_chan_props, low_weight)];
const _: [(); 76] = [(); core::mem::offset_of!(gsi_chan_props, prefetch_mode)];
const _: [(); 80] = [(); core::mem::offset_of!(gsi_chan_props, empty_lvl_threshold)];
const _: [(); 81] = [(); core::mem::offset_of!(gsi_chan_props, tx_poll)];
const _: [(); 88] = [(); core::mem::offset_of!(gsi_chan_props, xfer_cb)];
const _: [(); 96] = [(); core::mem::offset_of!(gsi_chan_props, err_cb)];
const _: [(); 104] = [(); core::mem::offset_of!(gsi_chan_props, cleanup_cb)];
const _: [(); 112] = [(); core::mem::offset_of!(gsi_chan_props, chan_user_data)];

// module-local | clang sizeof=112 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_chan_stats {
    pub queued: u64, // offset=0
    pub completed: u64, // offset=8
    pub callback_to_poll: u64, // offset=16
    pub poll_to_callback: u64, // offset=24
    pub poll_pending_irq: u64, // offset=32
    pub invalid_tre_error: u64, // offset=40
    pub poll_ok: u64, // offset=48
    pub poll_empty: u64, // offset=56
    pub userdata_in_use: u64, // offset=64
    pub dp: gsi_chan_dp_stats, // offset=72
}
unsafe impl Sync for gsi_chan_stats {}
const _: [(); 112] = [(); core::mem::size_of::<gsi_chan_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_chan_stats, queued)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_chan_stats, completed)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_chan_stats, callback_to_poll)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_chan_stats, poll_to_callback)];
const _: [(); 32] = [(); core::mem::offset_of!(gsi_chan_stats, poll_pending_irq)];
const _: [(); 40] = [(); core::mem::offset_of!(gsi_chan_stats, invalid_tre_error)];
const _: [(); 48] = [(); core::mem::offset_of!(gsi_chan_stats, poll_ok)];
const _: [(); 56] = [(); core::mem::offset_of!(gsi_chan_stats, poll_empty)];
const _: [(); 64] = [(); core::mem::offset_of!(gsi_chan_stats, userdata_in_use)];
const _: [(); 72] = [(); core::mem::offset_of!(gsi_chan_stats, dp)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_chan_xfer_notify {
    pub chan_user_data: *mut core::ffi::c_void, // offset=0
    pub xfer_user_data: *mut core::ffi::c_void, // offset=8
    pub evt_id: u32, // offset=16
    pub bytes_xfered: u16, // offset=20
    pub veid: u8, // offset=22
    _pad_0: [u8; 1],
}
unsafe impl Sync for gsi_chan_xfer_notify {}
const _: [(); 24] = [(); core::mem::size_of::<gsi_chan_xfer_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_chan_xfer_notify>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_chan_xfer_notify, chan_user_data)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_chan_xfer_notify, xfer_user_data)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_chan_xfer_notify, evt_id)];
const _: [(); 20] = [(); core::mem::offset_of!(gsi_chan_xfer_notify, bytes_xfered)];
const _: [(); 22] = [(); core::mem::offset_of!(gsi_chan_xfer_notify, veid)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C)]
#[derive(Copy, Clone)]
pub union gsi_channel_scratch {
    pub gpi: gsi_gpi_channel_scratch,
    pub mhi: gsi_mhi_channel_scratch,
    pub mhi_v2: gsi_mhi_channel_scratch_v2,
    pub xdci: gsi_xdci_channel_scratch,
    pub wdi: gsi_wdi_channel_scratch,
    pub rx_11ad: gsi_11ad_rx_channel_scratch,
    pub tx_11ad: gsi_11ad_tx_channel_scratch,
    pub wdi3: gsi_wdi3_channel_scratch,
    pub wdi3_v2: gsi_wdi3_v2_channel_scratch,
    pub mhip: gsi_mhip_channel_scratch,
    pub wdi2_new: gsi_wdi2_channel_scratch_new,
    pub aqc: gsi_aqc_channel_scratch,
    pub rtk: gsi_rtk_channel_scratch,
    pub ntn: gsi_ntn_channel_scratch,
    pub qdss: gsi_qdss_channel_scratch,
    pub data: __anon_rec_0dca295237c2,
    pub _kforge_size_pad: [u8; 24],
}
unsafe impl Sync for gsi_channel_scratch {}
const _: [(); 24] = [(); core::mem::size_of::<gsi_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_channel_scratch>()];

// module-local | clang sizeof=2 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_coal_chan_info {
    pub ch_id: u8, // offset=0
    pub evchid: u8, // offset=1
}
unsafe impl Sync for gsi_coal_chan_info {}
const _: [(); 2] = [(); core::mem::size_of::<gsi_coal_chan_info>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_coal_chan_info>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_coal_chan_info, ch_id)];
const _: [(); 1] = [(); core::mem::offset_of!(gsi_coal_chan_info, evchid)];

// module-local | clang sizeof=27640 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_ctx {
    pub base: *mut core::ffi::c_void, // offset=0
    pub dev: *mut device, // offset=8
    pub per: gsi_per_props, // offset=16
    pub per_registered: bool, // offset=176
    _pad_0: [u8; 7],
    pub chan: [gsi_chan_ctx; 36], // offset=184
    pub ch_dbg: [ch_debug_stats; 36], // offset=15448
    pub evtr: [gsi_evt_ctx; 31], // offset=17464
    pub gen_ee_cmd_dbg: gsi_generic_ee_cmd_debug_stats, // offset=26888
    pub mlock: mutex, // offset=26904
    pub slock: spinlock, // offset=26928
    _pad_1: [u8; 4],
    pub evt_bmap: u64, // offset=26936
    pub enabled: bool, // offset=26944
    _pad_2: [u8; 3],
    pub num_chan: atomic_t, // offset=26948
    pub num_evt_ring: atomic_t, // offset=26952
    pub scratch: gsi_ee_scratch, // offset=26956
    pub num_ch_dp_stats: i32, // offset=26964
    pub dp_stat_wq: *mut workqueue_struct, // offset=26968
    pub max_ch: u32, // offset=26976
    pub max_ev: u32, // offset=26980
    pub gen_ee_cmd_compl: completion, // offset=26984
    pub ipc_logbuf: *mut core::ffi::c_void, // offset=27016
    pub ipc_logbuf_low: *mut core::ffi::c_void, // offset=27024
    pub coal_info: gsi_coal_chan_info, // offset=27032
    pub msi_addr_set: bool, // offset=27034
    _pad_3: [u8; 5],
    pub msi_addr: u64, // offset=27040
    pub msi: gsi_msi, // offset=27048
    pub intcntrlr_base: *mut core::ffi::c_void, // offset=27120
    pub intcntrlr_mem_size: u32, // offset=27128
    _pad_4: [u8; 4],
    pub intcntrlr_gsi_isr: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, // offset=27136
    pub intcntrlr_client_isr: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, // offset=27144
    pub gsi_isr_cache: [gsi_log_ts; 20], // offset=27152
    pub gsi_isr_cache_index: i32, // offset=27632
    pub num_unclock_irq: atomic_t, // offset=27636
}
unsafe impl Sync for gsi_ctx {}
const _: [(); 27640] = [(); core::mem::size_of::<gsi_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_ctx, base)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_ctx, dev)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_ctx, per)];
const _: [(); 176] = [(); core::mem::offset_of!(gsi_ctx, per_registered)];
const _: [(); 184] = [(); core::mem::offset_of!(gsi_ctx, chan)];
const _: [(); 15448] = [(); core::mem::offset_of!(gsi_ctx, ch_dbg)];
const _: [(); 17464] = [(); core::mem::offset_of!(gsi_ctx, evtr)];
const _: [(); 26888] = [(); core::mem::offset_of!(gsi_ctx, gen_ee_cmd_dbg)];
const _: [(); 26904] = [(); core::mem::offset_of!(gsi_ctx, mlock)];
const _: [(); 26928] = [(); core::mem::offset_of!(gsi_ctx, slock)];
const _: [(); 26936] = [(); core::mem::offset_of!(gsi_ctx, evt_bmap)];
const _: [(); 26944] = [(); core::mem::offset_of!(gsi_ctx, enabled)];
const _: [(); 26948] = [(); core::mem::offset_of!(gsi_ctx, num_chan)];
const _: [(); 26952] = [(); core::mem::offset_of!(gsi_ctx, num_evt_ring)];
const _: [(); 26956] = [(); core::mem::offset_of!(gsi_ctx, scratch)];
const _: [(); 26964] = [(); core::mem::offset_of!(gsi_ctx, num_ch_dp_stats)];
const _: [(); 26968] = [(); core::mem::offset_of!(gsi_ctx, dp_stat_wq)];
const _: [(); 26976] = [(); core::mem::offset_of!(gsi_ctx, max_ch)];
const _: [(); 26980] = [(); core::mem::offset_of!(gsi_ctx, max_ev)];
const _: [(); 26984] = [(); core::mem::offset_of!(gsi_ctx, gen_ee_cmd_compl)];
const _: [(); 27016] = [(); core::mem::offset_of!(gsi_ctx, ipc_logbuf)];
const _: [(); 27024] = [(); core::mem::offset_of!(gsi_ctx, ipc_logbuf_low)];
const _: [(); 27032] = [(); core::mem::offset_of!(gsi_ctx, coal_info)];
const _: [(); 27034] = [(); core::mem::offset_of!(gsi_ctx, msi_addr_set)];
const _: [(); 27040] = [(); core::mem::offset_of!(gsi_ctx, msi_addr)];
const _: [(); 27048] = [(); core::mem::offset_of!(gsi_ctx, msi)];
const _: [(); 27120] = [(); core::mem::offset_of!(gsi_ctx, intcntrlr_base)];
const _: [(); 27128] = [(); core::mem::offset_of!(gsi_ctx, intcntrlr_mem_size)];
const _: [(); 27136] = [(); core::mem::offset_of!(gsi_ctx, intcntrlr_gsi_isr)];
const _: [(); 27144] = [(); core::mem::offset_of!(gsi_ctx, intcntrlr_client_isr)];
const _: [(); 27152] = [(); core::mem::offset_of!(gsi_ctx, gsi_isr_cache)];
const _: [(); 27632] = [(); core::mem::offset_of!(gsi_ctx, gsi_isr_cache_index)];
const _: [(); 27636] = [(); core::mem::offset_of!(gsi_ctx, num_unclock_irq)];

// module-local | clang sizeof=6 align=2 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_device_scratch {
    pub mhi_base_chan_idx_valid: bool, // offset=0
    pub mhi_base_chan_idx: u8, // offset=1
    pub max_usb_pkt_size_valid: bool, // offset=2
    _pad_0: [u8; 1],
    pub max_usb_pkt_size: u16, // offset=4
}
unsafe impl Sync for gsi_device_scratch {}
const _: [(); 6] = [(); core::mem::size_of::<gsi_device_scratch>()];
const _: [(); 2] = [(); core::mem::align_of::<gsi_device_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_device_scratch, mhi_base_chan_idx_valid)];
const _: [(); 1] = [(); core::mem::offset_of!(gsi_device_scratch, mhi_base_chan_idx)];
const _: [(); 2] = [(); core::mem::offset_of!(gsi_device_scratch, max_usb_pkt_size_valid)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_device_scratch, max_usb_pkt_size)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_ee_scratch {
    pub word0: __anon_rec_8aec22c6d3f6, // offset=0
    pub word1: u32, // offset=4
}
unsafe impl Sync for gsi_ee_scratch {}
const _: [(); 8] = [(); core::mem::size_of::<gsi_ee_scratch>()];
const _: [(); 4] = [(); core::mem::align_of::<gsi_ee_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_ee_scratch, word0)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_ee_scratch, word1)];

// module-local | clang sizeof=304 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_evt_ctx {
    pub props: gsi_evt_ring_props, // offset=0
    pub state: u32, // offset=128
    pub id: u8, // offset=132
    _pad_0: [u8; 3],
    pub ring: gsi_ring_ctx, // offset=136
    pub mlock: mutex, // offset=208
    pub compl: completion, // offset=232
    pub chan: [*mut gsi_chan_ctx; 2], // offset=264
    pub num_of_chan_allocated: u8, // offset=280
    _pad_1: [u8; 3],
    pub chan_ref_cnt: atomic_t, // offset=284
    pub scratch: gsi_evt_scratch, // offset=288
    pub stats: gsi_evt_stats, // offset=296
}
unsafe impl Sync for gsi_evt_ctx {}
const _: [(); 304] = [(); core::mem::size_of::<gsi_evt_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_evt_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_evt_ctx, props)];
const _: [(); 128] = [(); core::mem::offset_of!(gsi_evt_ctx, state)];
const _: [(); 132] = [(); core::mem::offset_of!(gsi_evt_ctx, id)];
const _: [(); 136] = [(); core::mem::offset_of!(gsi_evt_ctx, ring)];
const _: [(); 208] = [(); core::mem::offset_of!(gsi_evt_ctx, mlock)];
const _: [(); 232] = [(); core::mem::offset_of!(gsi_evt_ctx, compl)];
const _: [(); 264] = [(); core::mem::offset_of!(gsi_evt_ctx, chan)];
const _: [(); 280] = [(); core::mem::offset_of!(gsi_evt_ctx, num_of_chan_allocated)];
const _: [(); 284] = [(); core::mem::offset_of!(gsi_evt_ctx, chan_ref_cnt)];
const _: [(); 288] = [(); core::mem::offset_of!(gsi_evt_ctx, scratch)];
const _: [(); 296] = [(); core::mem::offset_of!(gsi_evt_ctx, stats)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_evt_err_notify {
    pub user_data: *mut core::ffi::c_void, // offset=0
    pub evt_id: u32, // offset=8
    pub err_desc: u16, // offset=12
    _pad_0: [u8; 2],
}
unsafe impl Sync for gsi_evt_err_notify {}
const _: [(); 16] = [(); core::mem::size_of::<gsi_evt_err_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_evt_err_notify>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_evt_err_notify, user_data)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_evt_err_notify, evt_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_evt_err_notify, err_desc)];

// module-local | clang sizeof=128 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_evt_ring_props {
    pub intf: u32, // offset=0
    pub intr: u32, // offset=4
    pub re_size: u32, // offset=8
    pub ring_len: u32, // offset=12
    pub ring_base_addr: u64, // offset=16
    pub ring_base_vaddr: *mut core::ffi::c_void, // offset=24
    pub int_modt: u16, // offset=32
    pub int_modc: u8, // offset=34
    _pad_0: [u8; 1],
    pub intvec: u32, // offset=36
    pub msi_irq: u32, // offset=40
    _pad_1: [u8; 4],
    pub msi_addr: u64, // offset=48
    pub msi_addr_iore_mapped: u64, // offset=56
    pub msi_clear_addr: u64, // offset=64
    pub rp_update_addr: u64, // offset=72
    pub rp_update_vaddr: *mut core::ffi::c_void, // offset=80
    pub exclusive: bool, // offset=88
    _pad_2: [u8; 7],
    pub err_cb: Option<unsafe extern "C" fn(*mut gsi_evt_err_notify)>, // offset=96
    pub user_data: *mut core::ffi::c_void, // offset=104
    pub evchid_valid: bool, // offset=112
    pub evchid: u8, // offset=113
    _pad_3: [u8; 6],
    pub gsi_read_event_ring_rp: Option<unsafe extern "C" fn(*mut gsi_evt_ring_props, u8, i32) -> u64>, // offset=120
}
unsafe impl Sync for gsi_evt_ring_props {}
const _: [(); 128] = [(); core::mem::size_of::<gsi_evt_ring_props>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_evt_ring_props>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_evt_ring_props, intf)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_evt_ring_props, intr)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_evt_ring_props, re_size)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_evt_ring_props, ring_len)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_evt_ring_props, ring_base_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_evt_ring_props, ring_base_vaddr)];
const _: [(); 32] = [(); core::mem::offset_of!(gsi_evt_ring_props, int_modt)];
const _: [(); 34] = [(); core::mem::offset_of!(gsi_evt_ring_props, int_modc)];
const _: [(); 36] = [(); core::mem::offset_of!(gsi_evt_ring_props, intvec)];
const _: [(); 40] = [(); core::mem::offset_of!(gsi_evt_ring_props, msi_irq)];
const _: [(); 48] = [(); core::mem::offset_of!(gsi_evt_ring_props, msi_addr)];
const _: [(); 56] = [(); core::mem::offset_of!(gsi_evt_ring_props, msi_addr_iore_mapped)];
const _: [(); 64] = [(); core::mem::offset_of!(gsi_evt_ring_props, msi_clear_addr)];
const _: [(); 72] = [(); core::mem::offset_of!(gsi_evt_ring_props, rp_update_addr)];
const _: [(); 80] = [(); core::mem::offset_of!(gsi_evt_ring_props, rp_update_vaddr)];
const _: [(); 88] = [(); core::mem::offset_of!(gsi_evt_ring_props, exclusive)];
const _: [(); 96] = [(); core::mem::offset_of!(gsi_evt_ring_props, err_cb)];
const _: [(); 104] = [(); core::mem::offset_of!(gsi_evt_ring_props, user_data)];
const _: [(); 112] = [(); core::mem::offset_of!(gsi_evt_ring_props, evchid_valid)];
const _: [(); 113] = [(); core::mem::offset_of!(gsi_evt_ring_props, evchid)];
const _: [(); 120] = [(); core::mem::offset_of!(gsi_evt_ring_props, gsi_read_event_ring_rp)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C)]
#[derive(Copy, Clone)]
pub union gsi_evt_scratch {
    pub mhi: gsi_mhi_evt_scratch,
    pub xdci: gsi_xdci_evt_scratch,
    pub wdi: gsi_wdi_evt_scratch,
    pub w11ad: gsi_11ad_evt_scratch,
    pub wdi3: gsi_wdi3_evt_scratch,
    pub mhip: gsi_mhip_evt_scratch,
    pub aqc: gsi_aqc_evt_scratch,
    pub rtk: gsi_rtk_evt_scratch,
    pub data: __anon_rec_2bdd2144bd9e,
    pub _kforge_size_pad: [u8; 8],
}
unsafe impl Sync for gsi_evt_scratch {}
const _: [(); 8] = [(); core::mem::size_of::<gsi_evt_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_evt_scratch>()];

// module-local | clang sizeof=8 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_evt_stats {
    pub completed: u64, // offset=0
}
unsafe impl Sync for gsi_evt_stats {}
const _: [(); 8] = [(); core::mem::size_of::<gsi_evt_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_evt_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_evt_stats, completed)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_fw_version {
    pub hw: u32, // offset=0
    pub flavor: u32, // offset=4
    pub fw: u32, // offset=8
}
unsafe impl Sync for gsi_fw_version {}
const _: [(); 12] = [(); core::mem::size_of::<gsi_fw_version>()];
const _: [(); 4] = [(); core::mem::align_of::<gsi_fw_version>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_fw_version, hw)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_fw_version, flavor)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_fw_version, fw)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_gci_tre {
    _pad_0: [u8; 16],
}
unsafe impl Sync for gsi_gci_tre {}
impl gsi_gci_tre {
    #[inline(always)]
    pub const unsafe fn __bf_get_buf_len(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_buf_len(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_buffer_ptr(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 6 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 41) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_buffer_ptr(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 6 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 41) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 41) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 6 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_cookie(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 5 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 40) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cookie(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 5 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 40) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 40) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 5 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_re_type(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_re_type(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd1(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd1(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd2(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd2(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd3(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd3(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_gci_tre>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_gci_tre>()];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_generic_ee_cmd_debug_stats {
    pub halt_channel: u64, // offset=0
    pub flow_ctrl_channel: u64, // offset=8
}
unsafe impl Sync for gsi_generic_ee_cmd_debug_stats {}
const _: [(); 16] = [(); core::mem::size_of::<gsi_generic_ee_cmd_debug_stats>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_generic_ee_cmd_debug_stats>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_generic_ee_cmd_debug_stats, halt_channel)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_generic_ee_cmd_debug_stats, flow_ctrl_channel)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_gpi_channel_scratch {
    _pad_0: [u8; 16],
}
unsafe impl Sync for gsi_gpi_channel_scratch {}
impl gsi_gpi_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_dl_nlo_channel(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_dl_nlo_channel(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(0);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_max_outstanding_tre(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_max_outstanding_tre(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_outstanding_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_outstanding_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd1(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 8 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 63) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd1(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 8 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 63) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 63) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 8 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_gpi_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_gpi_channel_scratch>()];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_hw_profiling_data {
    pub bp_cnt: u64, // offset=0
    pub bp_and_pending_cnt: u64, // offset=8
    pub mcs_busy_cnt: u64, // offset=16
    pub mcs_idle_cnt: u64, // offset=24
}
unsafe impl Sync for gsi_hw_profiling_data {}
const _: [(); 32] = [(); core::mem::size_of::<gsi_hw_profiling_data>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_hw_profiling_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_hw_profiling_data, bp_cnt)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_hw_profiling_data, bp_and_pending_cnt)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_hw_profiling_data, mcs_busy_cnt)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_hw_profiling_data, mcs_idle_cnt)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_log_err {
    _pad_0: [u8; 4],
}
unsafe impl Sync for gsi_log_err {}
impl gsi_log_err {
    #[inline(always)]
    pub const unsafe fn __bf_get_arg1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_arg1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_arg2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_arg2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_arg3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_arg3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_code(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_code(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ee(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ee(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_err_type(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_err_type(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_virt_idx(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_virt_idx(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<gsi_log_err>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_log_err>()];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_log_ts {
    pub timestamp: u64, // offset=0
    pub qtimer: u64, // offset=8
    pub interrupt_type: u32, // offset=16
    _pad_0: [u8; 4],
}
unsafe impl Sync for gsi_log_ts {}
const _: [(); 24] = [(); core::mem::size_of::<gsi_log_ts>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_log_ts>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_log_ts, timestamp)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_log_ts, qtimer)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_log_ts, interrupt_type)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_mhi_channel_scratch {
    pub mhi_host_wp_addr: u64, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for gsi_mhi_channel_scratch {}
impl gsi_mhi_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_assert_bit40(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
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
    pub const unsafe fn __bf_set_assert_bit40(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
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
    pub const unsafe fn __bf_get_burst_mode_enabled(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_burst_mode_enabled(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_max_outstanding_tre(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_max_outstanding_tre(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_oob_mod_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_oob_mod_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_outstanding_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_outstanding_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_polling_configuration(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_polling_configuration(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_polling_mode(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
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
    pub const unsafe fn __bf_set_polling_mode(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 2) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rsvd1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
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
    pub const unsafe fn __bf_set_rsvd1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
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
const _: [(); 16] = [(); core::mem::size_of::<gsi_mhi_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_mhi_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_mhi_channel_scratch, mhi_host_wp_addr)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_mhi_channel_scratch_v2 {
    pub mhi_host_wp_addr_lo: u32, // offset=0
    _pad_0: [u8; 8],
    pub resvd5: u32, // offset=12
}
unsafe impl Sync for gsi_mhi_channel_scratch_v2 {}
impl gsi_mhi_channel_scratch_v2 {
    #[inline(always)]
    pub const unsafe fn __bf_get_assert_bit40(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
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
    pub const unsafe fn __bf_set_assert_bit40(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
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
    pub const unsafe fn __bf_get_burst_mode_enabled(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_burst_mode_enabled(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_mhi_host_wp_addr_hi(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 9) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_mhi_host_wp_addr_hi(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 9) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 9) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_oob_mod_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_oob_mod_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_polling_configuration(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_polling_configuration(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_polling_mode(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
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
    pub const unsafe fn __bf_set_polling_mode(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd4(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 18) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd4(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 18) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 18) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rsvd1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 18) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rsvd1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 18) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 18) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rsvd2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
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
    pub const unsafe fn __bf_set_rsvd2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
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
const _: [(); 16] = [(); core::mem::size_of::<gsi_mhi_channel_scratch_v2>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_mhi_channel_scratch_v2>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_mhi_channel_scratch_v2, mhi_host_wp_addr_lo)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_mhi_channel_scratch_v2, resvd5)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_mhi_evt_scratch {
    pub resvd1: u32, // offset=0
    pub resvd2: u32, // offset=4
}
unsafe impl Sync for gsi_mhi_evt_scratch {}
const _: [(); 8] = [(); core::mem::size_of::<gsi_mhi_evt_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_mhi_evt_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_mhi_evt_scratch, resvd1)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_mhi_evt_scratch, resvd2)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_mhip_channel_scratch {
    _pad_0: [u8; 4],
}
unsafe impl Sync for gsi_mhip_channel_scratch {}
impl gsi_mhip_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_assert_bit_40(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_assert_bit_40(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_host_channel(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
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
    pub const unsafe fn __bf_set_host_channel(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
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
    pub const unsafe fn __bf_get_resvd1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 30) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 30) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 30) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 4 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<gsi_mhip_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_mhip_channel_scratch>()];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_mhip_evt_scratch {
    _pad_0: [u8; 8],
}
unsafe impl Sync for gsi_mhip_evt_scratch {}
impl gsi_mhip_evt_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_fixed_buffer_sz(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_fixed_buffer_sz(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rp_mod_counter(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rp_mod_counter(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rp_mod_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rp_mod_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rp_mod_timer(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rp_mod_timer(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rp_mod_timer_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rp_mod_timer_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rp_mod_timer_running(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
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
    pub const unsafe fn __bf_set_rp_mod_timer_running(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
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
const _: [(); 8] = [(); core::mem::size_of::<gsi_mhip_evt_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_mhip_evt_scratch>()];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_msi {
    pub num: u32, // offset=0
    _pad_0: [u8; 4],
    pub allocated: [u64; 1], // offset=8
    pub used: [u64; 1], // offset=16
    pub msg: [msi_msg; 2], // offset=24
    pub irq: [u32; 2], // offset=48
    pub evt: [u32; 2], // offset=56
    pub mask: u64, // offset=64
}
unsafe impl Sync for gsi_msi {}
const _: [(); 72] = [(); core::mem::size_of::<gsi_msi>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_msi>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_msi, num)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_msi, allocated)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_msi, used)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_msi, msg)];
const _: [(); 48] = [(); core::mem::offset_of!(gsi_msi, irq)];
const _: [(); 56] = [(); core::mem::offset_of!(gsi_msi, evt)];
const _: [(); 64] = [(); core::mem::offset_of!(gsi_msi, mask)];

// module-local | clang sizeof=20 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_ntn_channel_scratch {
    pub buff_addr_lsb: u32, // offset=0
    _pad_0: [u8; 8],
    pub reserved3: u32, // offset=12
    pub reserved4: u32, // offset=16
}
unsafe impl Sync for gsi_ntn_channel_scratch {}
impl gsi_ntn_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_buff_addr_msb(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_buff_addr_msb(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_fix_buff_size(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_fix_buff_size(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_ioc_mod_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ioc_mod_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 20) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 20) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 20) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 20] = [(); core::mem::size_of::<gsi_ntn_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_ntn_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_ntn_channel_scratch, buff_addr_lsb)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_ntn_channel_scratch, reserved3)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_ntn_channel_scratch, reserved4)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_per_notify {
    pub user_data: *mut core::ffi::c_void, // offset=0
    pub evt_id: u32, // offset=8
    pub data: __anon_rec_246be69e9a0a, // offset=12
    _pad_0: [u8; 2],
}
unsafe impl Sync for gsi_per_notify {}
const _: [(); 16] = [(); core::mem::size_of::<gsi_per_notify>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_per_notify>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_per_notify, user_data)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_per_notify, evt_id)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_per_notify, data)];

// module-local | clang sizeof=160 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_per_props {
    pub ver: u32, // offset=0
    pub ee: u32, // offset=4
    pub intr: u32, // offset=8
    pub intvec: u32, // offset=12
    pub msi_addr: u64, // offset=16
    pub irq: u32, // offset=24
    _pad_0: [u8; 4],
    pub phys_addr: u64, // offset=32
    pub size: u64, // offset=40
    pub emulator_intcntrlr_addr: u64, // offset=48
    pub emulator_intcntrlr_size: u64, // offset=56
    pub emulator_intcntrlr_client_isr: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, // offset=64
    pub mhi_er_id_limits_valid: bool, // offset=72
    _pad_1: [u8; 3],
    pub mhi_er_id_limits: [u32; 2], // offset=76
    _pad_2: [u8; 4],
    pub notify_cb: Option<unsafe extern "C" fn(*mut gsi_per_notify)>, // offset=88
    pub req_clk_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut bool)>, // offset=96
    pub rel_clk_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> i32>, // offset=104
    pub user_data: *mut core::ffi::c_void, // offset=112
    pub clk_status_cb: Option<unsafe extern "C" fn() -> i32>, // offset=120
    pub enable_clk_bug_on: Option<unsafe extern "C" fn()>, // offset=128
    pub vote_clk_cb: Option<unsafe extern "C" fn()>, // offset=136
    pub unvote_clk_cb: Option<unsafe extern "C" fn()>, // offset=144
    pub skip_ieob_mask_wa: bool, // offset=152
    pub tx_poll: bool, // offset=153
    _pad_3: [u8; 6],
}
unsafe impl Sync for gsi_per_props {}
const _: [(); 160] = [(); core::mem::size_of::<gsi_per_props>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_per_props>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_per_props, ver)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_per_props, ee)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_per_props, intr)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_per_props, intvec)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_per_props, msi_addr)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_per_props, irq)];
const _: [(); 32] = [(); core::mem::offset_of!(gsi_per_props, phys_addr)];
const _: [(); 40] = [(); core::mem::offset_of!(gsi_per_props, size)];
const _: [(); 48] = [(); core::mem::offset_of!(gsi_per_props, emulator_intcntrlr_addr)];
const _: [(); 56] = [(); core::mem::offset_of!(gsi_per_props, emulator_intcntrlr_size)];
const _: [(); 64] = [(); core::mem::offset_of!(gsi_per_props, emulator_intcntrlr_client_isr)];
const _: [(); 72] = [(); core::mem::offset_of!(gsi_per_props, mhi_er_id_limits_valid)];
const _: [(); 76] = [(); core::mem::offset_of!(gsi_per_props, mhi_er_id_limits)];
const _: [(); 88] = [(); core::mem::offset_of!(gsi_per_props, notify_cb)];
const _: [(); 96] = [(); core::mem::offset_of!(gsi_per_props, req_clk_cb)];
const _: [(); 104] = [(); core::mem::offset_of!(gsi_per_props, rel_clk_cb)];
const _: [(); 112] = [(); core::mem::offset_of!(gsi_per_props, user_data)];
const _: [(); 120] = [(); core::mem::offset_of!(gsi_per_props, clk_status_cb)];
const _: [(); 128] = [(); core::mem::offset_of!(gsi_per_props, enable_clk_bug_on)];
const _: [(); 136] = [(); core::mem::offset_of!(gsi_per_props, vote_clk_cb)];
const _: [(); 144] = [(); core::mem::offset_of!(gsi_per_props, unvote_clk_cb)];
const _: [(); 152] = [(); core::mem::offset_of!(gsi_per_props, skip_ieob_mask_wa)];
const _: [(); 153] = [(); core::mem::offset_of!(gsi_per_props, tx_poll)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_qdss_channel_scratch {
    pub bam_p_evt_dest_addr: u32, // offset=0
    pub data_fifo_base_addr: u32, // offset=4
    _pad_0: [u8; 8],
}
unsafe impl Sync for gsi_qdss_channel_scratch {}
impl gsi_qdss_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_bam_p_evt_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bam_p_evt_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_data_fifo_size(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_data_fifo_size(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_override_eot(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_override_eot(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 29) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 4 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 29) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 29) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 4 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_qdss_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_qdss_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_qdss_channel_scratch, bam_p_evt_dest_addr)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_qdss_channel_scratch, data_fifo_base_addr)];

// module-local | clang sizeof=72 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_ring_ctx {
    pub slock: spinlock, // offset=0
    _pad_0: [u8; 4],
    pub base_va: u64, // offset=8
    pub base: u64, // offset=16
    pub wp: u64, // offset=24
    pub rp: u64, // offset=32
    pub wp_local: u64, // offset=40
    pub rp_local: u64, // offset=48
    pub len: u32, // offset=56
    pub elem_sz: u8, // offset=60
    _pad_1: [u8; 1],
    pub max_num_elem: u16, // offset=62
    pub end: u64, // offset=64
}
unsafe impl Sync for gsi_ring_ctx {}
const _: [(); 72] = [(); core::mem::size_of::<gsi_ring_ctx>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_ring_ctx>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_ring_ctx, slock)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_ring_ctx, base_va)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_ring_ctx, base)];
const _: [(); 24] = [(); core::mem::offset_of!(gsi_ring_ctx, wp)];
const _: [(); 32] = [(); core::mem::offset_of!(gsi_ring_ctx, rp)];
const _: [(); 40] = [(); core::mem::offset_of!(gsi_ring_ctx, wp_local)];
const _: [(); 48] = [(); core::mem::offset_of!(gsi_ring_ctx, rp_local)];
const _: [(); 56] = [(); core::mem::offset_of!(gsi_ring_ctx, len)];
const _: [(); 60] = [(); core::mem::offset_of!(gsi_ring_ctx, elem_sz)];
const _: [(); 62] = [(); core::mem::offset_of!(gsi_ring_ctx, max_num_elem)];
const _: [(); 64] = [(); core::mem::offset_of!(gsi_ring_ctx, end)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_rtk_channel_scratch {
    pub rtk_bar_low: u32, // offset=0
    _pad_0: [u8; 4],
    pub rtk_buff_addr_low: u32, // offset=8
    pub reserved2: u32, // offset=12
}
unsafe impl Sync for gsi_rtk_channel_scratch {}
impl gsi_rtk_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_fix_buff_size(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_fix_buff_size(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_queue_number(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_queue_number(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 6) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rtk_bar_high(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 9) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rtk_bar_high(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 9) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 9) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rtk_buff_addr_high(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(7);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rtk_buff_addr_high(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(7);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_rtk_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_rtk_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_rtk_channel_scratch, rtk_bar_low)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_rtk_channel_scratch, rtk_buff_addr_low)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_rtk_channel_scratch, reserved2)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_rtk_evt_scratch {
    pub reserved1: u32, // offset=0
    pub reserved2: u32, // offset=4
}
unsafe impl Sync for gsi_rtk_evt_scratch {}
const _: [(); 8] = [(); core::mem::size_of::<gsi_rtk_evt_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_rtk_evt_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_rtk_evt_scratch, reserved1)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_rtk_evt_scratch, reserved2)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_tre {
    pub buffer_ptr: u64, // offset=0
    pub buf_len: u16, // offset=8
    pub resvd1: u16, // offset=10
    _pad_0: [u8; 2],
    pub re_type: u8, // offset=14
    pub resvd2: u8, // offset=15
}
unsafe impl Sync for gsi_tre {}
impl gsi_tre {
    #[inline(always)]
    pub const unsafe fn __bf_get_bei(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bei(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_chain(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_chain(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(12);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_ieob(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ieob(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_ieot(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 1) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_ieot(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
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
    pub const unsafe fn __bf_get_resvd3(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 5) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd3(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd4(this: *const Self) -> u16 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 7) - 1))) as u64;
        __v as u16
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd4(this: *mut Self, __val: u16) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_tre>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_tre>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_tre, buffer_ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_tre, buf_len)];
const _: [(); 10] = [(); core::mem::offset_of!(gsi_tre, resvd1)];
const _: [(); 14] = [(); core::mem::offset_of!(gsi_tre, re_type)];
const _: [(); 15] = [(); core::mem::offset_of!(gsi_tre, resvd2)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_user_data {
    pub valid: bool, // offset=0
    _pad_0: [u8; 7],
    pub p: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for gsi_user_data {}
const _: [(); 16] = [(); core::mem::size_of::<gsi_user_data>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_user_data>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_user_data, valid)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_user_data, p)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_wdi2_channel_scratch2 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for gsi_wdi2_channel_scratch2 {}
impl gsi_wdi2_channel_scratch2 {
    #[inline(always)]
    pub const unsafe fn __bf_get_endp_metadatareg_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_endp_metadatareg_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_qmap_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_qmap_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_ri_moderation_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_ri_moderation_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<gsi_wdi2_channel_scratch2>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi2_channel_scratch2>()];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C)]
#[derive(Copy, Clone)]
pub union gsi_wdi2_channel_scratch2_reg {
    pub wdi: gsi_wdi2_channel_scratch2,
    pub data: __anon_rec_8cf07c1ed0be,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for gsi_wdi2_channel_scratch2_reg {}
const _: [(); 4] = [(); core::mem::size_of::<gsi_wdi2_channel_scratch2_reg>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi2_channel_scratch2_reg>()];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_wdi2_channel_scratch_new {
    pub wifi_rx_ri_addr_low: u32, // offset=0
    pub wifi_rx_ri_addr_high: u32, // offset=4
    _pad_0: [u8; 16],
}
unsafe impl Sync for gsi_wdi2_channel_scratch_new {}
impl gsi_wdi2_channel_scratch_new {
    #[inline(always)]
    pub const unsafe fn __bf_get_endp_metadatareg_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_endp_metadatareg_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_outstanding_tlvs_counter(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_outstanding_tlvs_counter(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pkt_comp_count(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 11) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pkt_comp_count(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 11) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 11) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_qmap_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_qmap_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(20);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(20);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv4(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv4(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_stop_in_progress_stm(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_stop_in_progress_stm(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_ri_moderation_counter(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_ri_moderation_counter(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_ri_moderation_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_ri_moderation_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_fw_desc(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_fw_desc(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(13);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_pkt_length(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_pkt_length(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_qmap_id_internal(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(22);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_qmap_id_internal(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(22);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_tre_proc_in_progress(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_tre_proc_in_progress(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_vdev_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_vdev_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 24] = [(); core::mem::size_of::<gsi_wdi2_channel_scratch_new>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi2_channel_scratch_new>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_wdi2_channel_scratch_new, wifi_rx_ri_addr_low)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_wdi2_channel_scratch_new, wifi_rx_ri_addr_high)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_wdi3_channel_scratch {
    pub wifi_rp_address_low: u32, // offset=0
    pub wifi_rp_address_high: u32, // offset=4
    _pad_0: [u8; 8],
}
unsafe impl Sync for gsi_wdi3_channel_scratch {}
impl gsi_wdi3_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_endp_metadata_reg_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_endp_metadata_reg_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_qmap_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_qmap_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rx_pkt_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rx_pkt_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_rp_moderation_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_rp_moderation_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_wdi3_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi3_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_wdi3_channel_scratch, wifi_rp_address_low)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_wdi3_channel_scratch, wifi_rp_address_high)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_wdi3_channel_scratch2 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for gsi_wdi3_channel_scratch2 {}
impl gsi_wdi3_channel_scratch2 {
    #[inline(always)]
    pub const unsafe fn __bf_get_endp_metadata_reg_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_endp_metadata_reg_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_qmap_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_qmap_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_rp_moderation_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_rp_moderation_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<gsi_wdi3_channel_scratch2>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi3_channel_scratch2>()];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C)]
#[derive(Copy, Clone)]
pub union gsi_wdi3_channel_scratch2_reg {
    pub wdi: gsi_wdi3_channel_scratch2,
    pub data: __anon_rec_6478c160841a,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for gsi_wdi3_channel_scratch2_reg {}
const _: [(); 4] = [(); core::mem::size_of::<gsi_wdi3_channel_scratch2_reg>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi3_channel_scratch2_reg>()];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_wdi3_evt_scratch {
    _pad_0: [u8; 4],
    pub reserved2: u32, // offset=4
}
unsafe impl Sync for gsi_wdi3_evt_scratch {}
impl gsi_wdi3_evt_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 24) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 24) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 24) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_rp_moderation_config(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_rp_moderation_config(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<gsi_wdi3_evt_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi3_evt_scratch>()];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_wdi3_evt_scratch, reserved2)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_wdi3_v2_channel_scratch {
    pub wifi_rp_address_low: u32, // offset=0
    pub wifi_rp_address_high: u32, // offset=4
    _pad_0: [u8; 8],
}
unsafe impl Sync for gsi_wdi3_v2_channel_scratch {}
impl gsi_wdi3_v2_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_bank_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 6) & (((1u128 << 6) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_bank_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 6;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 6);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_endp_metadata_reg_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_endp_metadata_reg_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_qmap_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_qmap_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 6) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_reserved3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_reserved3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(15);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_rx_pkt_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_rx_pkt_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_rp_moderation_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_rp_moderation_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_wdi3_v2_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi3_v2_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_wdi3_v2_channel_scratch, wifi_rp_address_low)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_wdi3_v2_channel_scratch, wifi_rp_address_high)];

// module-local | clang sizeof=24 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_wdi_channel_scratch {
    pub wifi_rx_ri_addr_low: u32, // offset=0
    pub wifi_rx_ri_addr_high: u32, // offset=4
    _pad_0: [u8; 16],
}
unsafe impl Sync for gsi_wdi_channel_scratch {}
impl gsi_wdi_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_endp_metadatareg_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_endp_metadatareg_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_pkt_comp_count(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 2) & (((1u128 << 11) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_pkt_comp_count(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 11) - 1)) << 2;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 11) - 1))) << 2);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_qmap_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_qmap_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 2) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(18);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 2) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 2) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resv3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(20);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resv3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(20);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_stop_in_progress_stm(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 3) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_stop_in_progress_stm(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(19);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 3) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 3) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_ri_moderation_counter(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 5) & (((1u128 << 6) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_ri_moderation_counter(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 6) - 1)) << 5;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 6) - 1))) << 5);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_ri_moderation_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_ri_moderation_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_fw_desc(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(11);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_fw_desc(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(11);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_pkt_length(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_pkt_length(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(16);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_qmap_id_internal(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(22);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_qmap_id_internal(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(22);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_tre_proc_in_progress(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_tre_proc_in_progress(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_wdi_rx_vdev_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_wdi_rx_vdev_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 24] = [(); core::mem::size_of::<gsi_wdi_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi_channel_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_wdi_channel_scratch, wifi_rx_ri_addr_low)];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_wdi_channel_scratch, wifi_rx_ri_addr_high)];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_wdi_channel_scratch3 {
    _pad_0: [u8; 4],
}
unsafe impl Sync for gsi_wdi_channel_scratch3 {}
impl gsi_wdi_channel_scratch3 {
    #[inline(always)]
    pub const unsafe fn __bf_get_endp_metadatareg_offset(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_endp_metadatareg_offset(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_qmap_id(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_qmap_id(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 4] = [(); core::mem::size_of::<gsi_wdi_channel_scratch3>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi_channel_scratch3>()];

// module-local | clang sizeof=4 align=1 packed=true
#[repr(C)]
#[derive(Copy, Clone)]
pub union gsi_wdi_channel_scratch3_reg {
    pub wdi: gsi_wdi_channel_scratch3,
    pub data: __anon_rec_942bb1ef0f7a,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for gsi_wdi_channel_scratch3_reg {}
const _: [(); 4] = [(); core::mem::size_of::<gsi_wdi_channel_scratch3_reg>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi_channel_scratch3_reg>()];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_wdi_evt_scratch {
    _pad_0: [u8; 8],
}
unsafe impl Sync for gsi_wdi_evt_scratch {}
impl gsi_wdi_evt_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_evt_comp_count(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 1) & (((1u128 << 14) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_evt_comp_count(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 14) - 1)) << 1;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 14) - 1))) << 1);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_last_update_ri(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_last_update_ri(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(1);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 7) & (((1u128 << 1) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 1) - 1)) << 7;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 1) - 1))) << 7);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(6);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_update_ri_mod_timer_running(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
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
    pub const unsafe fn __bf_set_update_ri_mod_timer_running(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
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
    #[inline(always)]
    pub const unsafe fn __bf_get_update_ri_moderation_config(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_update_ri_moderation_config(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<gsi_wdi_evt_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_wdi_evt_scratch>()];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_xdci_channel_scratch {
    _pad_0: [u8; 4],
    pub depcmd_low_addr: u32, // offset=4
    _pad_1: [u8; 8],
}
unsafe impl Sync for gsi_xdci_channel_scratch {}
impl gsi_xdci_channel_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_const_buffer_size(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 3) & (((1u128 << 5) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_const_buffer_size(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(3);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 5) - 1)) << 3;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 5) - 1))) << 3);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_depcmd_hi_addr(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_depcmd_hi_addr(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(8);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_last_trb_addr(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_last_trb_addr(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_max_outstanding_tre(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_max_outstanding_tre(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(10);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_outstanding_threshold(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_outstanding_threshold(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(14);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 4) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 4) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 4) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd2(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd2(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(9);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd3(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 16) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd3(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(12);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 16) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 16) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_xferrscidx(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 4) & (((1u128 << 7) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_xferrscidx(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(2);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 2 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 7) - 1)) << 4;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 7) - 1))) << 4);
        let mut __j: usize = 0;
        while __j < 2 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_xdci_channel_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_xdci_channel_scratch>()];
const _: [(); 4] = [(); core::mem::offset_of!(gsi_xdci_channel_scratch, depcmd_low_addr)];

// module-local | clang sizeof=8 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_xdci_evt_scratch {
    pub gevntcount_low_addr: u32, // offset=0
    _pad_0: [u8; 4],
}
unsafe impl Sync for gsi_xdci_evt_scratch {}
impl gsi_xdci_evt_scratch {
    #[inline(always)]
    pub const unsafe fn __bf_get_gevntcount_hi_addr(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 8) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_gevntcount_hi_addr(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(4);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 1 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 8) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 8) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 1 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
    #[inline(always)]
    pub const unsafe fn __bf_get_resvd1(this: *const Self) -> u32 {
        let __p = (this as *const u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 24) - 1))) as u64;
        __v as u32
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_resvd1(this: *mut Self, __val: u32) {
        let __p = (this as *mut u8).add(5);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 3 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 24) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 24) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 3 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 8] = [(); core::mem::size_of::<gsi_xdci_evt_scratch>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_xdci_evt_scratch>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_xdci_evt_scratch, gevntcount_low_addr)];

// module-local | clang sizeof=16 align=1 packed=true
#[repr(C, packed)]
#[derive(Copy, Clone)]
pub struct gsi_xfer_compl_evt {
    pub xfer_ptr: u64, // offset=0
    pub len: u16, // offset=8
    pub veid: u8, // offset=10
    pub code: u8, // offset=11
    pub resvd: u16, // offset=12
    pub r#type: u8, // offset=14
    pub chid: u8, // offset=15
}
unsafe impl Sync for gsi_xfer_compl_evt {}
impl gsi_xfer_compl_evt {
    #[inline(always)]
    pub const unsafe fn __bf_get_cookie(this: *const Self) -> u64 {
        let __p = (this as *const u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 5 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __v = ((__raw >> 0) & (((1u128 << 40) - 1))) as u64;
        __v as u64
    }
    #[inline(always)]
    pub const unsafe fn __bf_set_cookie(this: *mut Self, __val: u64) {
        let __p = (this as *mut u8).add(0);
        let mut __raw: u128 = 0;
        let mut __i: usize = 0;
        while __i < 5 {
            __raw |= (*__p.add(__i) as u128) << (__i * 8);
            __i += 1;
        }
        let __m: u128 = (((1u128 << 40) - 1)) << 0;
        __raw = (__raw & !__m) | (((__val as u128) & (((1u128 << 40) - 1))) << 0);
        let mut __j: usize = 0;
        while __j < 5 {
            *__p.add(__j) = ((__raw >> (__j * 8)) & 0xff) as u8;
            __j += 1;
        }
    }
}
const _: [(); 16] = [(); core::mem::size_of::<gsi_xfer_compl_evt>()];
const _: [(); 1] = [(); core::mem::align_of::<gsi_xfer_compl_evt>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_xfer_compl_evt, xfer_ptr)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_xfer_compl_evt, len)];
const _: [(); 10] = [(); core::mem::offset_of!(gsi_xfer_compl_evt, veid)];
const _: [(); 11] = [(); core::mem::offset_of!(gsi_xfer_compl_evt, code)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_xfer_compl_evt, resvd)];
const _: [(); 14] = [(); core::mem::offset_of!(gsi_xfer_compl_evt, r#type)];
const _: [(); 15] = [(); core::mem::offset_of!(gsi_xfer_compl_evt, chid)];

// module-local | clang sizeof=24 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsi_xfer_elem {
    pub addr: u64, // offset=0
    pub len: u16, // offset=8
    pub flags: u16, // offset=10
    pub r#type: u32, // offset=12
    pub xfer_user_data: *mut core::ffi::c_void, // offset=16
}
unsafe impl Sync for gsi_xfer_elem {}
const _: [(); 24] = [(); core::mem::size_of::<gsi_xfer_elem>()];
const _: [(); 8] = [(); core::mem::align_of::<gsi_xfer_elem>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsi_xfer_elem, addr)];
const _: [(); 8] = [(); core::mem::offset_of!(gsi_xfer_elem, len)];
const _: [(); 10] = [(); core::mem::offset_of!(gsi_xfer_elem, flags)];
const _: [(); 12] = [(); core::mem::offset_of!(gsi_xfer_elem, r#type)];
const _: [(); 16] = [(); core::mem::offset_of!(gsi_xfer_elem, xfer_user_data)];

// module-local | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_context {
    pub gsi_ver: u32, // offset=0
    _pad_0: [u8; 4],
    pub base: *mut core::ffi::c_void, // offset=8
}
unsafe impl Sync for gsihal_context {}
const _: [(); 16] = [(); core::mem::size_of::<gsihal_context>()];
const _: [(); 8] = [(); core::mem::align_of::<gsihal_context>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_context, gsi_ver)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_context, base)];

// module-local | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ch_k_cntxt_0 {
    pub element_size: u32, // offset=0
    pub chstate: u32, // offset=4
    pub erindex: u32, // offset=8
    pub chtype_protocol_msb: u32, // offset=12
    pub chid: u32, // offset=16
    pub ee: u32, // offset=20
    pub chtype_dir: u32, // offset=24
    pub chtype_protocol: u32, // offset=28
}
unsafe impl Sync for gsihal_reg_ch_k_cntxt_0 {}
const _: [(); 32] = [(); core::mem::size_of::<gsihal_reg_ch_k_cntxt_0>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ch_k_cntxt_0>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_0, element_size)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_0, chstate)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_0, erindex)];
const _: [(); 12] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_0, chtype_protocol_msb)];
const _: [(); 16] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_0, chid)];
const _: [(); 20] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_0, ee)];
const _: [(); 24] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_0, chtype_dir)];
const _: [(); 28] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_0, chtype_protocol)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ch_k_cntxt_1 {
    pub r_length: u32, // offset=0
    pub erindex: u32, // offset=4
}
unsafe impl Sync for gsihal_reg_ch_k_cntxt_1 {}
const _: [(); 8] = [(); core::mem::size_of::<gsihal_reg_ch_k_cntxt_1>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ch_k_cntxt_1>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_1, r_length)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_ch_k_cntxt_1, erindex)];

// module-local | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_cntxt_glob_irq_stts {
    pub gp_int3: u8, // offset=0
    pub gp_int2: u8, // offset=1
    pub gp_int1: u8, // offset=2
    pub error_int: u8, // offset=3
}
unsafe impl Sync for gsihal_reg_cntxt_glob_irq_stts {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_cntxt_glob_irq_stts>()];
const _: [(); 1] = [(); core::mem::align_of::<gsihal_reg_cntxt_glob_irq_stts>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_cntxt_glob_irq_stts, gp_int3)];
const _: [(); 1] = [(); core::mem::offset_of!(gsihal_reg_cntxt_glob_irq_stts, gp_int2)];
const _: [(); 2] = [(); core::mem::offset_of!(gsihal_reg_cntxt_glob_irq_stts, gp_int1)];
const _: [(); 3] = [(); core::mem::offset_of!(gsihal_reg_cntxt_glob_irq_stts, error_int)];

// module-local | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_cntxt_gsi_irq_stts {
    pub gsi_mcs_stack_ovrflow: u8, // offset=0
    pub gsi_cmd_fifo_ovrflow: u8, // offset=1
    pub gsi_bus_error: u8, // offset=2
    pub gsi_break_point: u8, // offset=3
}
unsafe impl Sync for gsihal_reg_cntxt_gsi_irq_stts {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_cntxt_gsi_irq_stts>()];
const _: [(); 1] = [(); core::mem::align_of::<gsihal_reg_cntxt_gsi_irq_stts>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_cntxt_gsi_irq_stts, gsi_mcs_stack_ovrflow)];
const _: [(); 1] = [(); core::mem::offset_of!(gsihal_reg_cntxt_gsi_irq_stts, gsi_cmd_fifo_ovrflow)];
const _: [(); 2] = [(); core::mem::offset_of!(gsihal_reg_cntxt_gsi_irq_stts, gsi_bus_error)];
const _: [(); 3] = [(); core::mem::offset_of!(gsihal_reg_cntxt_gsi_irq_stts, gsi_break_point)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ctx_type_irq {
    pub general: u32, // offset=0
    pub inter_ee_ev_ctrl: u32, // offset=4
    pub inter_ee_ch_ctrl: u32, // offset=8
    pub ieob: u32, // offset=12
    pub glob_ee: u32, // offset=16
    pub ev_ctrl: u32, // offset=20
    pub ch_ctrl: u32, // offset=24
}
unsafe impl Sync for gsihal_reg_ctx_type_irq {}
const _: [(); 28] = [(); core::mem::size_of::<gsihal_reg_ctx_type_irq>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ctx_type_irq>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ctx_type_irq, general)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_ctx_type_irq, inter_ee_ev_ctrl)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_ctx_type_irq, inter_ee_ch_ctrl)];
const _: [(); 12] = [(); core::mem::offset_of!(gsihal_reg_ctx_type_irq, ieob)];
const _: [(); 16] = [(); core::mem::offset_of!(gsihal_reg_ctx_type_irq, glob_ee)];
const _: [(); 20] = [(); core::mem::offset_of!(gsihal_reg_ctx_type_irq, ev_ctrl)];
const _: [(); 24] = [(); core::mem::offset_of!(gsihal_reg_ctx_type_irq, ch_ctrl)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ee_n_ev_ch_cmd {
    pub opcode: u32, // offset=0
    pub chid: u32, // offset=4
}
unsafe impl Sync for gsihal_reg_ee_n_ev_ch_cmd {}
const _: [(); 8] = [(); core::mem::size_of::<gsihal_reg_ee_n_ev_ch_cmd>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ee_n_ev_ch_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ee_n_ev_ch_cmd, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_ee_n_ev_ch_cmd, chid)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ee_n_gsi_ch_cmd {
    pub opcode: u32, // offset=0
    pub chid: u32, // offset=4
}
unsafe impl Sync for gsihal_reg_ee_n_gsi_ch_cmd {}
const _: [(); 8] = [(); core::mem::size_of::<gsihal_reg_ee_n_gsi_ch_cmd>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ee_n_gsi_ch_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ee_n_gsi_ch_cmd, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_ee_n_gsi_ch_cmd, chid)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ev_ch_k_cntxt_0 {
    pub element_size: u32, // offset=0
    pub chstate: u32, // offset=4
    pub intype: u32, // offset=8
    pub evchid: u32, // offset=12
    pub ee: u32, // offset=16
    pub chtype: u32, // offset=20
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_0 {}
const _: [(); 24] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_0>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_0>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_0, element_size)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_0, chstate)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_0, intype)];
const _: [(); 12] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_0, evchid)];
const _: [(); 16] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_0, ee)];
const _: [(); 20] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_0, chtype)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ev_ch_k_cntxt_1 {
    pub r_length: u32, // offset=0
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_1 {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_1>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_1>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_1, r_length)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union gsihal_reg_ev_ch_k_cntxt_10 {
    pub msi_addr_lsb: u32,
    pub rp_addr_lsb: u32,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_10 {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_10>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_10>()];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub union gsihal_reg_ev_ch_k_cntxt_11 {
    pub msi_addr_msb: u32,
    pub rp_addr_msb: u32,
    pub _kforge_size_pad: [u8; 4],
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_11 {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_11>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_11>()];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ev_ch_k_cntxt_12 {
    pub rp_update_addr_lsb: u32, // offset=0
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_12 {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_12>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_12>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_12, rp_update_addr_lsb)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ev_ch_k_cntxt_13 {
    pub rp_update_addr_msb: u32, // offset=0
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_13 {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_13>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_13>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_13, rp_update_addr_msb)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ev_ch_k_cntxt_2 {
    pub r_base_addr_lsbs: u32, // offset=0
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_2 {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_2>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_2>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_2, r_base_addr_lsbs)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ev_ch_k_cntxt_3 {
    pub r_base_addr_msbs: u32, // offset=0
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_3 {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_3>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_3>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_3, r_base_addr_msbs)];

// module-local | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ev_ch_k_cntxt_8 {
    pub int_mod_cnt: u32, // offset=0
    pub int_modc: u32, // offset=4
    pub int_modt: u32, // offset=8
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_8 {}
const _: [(); 12] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_8>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_8>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_8, int_mod_cnt)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_8, int_modc)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_8, int_modt)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_ev_ch_k_cntxt_9 {
    pub intvec: u32, // offset=0
}
unsafe impl Sync for gsihal_reg_ev_ch_k_cntxt_9 {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_ev_ch_k_cntxt_9>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_ev_ch_k_cntxt_9>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_ev_ch_k_cntxt_9, intvec)];

// module-local | clang sizeof=28 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_gsi_cfg {
    pub sleep_clk_div: u32, // offset=0
    pub bp_mtrix_disable: u32, // offset=4
    pub gsi_pwr_clps: u32, // offset=8
    pub uc_is_mcs: u32, // offset=12
    pub double_mcs_clk_freq: u32, // offset=16
    pub mcs_enable: u32, // offset=20
    pub gsi_enable: u32, // offset=24
}
unsafe impl Sync for gsihal_reg_gsi_cfg {}
const _: [(); 28] = [(); core::mem::size_of::<gsihal_reg_gsi_cfg>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_gsi_cfg>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_gsi_cfg, sleep_clk_div)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_gsi_cfg, bp_mtrix_disable)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_gsi_cfg, gsi_pwr_clps)];
const _: [(); 12] = [(); core::mem::offset_of!(gsihal_reg_gsi_cfg, uc_is_mcs)];
const _: [(); 16] = [(); core::mem::offset_of!(gsihal_reg_gsi_cfg, double_mcs_clk_freq)];
const _: [(); 20] = [(); core::mem::offset_of!(gsihal_reg_gsi_cfg, mcs_enable)];
const _: [(); 24] = [(); core::mem::offset_of!(gsihal_reg_gsi_cfg, gsi_enable)];

// module-local | clang sizeof=16 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_gsi_ee_generic_cmd {
    pub opcode: u32, // offset=0
    pub virt_chan_idx: u32, // offset=4
    pub ee: u32, // offset=8
    pub prmy_scnd_fc: bool, // offset=12
    _pad_0: [u8; 3],
}
unsafe impl Sync for gsihal_reg_gsi_ee_generic_cmd {}
const _: [(); 16] = [(); core::mem::size_of::<gsihal_reg_gsi_ee_generic_cmd>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_gsi_ee_generic_cmd>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_generic_cmd, opcode)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_generic_cmd, virt_chan_idx)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_generic_cmd, ee)];
const _: [(); 12] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_generic_cmd, prmy_scnd_fc)];

// module-local | clang sizeof=4 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_gsi_ee_n_cntxt_gsi_irq {
    pub gsi_mcs_stack_ovrflow: u8, // offset=0
    pub gsi_cmd_fifo_ovrflow: u8, // offset=1
    pub gsi_bus_error: u8, // offset=2
    pub gsi_break_point: u8, // offset=3
}
unsafe impl Sync for gsihal_reg_gsi_ee_n_cntxt_gsi_irq {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_gsi_ee_n_cntxt_gsi_irq>()];
const _: [(); 1] = [(); core::mem::align_of::<gsihal_reg_gsi_ee_n_cntxt_gsi_irq>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_cntxt_gsi_irq, gsi_mcs_stack_ovrflow)];
const _: [(); 1] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_cntxt_gsi_irq, gsi_cmd_fifo_ovrflow)];
const _: [(); 2] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_cntxt_gsi_irq, gsi_bus_error)];
const _: [(); 3] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_cntxt_gsi_irq, gsi_break_point)];

// module-local | clang sizeof=4 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1 {
    pub write_ptr_msb: u32, // offset=0
}
unsafe impl Sync for gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1 {}
const _: [(); 4] = [(); core::mem::size_of::<gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_ev_ch_k_doorbell_1, write_ptr_msb)];

// module-local | clang sizeof=32 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_gsi_ee_n_gsi_ch_k_qos {
    pub low_latency_en: u32, // offset=0
    pub db_in_bytes: u32, // offset=4
    pub empty_lvl_thrshold: u32, // offset=8
    pub prefetch_mode: u32, // offset=12
    pub use_escape_buf_only: u32, // offset=16
    pub use_db_eng: u32, // offset=20
    pub max_prefetch: u32, // offset=24
    pub wrr_weight: u32, // offset=28
}
unsafe impl Sync for gsihal_reg_gsi_ee_n_gsi_ch_k_qos {}
const _: [(); 32] = [(); core::mem::size_of::<gsihal_reg_gsi_ee_n_gsi_ch_k_qos>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_gsi_ee_n_gsi_ch_k_qos>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_gsi_ch_k_qos, low_latency_en)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_gsi_ch_k_qos, db_in_bytes)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_gsi_ch_k_qos, empty_lvl_thrshold)];
const _: [(); 12] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_gsi_ch_k_qos, prefetch_mode)];
const _: [(); 16] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_gsi_ch_k_qos, use_escape_buf_only)];
const _: [(); 20] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_gsi_ch_k_qos, use_db_eng)];
const _: [(); 24] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_gsi_ch_k_qos, max_prefetch)];
const _: [(); 28] = [(); core::mem::offset_of!(gsihal_reg_gsi_ee_n_gsi_ch_k_qos, wrr_weight)];

// module-local | clang sizeof=1 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_gsi_status {
    pub enabled: u8, // offset=0
}
unsafe impl Sync for gsihal_reg_gsi_status {}
const _: [(); 1] = [(); core::mem::size_of::<gsihal_reg_gsi_status>()];
const _: [(); 1] = [(); core::mem::align_of::<gsihal_reg_gsi_status>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_gsi_status, enabled)];

// module-local | clang sizeof=24 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_hw_param {
    pub periph_sec_grp: u32, // offset=0
    pub use_axi_m: u32, // offset=4
    pub periph_conf_addr_bus_w: u32, // offset=8
    pub num_ees: u32, // offset=12
    pub gsi_ch_num: u32, // offset=16
    pub gsi_ev_ch_num: u32, // offset=20
}
unsafe impl Sync for gsihal_reg_hw_param {}
const _: [(); 24] = [(); core::mem::size_of::<gsihal_reg_hw_param>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_hw_param>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_hw_param, periph_sec_grp)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_hw_param, use_axi_m)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_hw_param, periph_conf_addr_bus_w)];
const _: [(); 12] = [(); core::mem::offset_of!(gsihal_reg_hw_param, num_ees)];
const _: [(); 16] = [(); core::mem::offset_of!(gsihal_reg_hw_param, gsi_ch_num)];
const _: [(); 20] = [(); core::mem::offset_of!(gsihal_reg_hw_param, gsi_ev_ch_num)];

// module-local | clang sizeof=44 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_hw_param2 {
    pub gsi_use_inter_ee: u32, // offset=0
    pub gsi_use_rd_wr_eng: u32, // offset=4
    pub gsi_sdma_n_iovec: u32, // offset=8
    pub gsi_sdma_max_burst: u32, // offset=12
    pub gsi_sdma_n_int: u32, // offset=16
    pub gsi_use_sdma: u32, // offset=20
    pub gsi_ch_full_logic: u32, // offset=24
    pub gsi_ch_pend_translate: u32, // offset=28
    pub gsi_num_ev_per_ee: u32, // offset=32
    pub gsi_num_ch_per_ee: u32, // offset=36
    pub gsi_iram_size: u32, // offset=40
}
unsafe impl Sync for gsihal_reg_hw_param2 {}
const _: [(); 44] = [(); core::mem::size_of::<gsihal_reg_hw_param2>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_hw_param2>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_use_inter_ee)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_use_rd_wr_eng)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_sdma_n_iovec)];
const _: [(); 12] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_sdma_max_burst)];
const _: [(); 16] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_sdma_n_int)];
const _: [(); 20] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_use_sdma)];
const _: [(); 24] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_ch_full_logic)];
const _: [(); 28] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_ch_pend_translate)];
const _: [(); 32] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_num_ev_per_ee)];
const _: [(); 36] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_num_ch_per_ee)];
const _: [(); 40] = [(); core::mem::offset_of!(gsihal_reg_hw_param2, gsi_iram_size)];

// module-local | clang sizeof=8 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_hw_param4 {
    pub gsi_iram_protcol_cnt: u32, // offset=0
    pub gsi_num_ev_per_ee: u32, // offset=4
}
unsafe impl Sync for gsihal_reg_hw_param4 {}
const _: [(); 8] = [(); core::mem::size_of::<gsihal_reg_hw_param4>()];
const _: [(); 4] = [(); core::mem::align_of::<gsihal_reg_hw_param4>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_hw_param4, gsi_iram_protcol_cnt)];
const _: [(); 4] = [(); core::mem::offset_of!(gsihal_reg_hw_param4, gsi_num_ev_per_ee)];

// module-local | clang sizeof=32 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct gsihal_reg_obj {
    pub construct: Option<unsafe extern "C" fn(u32, *const core::ffi::c_void, *mut u32)>, // offset=0
    pub parse: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void, u32)>, // offset=8
    pub offset: u32, // offset=16
    pub n_ofst: u32, // offset=20
    pub k_ofst: u32, // offset=24
    _pad_0: [u8; 4],
}
unsafe impl Sync for gsihal_reg_obj {}
const _: [(); 32] = [(); core::mem::size_of::<gsihal_reg_obj>()];
const _: [(); 8] = [(); core::mem::align_of::<gsihal_reg_obj>()];
const _: [(); 0] = [(); core::mem::offset_of!(gsihal_reg_obj, construct)];
const _: [(); 8] = [(); core::mem::offset_of!(gsihal_reg_obj, parse)];
const _: [(); 16] = [(); core::mem::offset_of!(gsihal_reg_obj, offset)];
const _: [(); 20] = [(); core::mem::offset_of!(gsihal_reg_obj, n_ofst)];
const _: [(); 24] = [(); core::mem::offset_of!(gsihal_reg_obj, k_ofst)];

// kernel-abi | clang sizeof=16 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct hlist_node {
    pub next: *mut hlist_node, // offset=0
    _pad_0: [u8; 8],
}
unsafe impl Sync for hlist_node {}
const _: [(); 16] = [(); core::mem::size_of::<hlist_node>()];
const _: [(); 8] = [(); core::mem::align_of::<hlist_node>()];
const _: [(); 0] = [(); core::mem::offset_of!(hlist_node, next)];

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct kmalloc_token_t {
    _empty: [u8; 0],
}
unsafe impl Sync for kmalloc_token_t {}
const _: [(); 0] = [(); core::mem::size_of::<kmalloc_token_t>()];
const _: [(); 1] = [(); core::mem::align_of::<kmalloc_token_t>()];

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

// kernel-abi | clang sizeof=0 align=1 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct lock_class_key {
    _empty: [u8; 0],
}
unsafe impl Sync for lock_class_key {}
const _: [(); 0] = [(); core::mem::size_of::<lock_class_key>()];
const _: [(); 1] = [(); core::mem::align_of::<lock_class_key>()];

// kernel-abi | clang sizeof=1216 align=64 packed=false
#[repr(C, align(64))]
#[derive(Copy, Clone)]
pub struct module {
    _pad_0: [u8; 1216],
}
unsafe impl Sync for module {}
const _: [(); 1216] = [(); core::mem::size_of::<module>()];
const _: [(); 64] = [(); core::mem::align_of::<module>()];

// kernel-abi | clang sizeof=104 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct msi_desc {
    _pad_0: [u8; 72],
    pub msi_index: u16, // offset=72
    _pad_1: [u8; 30],
}
unsafe impl Sync for msi_desc {}
const _: [(); 104] = [(); core::mem::size_of::<msi_desc>()];
const _: [(); 8] = [(); core::mem::align_of::<msi_desc>()];
const _: [(); 72] = [(); core::mem::offset_of!(msi_desc, msi_index)];

// kernel-abi | clang sizeof=12 align=4 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct msi_msg {
    pub address_lo: u32, // offset=0
    pub address_hi: u32, // offset=4
    pub data: u32, // offset=8
}
unsafe impl Sync for msi_msg {}
const _: [(); 12] = [(); core::mem::size_of::<msi_msg>()];
const _: [(); 4] = [(); core::mem::align_of::<msi_msg>()];
const _: [(); 0] = [(); core::mem::offset_of!(msi_msg, address_lo)];
const _: [(); 4] = [(); core::mem::offset_of!(msi_msg, address_hi)];
const _: [(); 8] = [(); core::mem::offset_of!(msi_msg, data)];

// kernel-abi | clang sizeof=24 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct mutex {
    _pad_0: [u8; 24],
}
unsafe impl Sync for mutex {}
const _: [(); 24] = [(); core::mem::size_of::<mutex>()];
const _: [(); 8] = [(); core::mem::align_of::<mutex>()];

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

// kernel-abi | clang sizeof=200 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct of_device_id {
    _pad_0: [u8; 64],
    pub compatible: [u8; 128], // offset=64
    _pad_1: [u8; 8],
}
unsafe impl Sync for of_device_id {}
const _: [(); 200] = [(); core::mem::size_of::<of_device_id>()];
const _: [(); 8] = [(); core::mem::align_of::<of_device_id>()];
const _: [(); 64] = [(); core::mem::offset_of!(of_device_id, compatible)];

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
    _pad_0: [u8; 32],
    pub driver: device_driver, // offset=40
    _pad_1: [u8; 16],
}
unsafe impl Sync for platform_driver {}
const _: [(); 208] = [(); core::mem::size_of::<platform_driver>()];
const _: [(); 8] = [(); core::mem::align_of::<platform_driver>()];
const _: [(); 0] = [(); core::mem::offset_of!(platform_driver, probe)];
const _: [(); 40] = [(); core::mem::offset_of!(platform_driver, driver)];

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

// kernel-abi | clang sizeof=64 align=8 packed=false
#[repr(C, align(8))]
#[derive(Copy, Clone)]
pub struct resource {
    _pad_0: [u8; 64],
}
unsafe impl Sync for resource {}
const _: [(); 64] = [(); core::mem::size_of::<resource>()];
const _: [(); 8] = [(); core::mem::align_of::<resource>()];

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

// kernel-abi | clang sizeof=40 align=8 packed=false
#[repr(C)]
#[derive(Copy, Clone)]
pub struct timer_list {
    pub entry: hlist_node, // offset=0
    _pad_0: [u8; 8],
    pub function: Option<unsafe extern "C" fn(*mut timer_list)>, // offset=24
    pub flags: u32, // offset=32
    _pad_1: [u8; 4],
}
unsafe impl Sync for timer_list {}
const _: [(); 40] = [(); core::mem::size_of::<timer_list>()];
const _: [(); 8] = [(); core::mem::align_of::<timer_list>()];
const _: [(); 0] = [(); core::mem::offset_of!(timer_list, entry)];
const _: [(); 24] = [(); core::mem::offset_of!(timer_list, function)];
const _: [(); 32] = [(); core::mem::offset_of!(timer_list, flags)];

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

